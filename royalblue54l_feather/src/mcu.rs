//! The main microcontroller: a module with the nRF54L15, its flash, NFC connector, buttons and LED
//! (sheet `nRF54L15`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node, PartNodes},
    parts::{Part, PartExt},
    schematic::SchematicSymbol,
    spice::SpicePartInfo,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{
    Bm15x, Capacitor0402, Crystal32kHz, Led0603, NfcConnector, PushButton, Resistor0402,
    TestPoint2mm, W25q16, bypass, c_4u7, c_100n, lcsc, r_10k,
};

/// The signals have the names of the Feather pins; the numbers of the ports are in [`PIN_ASSIGNMENT`].
#[derive(Interface)]
pub struct McuPorts<T = Node> {
    pub gnd: T,
    pub vdd: T,
    pub reset: T,
    pub swdio: T,
    pub swdclk: T,
    pub uart_rx: T,
    pub uart_tx: T,
    /// SPI, shared with the flash on the board.
    pub sck: T,
    pub mosi: T,
    pub miso: T,
    /// I2C of the Feather pins and the Qwiic connector. Its pull-ups are not mounted.
    pub sda: T,
    pub scl: T,
    /// I2C of the PMIC, with pull-ups.
    pub pmic_sda: T,
    pub pmic_scl: T,
    pub pmic_interrupt: T,
    pub a0: T,
    pub a1: T,
    pub a2: T,
    pub a3: T,
    pub a4: T,
    pub a5: T,
    pub d5: T,
    pub d6: T,
    pub d9: T,
    pub d10: T,
    /// Also the user button, which connects it to GND.
    pub d11: T,
    pub d12: T,
    pub d13: T,
}

/// The pin of the module for each signal that leaves the block.
pub const PIN_ASSIGNMENT: [(&str, &str); 26] = [
    ("reset", "reset"),
    ("swdio", "swdio"),
    ("swdclk", "swdclk"),
    ("uart_rx", "p1_09"),
    ("uart_tx", "p1_10"),
    ("sck", "p2_01"),
    ("mosi", "p2_02"),
    ("miso", "p2_04"),
    ("sda", "p1_11"),
    ("scl", "p1_08"),
    ("pmic_sda", "p0_04"),
    ("pmic_scl", "p0_03"),
    ("pmic_interrupt", "p0_02"),
    ("a0", "p1_04"),
    ("a1", "p1_05"),
    ("a2", "p1_06"),
    ("a3", "p1_07"),
    ("a4", "p1_12"),
    ("a5", "p1_13"),
    ("d5", "p1_14"),
    ("d6", "p0_01"),
    ("d9", "p2_10"),
    ("d10", "p2_08"),
    ("d11", "p0_00"),
    ("d12", "p2_09"),
    ("d13", "p2_07"),
];

#[derive(Debug, Clone)]
pub struct Mcu;

impl SubcircuitGenerator for Mcu {
    type Options = ();
    type Interface = McuPorts;

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: McuPorts) {
        let module = c.instantiate_part(Named("module", Bm15x::new()));
        for (signal, pin) in PIN_ASSIGNMENT {
            let port = ports.value(signal).expect("a port of the block");
            c.connect(module[pin], *port);
        }
        self.supply(c, &module, &ports);

        // The load capacitors of this crystal are in the nRF54L15.
        let crystal =
            Crystal32kHz::new().with_schematic_symbols([SchematicSymbol::crystal("1", "2")]);
        let crystal = c.instantiate_part(Named("crystal", crystal));
        c.connect(crystal["1"], module["p1_01_xl2"]);
        c.connect(crystal["2"], module["p1_00_xl1"]);

        let flash = c.instantiate_subcircuit(Named("flash", Flash));
        for (a, b) in [
            (flash.gnd, ports.gnd),
            (flash.vdd, ports.vdd),
            (flash.cs, module["p2_05"]),
            (flash.clk, ports.sck),
            (flash.io0, ports.mosi),
            (flash.io1, ports.miso),
            (flash.io2, module["p2_03"]),
            (flash.io3, module["p2_00"]),
        ] {
            c.connect(a, b);
        }

        self.nfc(c, &module, ports.gnd);
        self.pull_ups(c, &ports);
        self.buttons_and_led(c, &module, &ports);
        self.test_points(c, &ports);
    }
}

impl Mcu {
    fn supply(&self, c: &mut CircuitBuilder, module: &PartNodes, ports: &McuPorts) {
        for number in 1..=9 {
            c.connect(module[&format!("gnd{number}")], ports.gnd);
        }
        c.connect(module["vdd1"], ports.vdd);
        c.connect(module["vdd2"], ports.vdd);
        bypass(c, "c_vdd", c_4u7(), ports.vdd, ports.gnd);
    }

