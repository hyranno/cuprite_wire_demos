//! Power: USB input, battery charger, the 3 supplies of the board and the RGB LED (sheet `nPM1300`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    erc::ErcRule,
    parts::Part,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{
        Capacitor0402, Capacitor0603, ClosedJumper, Inductor0603, Npm1300, Npm1300Nodes,
        Resistor0402, RgbLed, lcsc,
    },
    signals::I2cPorts,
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
    pub i2c: I2cPorts<T>,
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
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: PmicPorts) {
        let pmic = c.instantiate_part(Named("pmic", Npm1300::new()));
        for (pin, port) in [
            (pmic.vbus, ports.usb_vbus),
            (pmic.cc1, ports.usb_cc1),
            (pmic.cc2, ports.usb_cc2),
            (pmic.vbat, ports.battery),
            (pmic.vbusout, ports.vbus_out),
            (pmic.vsys, ports.vsys),
            (pmic.pvdd, ports.vsys),
            (pmic.vddio, ports.vdd),
            (pmic.sda, ports.i2c.sda),
            (pmic.scl, ports.i2c.scl),
            (pmic.gpio0, ports.interrupt),
            (pmic.gpio1, ports.enable),
            (pmic.shphld, ports.ship_hold),
            (pmic.pvss1, ports.gnd),
            (pmic.pvss2, ports.gnd),
            (pmic.avss, ports.gnd),
        ] {
            c.connect(pin, port);
        }
        for pin in [pmic.gpio2, pmic.gpio3, pmic.gpio4] {
            c.no_connect(pin);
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
        bypass("c_buck2", c_10u(), pmic.vout2);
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

impl Pmic {
    /// Buck 2 makes VDD. The resistor at VSET2 selects the voltage at power-up.
    fn buck2(&self, c: &mut CircuitBuilder, pmic: &Npm1300Nodes, ports: &PmicPorts) {
        let inductor =
            c.instantiate_part(Named("l_buck2", lcsc(Inductor0603::new("2.2u"), "C337910")));
        c.connect(pmic.sw2, inductor.p2);
        c.connect(inductor.p1, pmic.vout2);

        let vset = c.instantiate_part(Named("r_vset2", lcsc(Resistor0402::new("330k"), "C25778")));
        c.connect(pmic.vset2, vset.p1);
        c.connect(vset.p2, ports.gnd);

        let jumper = c.instantiate_part(Named("jp_vdd", ClosedJumper::new()));
        c.connect(pmic.vout2, jumper.p1);
        c.connect(jumper.p2, ports.vdd);
        // The jumper is closed, so VOUT2 drives VDD, which ERC cannot see through passive pins.
        c.power_flag(ports.vdd);
    }

    /// Buck 1, the load switches and the thermistor input are not used.
    fn unused_functions(&self, c: &mut CircuitBuilder, pmic: &Npm1300Nodes, ports: &PmicPorts) {
        c.no_connect(pmic.sw1);
        c.connect(pmic.vout1, ports.vsys);
        for pin in [
            pmic.vset1,
            pmic.ntc,
            pmic.lsin1,
            pmic.lsout1,
            pmic.lsin2,
            pmic.lsout2,
        ] {
            c.connect(pin, ports.gnd);
        }
        // Outputs on another output (VSYS) and on GND, as in the original; see `differences.md`. We have not
        // checked them against the datasheet. A conflict of two outputs has to be allowed for both.
        for pin in [pmic.vout1, pmic.vsys, pmic.lsout1, pmic.lsout2] {
            c.erc_allow_pin(pin, ErcRule::PinToPin);
        }
    }

    fn rgb_led(&self, c: &mut CircuitBuilder, pmic: &Npm1300Nodes, ports: &PmicPorts) {
        let led = c.instantiate_part(Named("led_rgb", RgbLed::new()));
        c.connect(led.anode, ports.vsys);
        for (driver, color) in [
            (pmic.led0, led.red),
            (pmic.led1, led.green),
            (pmic.led2, led.blue),
        ] {
            c.connect(driver, color);
        }
    }
}
