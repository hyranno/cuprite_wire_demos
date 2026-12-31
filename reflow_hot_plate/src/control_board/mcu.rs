//! The microcontroller with its crystal, reset, supply filters and the header for the debugger.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{
        Capacitor0603, Crystal, FerriteBead0603, Inductor0603, ResetButton, Resistor0603,
        Stm32f103cb, SwdHeader, between, test_point,
    },
    signals::{AuxSignals, PanelSignals, StageLeds, ThermocoupleBus, UsbData},
};

#[derive(Interface)]
pub struct McuPorts<T = Node> {
    pub v3v3: T,
    pub gnd: T,
    /// 3.3 V behind the ferrite bead, for what belongs to the microcontroller.
    pub vdd: T,
    pub panel: PanelSignals<T>,
    pub aux: AuxSignals<T>,
    pub leds: StageLeds<T>,
    pub buzzer: T,
    pub usb: UsbData<T>,
    pub thermocouple: ThermocoupleBus<T>,
    /// Analog: the amplified voltage of the PT100.
    pub pt100: T,
    /// PWM.
    pub heater: T,
}

#[derive(Debug, Clone)]
pub struct Mcu;

impl SubcircuitGenerator for Mcu {
    type Options = ();
    type Interface = McuPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: McuPorts) {
        let McuPorts { v3v3, gnd, vdd, .. } = ports;
        let c_100n = || Capacitor0603::new("100n");
        let mcu = c.instantiate_part(Named("mcu", Stm32f103cb::new()));

        between(c, "fb_vdd", FerriteBead0603::new("470R"), vdd, v3v3);
        for pin in [mcu.vbat, mcu.vdd1, mcu.vdd2, mcu.vdd3] {
            c.connect(pin, vdd);
        }
        for name in ["c_vdd1", "c_vdd2", "c_vdd3"] {
            between(c, name, c_100n(), vdd, gnd);
        }
        let vdda = mcu.vdda;
        between(c, "l_vdda", Inductor0603::new("10u"), v3v3, vdda);
        between(c, "c_vdda", Capacitor0603::new("1u"), vdda, gnd);
        between(c, "c_vdda_hf", c_100n(), vdda, gnd);
        for pin in [mcu.vssa, mcu.vss1, mcu.vss2, mcu.vss3] {
            c.connect(pin, gnd);
        }
        test_point(c, "tp_vdd", vdd);
        test_point(c, "tp_vdda", vdda);
        // ERC does not see that they come through the bead and the inductor.
        c.power_flag(vdd);
        c.power_flag(vdda);

        between(c, "r_reset", Resistor0603::new("10k"), vdd, mcu.nrst);
        between(c, "c_reset", c_100n(), mcu.nrst, gnd);
        between(c, "reset", ResetButton::new(), gnd, mcu.nrst);
        // Starts from the flash memory.
        between(c, "r_boot0", Resistor0603::new("10k"), gnd, mcu.boot0);

        let crystal = c.instantiate_part(Named("crystal", Crystal::new()));
        c.connect(crystal.x1, mcu.pd0);
        c.connect(crystal.x2, mcu.pd1);
        c.connect(crystal.case1, gnd);
        c.connect(crystal.case2, gnd);
        between(c, "c_crystal1", Capacitor0603::new("10p"), mcu.pd0, gnd);
        between(c, "c_crystal2", Capacitor0603::new("10p"), mcu.pd1, gnd);

        let swd = c.instantiate_part(Named("swd", SwdHeader::new()));
        for (contact, node) in [
            (swd.p1, vdd),
            (swd.p2, mcu.pa14),
            (swd.p3, gnd),
            (swd.p4, mcu.pa13),
            (swd.p5, mcu.nrst),
            (swd.p6, mcu.pb3),
        ] {
            c.connect(contact, node);
        }

        let PanelSignals {
            down,
            up,
            right,
            left,
            status,
            scl,
            sda,
        } = ports.panel;
        for (pin, signal) in [
            (mcu.pc13, up),
            (mcu.pc14, down),
            (mcu.pb8, left),
            (mcu.pb9, right),
            (mcu.pb5, status),
            (mcu.pb6, scl),
            (mcu.pb7, sda),
            // I2C2 and SPI2
            (mcu.pb10, ports.aux.scl),
            (mcu.pb11, ports.aux.sda),
            (mcu.pb12, ports.aux.cs),
            (mcu.pb13, ports.aux.sck),
            (mcu.pb14, ports.aux.miso),
            (mcu.pb15, ports.aux.mosi),
            (mcu.pa7, ports.leds.preheat),
            (mcu.pb0, ports.leds.soak),
            (mcu.pb1, ports.leds.reflow),
            (mcu.pb2, ports.leds.cooling),
            (mcu.pc15, ports.buzzer),
            (mcu.pa11, ports.usb.dm),
            (mcu.pa12, ports.usb.dp),
            (mcu.pa4, ports.thermocouple.cs),
            (mcu.pa5, ports.thermocouple.sck),
            (mcu.pa6, ports.thermocouple.so),
            (mcu.pa1, ports.pt100),
            (mcu.pb4, ports.heater),
        ] {
            c.connect(pin, signal);
        }
        for unused in [
            mcu.pa0, mcu.pa2, mcu.pa3, mcu.pa8, mcu.pa9, mcu.pa10, mcu.pa15,
        ] {
            c.no_connect(unused);
        }

        c.label(vdda, NetLabel::global("VDDA"));
        for (node, name) in [
            (mcu.nrst, "NRST"),
            (mcu.pd0, "HSE_IN"),
            (mcu.pd1, "HSE_OUT"),
            (mcu.pa14, "SWCLK"),
            (mcu.pa13, "SWDIO"),
            (mcu.pb3, "SWO"),
        ] {
            c.label(node, NetLabel::local(name));
        }
    }
}
