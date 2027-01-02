//! The module with the nRF52840, its crystal for the sleep, the buttons, the LED and the pads to program it.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    parts::PartExt,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{Crystal32kHz, E73, E73Nodes, Led, PushButton, between, capacitor, resistor, test_pad},
    signals::{I2c, Light, Soil},
};

#[derive(Interface)]
pub struct McuPorts<T = Node> {
    pub v3: T,
    pub gnd: T,
    pub soil: Soil<T>,
    pub light: Light<T>,
    pub i2c: I2c<T>,
}

/// Pins of the module that nothing is connected to, by their numbers.
const UNUSED_PINS: [&str; 23] = [
    // Ports
    "1", "2", "6", "9", "12", "14", "16", "17", "18", "20", "22", "28", "30", "32", "34", "36",
    "38", "40", "41", "42", // USB
    "27", "29", "31",
];

#[derive(Debug, Clone)]
pub struct Mcu;

impl SubcircuitGenerator for Mcu {
    type Options = ();
    type Interface = McuPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: McuPorts) {
        let McuPorts { v3, gnd, .. } = ports;
        let module = c.instantiate_part(Named("module", E73::new()));
        // Both supplies on the same voltage: the first regulator of the chip, for 5 V, is not used.
        c.connect(module.vdd, v3);
        c.connect(module.vddh, v3);
        c.no_connect(module.dcch);
        c.connect(module.gnd1, gnd);
        c.connect(module.gnd2, gnd);
        // The manual of the module says to connect this one too: see `differences.md`.
        c.no_connect(module.gnd3);
        for pin in UNUSED_PINS {
            c.no_connect(module[pin]);
        }

        c.connect(module.p0_05_ain3, ports.soil.pwm);
        c.connect(module.p0_03_ain1, ports.soil.level);
        c.connect(module.p0_29_ain5, ports.light.supply);
        c.connect(module.p0_02_ain0, ports.light.level);
        c.connect(module.p0_13, ports.i2c.scl);
        c.connect(module.p0_24, ports.i2c.sda);

        self.crystal(c, &module, gnd);
        self.buttons_and_led(c, &module, gnd);
        self.test_pads(c, &module, v3, gnd);
    }
}

impl Mcu {
    /// The clock that runs while the board sleeps.
    fn crystal(&self, c: &mut CircuitBuilder, module: &E73Nodes, gnd: Node) {
        let (xl1, xl2) = (module.p0_00_xl1, module.p0_01_xl2);
        between(c, "crystal", Crystal32kHz::new(), xl2, xl1);
        between(c, "c_xl1", capacitor("12p"), gnd, xl1);
        between(c, "c_xl2", capacitor("12p"), xl2, gnd);
    }

    fn buttons_and_led(&self, c: &mut CircuitBuilder, module: &E73Nodes, gnd: Node) {
        // The pull-ups are in the chip.
        between(c, "button", PushButton::new(), module.p0_30_ain6, gnd);
        // The same button, but the original calls it `RST1`.
        let reset = PushButton::new().with_ref_prefix("RST");
        between(c, "reset", reset, module.p0_18_reset, gnd);
        let led = c.instantiate_part(Named("led", Led::new()));
        between(c, "r_led", resistor("1k"), led.a, module.p0_28_ain4);
        c.connect(led.k, gnd);
    }

    /// Six pads in a row at the edge of the board, for a programmer with spring contacts.
    fn test_pads(&self, c: &mut CircuitBuilder, module: &E73Nodes, v3: Node, gnd: Node) {
        for (name, text, node) in [
            ("tp_swdio", "IO", module.swdio),
            ("tp_swdclk", "CLK", module.swdclk),
            ("tp_reset", "RST", module.p0_18_reset),
            ("tp_v3", "VCC", v3),
            ("tp_gnd", "GND", gnd),
            ("tp_p0_10", "0.10", module.p0_10_nfc2),
        ] {
            test_pad(c, name, text, node);
        }
    }
}
