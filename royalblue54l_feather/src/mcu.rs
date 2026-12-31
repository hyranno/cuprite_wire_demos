//! The main microcontroller: a module with the nRF54L15, its flash, NFC connector, buttons and LED
//! (sheet `nRF54L15`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    parts::{Part, PartExt},
    spice::SpicePartInfo,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{
        Bm15x, Bm15xNodes, Capacitor0402, Crystal32kHz, Led0603, NfcConnector, PushButton,
        Resistor0402, TestPoint2mm, W25q16, bypass, c_4u7, c_100n, lcsc, r_10k,
    },
    signals::{DigitalPorts, I2cPorts, SpiPorts, UartPorts},
};

/// The signals have the names of the Feather pins; the numbers of the ports are in [`PIN_ASSIGNMENT`].
#[derive(Interface)]
pub struct McuPorts<T = Node> {
    pub gnd: T,
    pub vdd: T,
    pub reset: T,
    pub swdio: T,
    pub swdclk: T,
    pub uart: UartPorts<T>,
    /// Shared with the flash on the board.
    pub spi: SpiPorts<T>,
    /// I2C of the Feather pins and the Qwiic connector. Its pull-ups are not mounted.
    pub i2c: I2cPorts<T>,
    /// I2C of the PMIC, with pull-ups.
    pub pmic_i2c: I2cPorts<T>,
    pub pmic_interrupt: T,
    pub analog: [T; 6],
    pub digital: DigitalPorts<T>,
}

/// The pin of the module for each signal that leaves the block.
pub const PIN_ASSIGNMENT: [(&str, &str); 26] = [
    ("reset", "reset"),
    ("swdio", "swdio"),
    ("swdclk", "swdclk"),
    ("uart.rx", "p1_09"),
    ("uart.tx", "p1_10"),
    ("spi.sck", "p2_01"),
    ("spi.mosi", "p2_02"),
    ("spi.miso", "p2_04"),
    ("i2c.sda", "p1_11"),
    ("i2c.scl", "p1_08"),
    ("pmic_i2c.sda", "p0_04"),
    ("pmic_i2c.scl", "p0_03"),
    ("pmic_interrupt", "p0_02"),
    ("analog.0", "p1_04"),
    ("analog.1", "p1_05"),
    ("analog.2", "p1_06"),
    ("analog.3", "p1_07"),
    ("analog.4", "p1_12"),
    ("analog.5", "p1_13"),
    ("digital.d5", "p1_14"),
    ("digital.d6", "p0_01"),
    ("digital.d9", "p2_10"),
    ("digital.d10", "p2_08"),
    ("digital.d11", "p0_00"),
    ("digital.d12", "p2_09"),
    ("digital.d13", "p2_07"),
];

#[derive(Debug, Clone)]
pub struct Mcu;