    /// The antenna is on contacts 2 and 4 of its connector, and is tuned by a capacitor at each end.
    fn nfc(&self, c: &mut CircuitBuilder, module: &PartNodes, gnd: Node) {
        let connector = c.instantiate_part(Named("nfc", NfcConnector::new()));
        for (contact, pin, name) in [("2", "p1_02_nfc1", "c_nfc1"), ("4", "p1_03_nfc2", "c_nfc2")] {
            c.connect(connector[contact], module[pin]);
            let tuning = lcsc(Capacitor0402::new("300p"), "C126505");
            bypass(c, name, tuning, module[pin], gnd);
        }
        c.connect(connector["mount"], gnd);
        for contact in ["1", "3", "5"] {
            c.no_connect(connector[contact]);
        }
    }

    fn pull_ups(&self, c: &mut CircuitBuilder, ports: &McuPorts) {
        // `dnp` alone would leave them in the simulation.
        let not_mounted = || {
            let resistor = r_10k().dnp().exclude_from_bom();
            // The drawing takes its symbols from the simulation, so it needs one here.
            resistor
                .with_spice(SpicePartInfo::Excluded)
                .with_schematic_symbols([SchematicSymbol::resistor("1", "2")])
        };
        let pull_ups: [(&str, Box<dyn Part>, Node); 4] = [
            ("r_scl", Box::new(not_mounted()), ports.scl),
            ("r_sda", Box::new(not_mounted()), ports.sda),
            ("r_pmic_scl", Box::new(r_10k()), ports.pmic_scl),
            ("r_pmic_sda", Box::new(r_10k()), ports.pmic_sda),
        ];
        for (name, resistor, signal) in pull_ups {
            let resistor = c.instantiate_part(Named(name, resistor));
            c.connect(resistor["1"], ports.vdd);
            c.connect(resistor["2"], signal);
        }
    }

    fn buttons_and_led(&self, c: &mut CircuitBuilder, module: &PartNodes, ports: &McuPorts) {
        let reset = c.instantiate_part(Named("button_reset", PushButton::new()));
        c.connect(reset["1"], ports.gnd);
        c.connect(reset["2"], ports.reset);
        let user = c.instantiate_part(Named("button_user", PushButton::new()));
        c.connect(user["1"], ports.d11);
        c.connect(user["2"], ports.gnd);

        let led = c.instantiate_part(Named("led", Led0603::new()));
        let resistor = lcsc(Resistor0402::new("470"), "C25117");
        let resistor = c.instantiate_part(Named("r_led", resistor));
        c.connect(led["anode"], module["p2_06"]);
        c.connect(led["cathode"], resistor["1"]);
        c.connect(resistor["2"], ports.gnd);
    }

    /// SWD of the module, for another debugger than the one on the board.
    fn test_points(&self, c: &mut CircuitBuilder, ports: &McuPorts) {
        for (name, signal) in [
            ("tp_swdio", ports.swdio),
            ("tp_reset", ports.reset),
            ("tp_swdclk", ports.swdclk),
        ] {
            let point = c.instantiate_part(Named(name, TestPoint2mm::new().dnp()));
            c.connect(point["1"], signal);
        }
        // Only this one is left out of the BOM in the original.
        let point = TestPoint2mm::new().dnp().exclude_from_bom();
        let point = c.instantiate_part(Named("tp_gnd", point));
        c.connect(point["1"], ports.gnd);
    }
}

#[derive(Interface)]
pub struct FlashPorts<T = Node> {
    pub gnd: T,
    pub vdd: T,
    pub cs: T,
    pub clk: T,
    /// MOSI in single-bit mode.
    pub io0: T,
    /// MISO in single-bit mode.
    pub io1: T,
    pub io2: T,
    pub io3: T,
}

/// QSPI flash with its bypass capacitor.
#[derive(Debug, Clone)]
pub struct Flash;

impl SubcircuitGenerator for Flash {
    type Options = ();
    type Interface = FlashPorts;

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: FlashPorts) {
        let flash = c.instantiate_part(Named("flash", W25q16::new()));
        for (pin, port) in [
            ("gnd", ports.gnd),
            ("ep", ports.gnd),
            ("vcc", ports.vdd),
            ("cs", ports.cs),
            ("clk", ports.clk),
            ("io0", ports.io0),
            ("io1", ports.io1),
            ("io2", ports.io2),
            ("io3", ports.io3),
        ] {
            c.connect(flash[pin], port);
        }
        bypass(c, "c_vdd", c_100n(), ports.vdd, ports.gnd);
    }
}
