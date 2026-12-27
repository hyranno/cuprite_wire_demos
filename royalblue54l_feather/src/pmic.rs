//! Power: USB input, battery charger, the 3 supplies of the board and the RGB LED (sheet `nPM1300`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    erc::ErcRule,
    parts::Part,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{
    Capacitor0402, Capacitor0603, ClosedJumper, Inductor0603, Npm1300, Resistor0402, RgbLed, lcsc,
};

/// What the PMIC connects to on the rest of the board.
#[derive(Interface)]
pub struct PmicPorts<T = Node> {
    /// 5 V from the USB connector.
    pub usb_vbus: T,
    pub usb_cc1: T,
    pub usb_cc2: T,
    pub battery: T,
    pub gnd: T,
    /// The USB supply behind the input protection of the PMIC (net `VBUS` of the original).
    pub vbus_out: T,
    /// Battery or USB, whichever supplies the board.
    pub vsys: T,
    /// The output of buck 2, which supplies the logic.
    pub vdd: T,
    pub sda: T,
    pub scl: T,
    pub interrupt: T,
    pub enable: T,
    /// Ship mode / hold: wakes the PMIC when pulled low.
    pub ship_hold: T,
}

#[derive(Debug, Clone)]
pub struct Pmic;

impl SubcircuitGenerator for Pmic {
    type Options = ();
    type Interface = PmicPorts;

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: PmicPorts) {
        let pmic = c.instantiate_part(Named("pmic", Npm1300::new()));
        for (pin, port) in [
            ("vbus", ports.usb_vbus),
            ("cc1", ports.usb_cc1),
            ("cc2", ports.usb_cc2),
            ("vbat", ports.battery),
            ("vbusout", ports.vbus_out),
            ("vsys", ports.vsys),
            ("pvdd", ports.vsys),
            ("vddio", ports.vdd),
            ("sda", ports.sda),
            ("scl", ports.scl),
            ("gpio0", ports.interrupt),
            ("gpio1", ports.enable),
            ("shphld", ports.ship_hold),
            ("pvss1", ports.gnd),
            ("pvss2", ports.gnd),
            ("avss", ports.gnd),
        ] {
            c.connect(pmic[pin], port);
        }
        for pin in ["gpio2", "gpio3", "gpio4"] {
            c.no_connect(pmic[pin]);
        }

        let mut bypass = |name: &str, capacitor: Box<dyn Part>, rail: Node| {
            let capacitor = c.instantiate_part(Named(name, capacitor));
            c.connect(capacitor["1"], rail);
            c.connect(capacitor["2"], ports.gnd);
        };
        let c_10u = || Box::new(lcsc(Capacitor0603::new("10u"), "C96446"));
        let c_1u = || Box::new(lcsc(Capacitor0603::new("1u"), "C15849"));
        bypass("c_usb", c_1u(), ports.usb_vbus);
        bypass("c_vbus_out", c_1u(), ports.vbus_out);
        bypass(
            "c_battery",
            Box::new(lcsc(Capacitor0603::new("2.2u"), "C23630")),
            ports.battery,
        );
        bypass("c_vsys1", c_10u(), ports.vsys);
        bypass("c_vsys2", c_10u(), ports.vsys);
        bypass("c_vsys3", c_10u(), ports.vsys);
        bypass("c_buck2", c_10u(), pmic["vout2"]);
        bypass(
            "c_vdd",
            Box::new(lcsc(Capacitor0402::new("100n"), "C307331")),
            ports.vdd,
        );

        self.buck2(c, &pmic, &ports);
        self.unused_functions(c, &pmic, &ports);
        self.rgb_led(c, &pmic, &ports);
    }
}

type Pins = cuprite_wire::circuit::PartNodes;

impl Pmic {
    /// Buck 2 makes VDD. The resistor at VSET2 selects the voltage at power-up.
    fn buck2(&self, c: &mut CircuitBuilder, pmic: &Pins, ports: &PmicPorts) {
        let inductor =
            c.instantiate_part(Named("l_buck2", lcsc(Inductor0603::new("2.2u"), "C337910")));
        c.connect(pmic["sw2"], inductor["2"]);
        c.connect(inductor["1"], pmic["vout2"]);

        let vset = c.instantiate_part(Named("r_vset2", lcsc(Resistor0402::new("330k"), "C25778")));
        c.connect(pmic["vset2"], vset["1"]);
        c.connect(vset["2"], ports.gnd);

        let jumper = c.instantiate_part(Named("jp_vdd", ClosedJumper::new()));
        c.connect(pmic["vout2"], jumper["1"]);
        c.connect(jumper["2"], ports.vdd);
        // The jumper is closed, so VOUT2 drives VDD, which ERC cannot see through passive pins.
        c.power_flag(ports.vdd);
    }

    /// Buck 1, the load switches and the thermistor input are not used.
    fn unused_functions(&self, c: &mut CircuitBuilder, pmic: &Pins, ports: &PmicPorts) {
        c.no_connect(pmic["sw1"]);
        c.connect(pmic["vout1"], ports.vsys);
        for pin in ["vset1", "ntc", "lsin1", "lsout1", "lsin2", "lsout2"] {
            c.connect(pmic[pin], ports.gnd);
        }
        // Outputs on another output (VSYS) and on GND, as in the original; see `differences.md`. We have not
        // checked them against the datasheet. A conflict of two outputs has to be allowed for both.
        for pin in ["vout1", "vsys", "lsout1", "lsout2"] {
            c.erc_allow_pin(pmic[pin], ErcRule::PinToPin);
        }
    }

    fn rgb_led(&self, c: &mut CircuitBuilder, pmic: &Pins, ports: &PmicPorts) {
        let led = c.instantiate_part(Named("led_rgb", RgbLed::new()));
        c.connect(led["anode"], ports.vsys);
        for (driver, color) in [("led0", "red"), ("led1", "green"), ("led2", "blue")] {
            c.connect(pmic[driver], led[color]);
        }
    }
}
