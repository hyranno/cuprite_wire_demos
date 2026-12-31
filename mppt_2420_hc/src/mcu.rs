//! The microcontroller with what belongs to it, the flash memory and the status LEDs (the sheet `MCU`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    erc::ErcRule,
    naming::NetLabel,
    parts::{Part, PartExt},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{
        Capacitor0603, DualLed, Resistor0603, Resonator, Stm32g431cb, SwdHeader, UartHeader,
        W25q80, between, c_2u2, test_point,
    },
    signals::{CanSignals, HalfBridgePwm, Measurements, Spi, UextSignals},
};

#[derive(Interface)]
pub struct McuPorts<T = Node> {
    pub v3v3: T,
    pub gnd: T,
    pub pwm: HalfBridgePwm<T>,
    pub measurements: Measurements<T>,
    pub load_disable: T,
    /// The clock of the charge pump.
    pub charge_pump: T,
    pub can: CanSignals<T>,
    pub uext: UextSignals<T>,
    pub flash: Spi<T>,
    /// The two sides of each LED.
    pub leds: [[T; 2]; 2],
    /// From the peripheral that the board supplies.
    pub peripheral_info: T,
}

#[derive(Debug, Clone)]
pub struct Mcu;

impl SubcircuitGenerator for Mcu {
    type Options = ();
    type Interface = McuPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: McuPorts) {
        let McuPorts { v3v3, gnd, .. } = ports;
        let c_100n = || Capacitor0603::new("100nF");
        let mcu = c.instantiate_part(Named("mcu", Stm32g431cb::new()));

        for pin in [mcu.vbat, mcu.vdd1, mcu.vdd2, mcu.vdd3] {
            c.connect(pin, v3v3);
        }
        for pin in [mcu.vssa, mcu.vss1, mcu.vss2, mcu.vss3] {
            c.connect(pin, gnd);
        }
        for name in ["c_vdd1", "c_vdd2", "c_vdd3"] {
            between(c, name, c_100n(), v3v3, gnd);
        }
        between(c, "c_vdd4", c_2u2(), v3v3, gnd);

        between(c, "r_vdda", Resistor0603::new("47R"), mcu.vdda, v3v3);
        between(c, "c_vdda1", Capacitor0603::new("10nF"), mcu.vdda, gnd);
        between(c, "c_vdda2", c_2u2(), mcu.vdda, gnd);
        // ERC does not see that it comes through the resistor.
        c.power_flag(mcu.vdda);
        // The microcontroller makes this voltage itself.
        between(c, "c_vref1", c_100n(), mcu.vref, gnd);
        between(c, "c_vref2", c_2u2(), mcu.vref, gnd);

        between(c, "c_reset", c_100n(), mcu.nrst, gnd);
        let resonator = c.instantiate_part(Named("resonator", Resonator::new()));
        c.connect(resonator.x1, mcu.pf1);
        c.connect(resonator.x2, mcu.pf0);
        c.connect(resonator.gnd, gnd);

        let swd = c.instantiate_part(Named("swd", SwdHeader::new()));
        c.connect(swd.vcc, v3v3);
        c.connect(swd.gnd, gnd);
        c.connect(swd.swclk, mcu.pa14);
        c.connect(swd.swdio, mcu.pa13);
        c.connect(swd.nrst, mcu.nrst);
        let uart = c.instantiate_part(Named("uart", UartHeader::new()));
        c.connect(uart.tx, mcu.pa9);
        c.connect(uart.rx, mcu.pa10);

        // Also BOOT0: low during a reset, to start from the flash memory of the microcontroller.
        c.connect(mcu.pb8, ports.charge_pump);
        between(c, "r_boot0", Resistor0603::new("1M"), gnd, mcu.pb8);

        let UextSignals { uart, i2c, spi } = ports.uext;
        let [[led1_a, led1_b], [led2_a, led2_b]] = ports.leds;
        for (pin, signal) in [
            (mcu.pa8, ports.pwm.high),
            (mcu.pc13, ports.pwm.low),
            (mcu.pb0, ports.measurements.v_solar),
            (mcu.pb1, ports.measurements.v_battery),
            (mcu.pa0, ports.measurements.i_inductor),
            (mcu.pa4, ports.measurements.i_inductor_reference),
            (mcu.pa1, ports.measurements.i_load),
            (mcu.pa7, ports.measurements.i_load_fast),
            (mcu.pb12, ports.measurements.temperature),
            (mcu.pb2, ports.load_disable),
            (mcu.pa12, ports.can.tx),
            (mcu.pa11, ports.can.rx),
            (mcu.pb11, ports.can.standby),
            (mcu.pa2, uart.tx),
            (mcu.pa3, uart.rx),
            (mcu.pa15, i2c.scl),
            (mcu.pb7, i2c.sda),
            (mcu.pb3, spi.sck),
            (mcu.pb4, spi.miso),
            (mcu.pb5, spi.mosi),
            (mcu.pb6, spi.cs),
            (mcu.pb13, ports.flash.sck),
            (mcu.pb14, ports.flash.miso),
            (mcu.pb15, ports.flash.mosi),
            (mcu.pa5, ports.flash.cs),
            (mcu.pa6, led1_a),
            (mcu.pc14, led1_b),
            (mcu.pb9, led2_a),
            (mcu.pc15, led2_b),
            (mcu.pb10, ports.peripheral_info),
        ] {
            c.connect(pin, signal);
        }

        c.label(mcu.vdda, NetLabel::global("VDDA"));
        c.label(mcu.vref, NetLabel::global("VREF"));
        for (node, name) in [
            (mcu.nrst, "~{RESET}"),
            (mcu.pf0, "OSC_IN"),
            (mcu.pf1, "OSC_OUT"),
            (mcu.pa14, "SWCLK"),
            (mcu.pa13, "SWDIO"),
            (mcu.pa9, "USART1_TX"),
            (mcu.pa10, "USART1_RX"),
        ] {
            c.label(node, NetLabel::local(name));
        }
    }
}