impl SubcircuitGenerator for Mcu {
    type Options = ();
    type Interface = McuPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: McuPorts) {
        let module = c.instantiate_part(Named("module", Bm15x::new()));
        for (signal, pin) in PIN_ASSIGNMENT {
            let port = ports.value(signal).expect("a port of the block");
            c.connect(module[pin], *port);
        }
        self.supply(c, &module, &ports);

        // The load capacitors of this crystal are in the nRF54L15.
        let crystal = c.instantiate_part(Named("crystal", Crystal32kHz::new()));
        c.connect(crystal.p1, module.p1_01_xl2);
        c.connect(crystal.p2, module.p1_00_xl1);

        let flash = c.instantiate_subcircuit(Named("flash", Flash));
        for (a, b) in [
            (flash.gnd, ports.gnd),
            (flash.vdd, ports.vdd),
            (flash.cs, module.p2_05),
            (flash.clk, ports.spi.sck),
            (flash.io0, ports.spi.mosi),
            (flash.io1, ports.spi.miso),
            (flash.io2, module.p2_03),
            (flash.io3, module.p2_00),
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
    fn supply(&self, c: &mut CircuitBuilder, module: &Bm15xNodes, ports: &McuPorts) {
        for pin in [
            module.gnd1,
            module.gnd2,
            module.gnd3,
            module.gnd4,
            module.gnd5,
            module.gnd6,
            module.gnd7,
            module.gnd8,
            module.gnd9,
        ] {
            c.connect(pin, ports.gnd);
        }
        c.connect(module.vdd1, ports.vdd);
        c.connect(module.vdd2, ports.vdd);
        bypass(c, "c_vdd", c_4u7(), ports.vdd, ports.gnd);
    }

    /// The antenna is on contacts 2 and 4 of its connector, and is tuned by a capacitor at each end.
    fn nfc(&self, c: &mut CircuitBuilder, module: &Bm15xNodes, gnd: Node) {
        let connector = c.instantiate_part(Named("nfc", NfcConnector::new()));
        for (contact, pin, name) in [
            (connector.p2, module.p1_02_nfc1, "c_nfc1"),
            (connector.p4, module.p1_03_nfc2, "c_nfc2"),
        ] {
            c.connect(contact, pin);
            let tuning = lcsc(Capacitor0402::new("300p"), "C126505");
            bypass(c, name, tuning, pin, gnd);
        }
        c.connect(connector.mount, gnd);
        for contact in [connector.p1, connector.p3, connector.p5] {
            c.no_connect(contact);
        }
    }

    fn pull_ups(&self, c: &mut CircuitBuilder, ports: &McuPorts) {
        // `dnp` alone would leave them in the simulation.
        let not_mounted = || {
            let resistor = r_10k().dnp().exclude_from_bom();
            resistor.with_spice(SpicePartInfo::Excluded)
        };
        let pull_ups: [(&str, Box<dyn Part>, Node); 4] = [
            ("r_scl", Box::new(not_mounted()), ports.i2c.scl),
            ("r_sda", Box::new(not_mounted()), ports.i2c.sda),
            ("r_pmic_scl", Box::new(r_10k()), ports.pmic_i2c.scl),
            ("r_pmic_sda", Box::new(r_10k()), ports.pmic_i2c.sda),
        ];
        for (name, resistor, signal) in pull_ups {
            let resistor = c.instantiate_part(Named(name, resistor));
            c.connect(resistor["1"], ports.vdd);
            c.connect(resistor["2"], signal);
        }
    }

    fn buttons_and_led(&self, c: &mut CircuitBuilder, module: &Bm15xNodes, ports: &McuPorts) {
        let reset = c.instantiate_part(Named("button_reset", PushButton::new()));
        c.connect(reset.p1, ports.gnd);
        c.connect(reset.p2, ports.reset);
        let user = c.instantiate_part(Named("button_user", PushButton::new()));
        c.connect(user.p1, ports.digital.d11);
        c.connect(user.p2, ports.gnd);

        let led = c.instantiate_part(Named("led", Led0603::new()));
        let resistor = lcsc(Resistor0402::new("470"), "C25117");
        let resistor = c.instantiate_part(Named("r_led", resistor));
        c.connect(led.anode, module.p2_06);
        c.connect(led.cathode, resistor.p1);
        c.connect(resistor.p2, ports.gnd);
    }

    /// SWD of the module, for another debugger than the one on the board.
    fn test_points(&self, c: &mut CircuitBuilder, ports: &McuPorts) {
        for (name, signal) in [
            ("tp_swdio", ports.swdio),
            ("tp_reset", ports.reset),
            ("tp_swdclk", ports.swdclk),
        ] {
            let point = c.instantiate_part(Named(name, TestPoint2mm::new().dnp()));
            c.connect(point.p1, signal);
        }
        // Only this one is left out of the BOM in the original.
        let point = TestPoint2mm::new().dnp().exclude_from_bom();
        let point = c.instantiate_part(Named("tp_gnd", point));
        c.connect(point.p1, ports.gnd);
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
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: FlashPorts) {
        let flash = c.instantiate_part(Named("flash", W25q16::new()));
        for (pin, port) in [
            (flash.gnd, ports.gnd),
            (flash.ep, ports.gnd),
            (flash.vcc, ports.vdd),
            (flash.cs, ports.cs),
            (flash.clk, ports.clk),
            (flash.io0, ports.io0),
            (flash.io1, ports.io1),
            (flash.io2, ports.io2),
            (flash.io3, ports.io3),
        ] {
            c.connect(pin, port);
        }
        bypass(c, "c_vdd", c_100n(), ports.vdd, ports.gnd);
    }
}