#[derive(Interface)]
pub struct FlashPorts<T = Node> {
    pub v3v3: T,
    pub gnd: T,
    pub spi: Spi<T>,
}

/// A flash memory for the log.
#[derive(Debug, Clone)]
pub struct Flash;

impl SubcircuitGenerator for Flash {
    type Options = ();
    type Interface = FlashPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: FlashPorts) {
        let FlashPorts { v3v3, gnd, spi } = ports;
        let flash = c.instantiate_part(Named("flash", W25q80::new()));
        for pin in [flash.vcc, flash.io2, flash.io3] {
            c.connect(pin, v3v3);
        }
        // They are inputs, write protect and hold, as long as the firmware does not use four data lines.
        c.erc_allow_pin(flash.io2, ErcRule::PinToPin);
        c.erc_allow_pin(flash.io3, ErcRule::PinToPin);
        c.connect(flash.gnd, gnd);
        c.connect(flash.cs, spi.cs);
        between(c, "c_flash", Capacitor0603::new("100nF"), v3v3, gnd);
        between(c, "r_cs", Resistor0603::new("2.2k"), spi.cs, v3v3);
        between(c, "r_clk", Resistor0603::new("100k"), gnd, flash.clk);

        let series = || Resistor0603::new("47R");
        between(c, "r_sck", series(), flash.clk, spi.sck);
        between(c, "r_miso", series(), spi.miso, flash.do_io1);
        between(c, "r_mosi", series(), spi.mosi, flash.di_io0);
    }
}

/// The two sides of the LED.
#[derive(Interface)]
pub struct StatusLedPorts<T = Node> {
    pub a: T,
    pub b: T,
}

/// Red or green, by the direction of the current between two pins of the microcontroller.
#[derive(Debug, Clone)]
pub struct StatusLed {
    /// Another part that fits. The original has one for the first LED only.
    pub alternative: Option<&'static str>,
}

impl SubcircuitGenerator for StatusLed {
    type Options = ();
    type Interface = StatusLedPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: StatusLedPorts) {
        let StatusLedPorts { a, b } = ports;
        let mut led: Box<dyn Part> = Box::new(DualLed::new());
        if let Some(alternative) = self.alternative {
            led = Box::new(led.with_field("Remarks", format!("Alternative: {alternative}")));
        }
        let led = c.instantiate_part(Named("led", led));
        between(c, "r", Resistor0603::new("1k"), led["a1"], a);
        c.connect(led["k2"], led["a1"]);
        c.connect(led["k1"], b);
        c.connect(led["a2"], b);
        test_point(c, "tp_a", led["a1"]);
        test_point(c, "tp_b", b);
    }
}
