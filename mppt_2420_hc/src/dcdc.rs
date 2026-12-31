//! The DC/DC converter from the solar panel to the battery (the sheet `DC/DC`, but for the measurements).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    parts::PartExt,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{
        BatteryCapacitor, Capacitor0603, Capacitor0805, D1n4148, FilmCapacitor, GateResistor,
        Lm5107, MainInductor, PowerMosfet, Resistor0603, SnubberResistor, SolarCapacitor, Ss14fl,
        Varistor, between, c_2u2, diode, for_100v, test_point,
    },
    signals::HalfBridgePwm,
};

#[derive(Interface)]
pub struct HalfBridgePorts<T = Node> {
    pub solar_pos: T,
    pub v12: T,
    pub gnd: T,
    pub pwm: HalfBridgePwm<T>,
    /// The output of the driver for the lower MOSFET, which the protection of the input uses too.
    pub low_drive: T,
    /// The end of the main inductor at the battery side.
    pub inductor: T,
}

/// Two MOSFETs with their driver, the capacitors of the solar side and the main inductor.
#[derive(Debug, Clone)]
pub struct HalfBridge;

impl SubcircuitGenerator for HalfBridge {
    type Options = ();
    type Interface = HalfBridgePorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: HalfBridgePorts) {
        let HalfBridgePorts {
            solar_pos,
            v12,
            gnd,
            pwm,
            low_drive,
            inductor,
        } = ports;
        between(c, "c_solar1", SolarCapacitor::new(), solar_pos, gnd);
        between(c, "c_solar2", SolarCapacitor::new(), solar_pos, gnd);
        between(c, "c_solar3", Capacitor0805::new("1µF"), solar_pos, gnd);
        between(c, "c_solar4", Capacitor0805::new("100nF"), solar_pos, gnd);

        let q_high = c.instantiate_part(Named("q_high", PowerMosfet::new()));
        let q_low = c.instantiate_part(Named("q_low", PowerMosfet::new()));
        let switch = q_low.d;
        c.connect(q_high.d, solar_pos);
        c.connect(q_high.s, switch);
        c.connect(q_low.s, gnd);
        between(c, "l_main", MainInductor::new(), switch, inductor);

        // Damps the ringing of the switch node.
        let snubber = c.add_node();
        let c_snubber = Capacitor0603::new("2.2nF").with_field("Remarks", "100V, C0G");
        between(c, "c_snubber", c_snubber, switch, snubber);
        between(c, "r_snubber1", SnubberResistor::new(), gnd, snubber);
        between(c, "r_snubber2", SnubberResistor::new(), gnd, snubber);

        let driver = c.instantiate_part(Named("driver", Lm5107::new()));
        c.connect(driver.vdd, v12);
        c.connect(driver.vss, gnd);
        c.connect(driver.hs, switch);
        c.connect(driver.hi, pwm.high);
        c.connect(driver.li, pwm.low);
        c.connect(driver.lo, low_drive);
        between(c, "c_driver", c_2u2(), v12, gnd);

        // The diodes switch the MOSFETs off faster than on.
        between(c, "r_high", GateResistor::new(), q_high.g, driver.ho);
        diode(c, "d_high", Ss14fl::new(), q_high.g, driver.ho);
        between(c, "r_low", GateResistor::new(), q_low.g, driver.lo);
        diode(c, "d_low", Ss14fl::new(), q_low.g, driver.lo);

        // The supply of the upper half, charged while the lower MOSFET is on.
        let [charge, boot] = std::array::from_fn(|_| c.add_node());
        between(c, "r_boot", GateResistor::new(), charge, v12);
        diode(c, "d_boot", D1n4148::new(), charge, driver.hb);
        between(c, "r_boot2", GateResistor::new(), driver.hb, boot);
        between(c, "c_boot", Capacitor0603::new("100nF"), boot, switch);

        test_point(c, "tp_pwm_high", pwm.high);
        test_point(c, "tp_pwm_low", pwm.low);
        test_point(c, "tp_solar", solar_pos);
        for (node, name) in [
            (switch, "SW_NODE"),
            (driver.ho, "HS_DRV"),
            (low_drive, "LS_DRV"),
            (inductor, "SHUNT_DCDC_P"),
        ] {
            c.label(node, NetLabel::local(name));
        }
        // For the simulations.
        c.sim_alias(q_low.g, "LOW_GATE");
        c.sim_alias(driver.hb, "BOOT_SUPPLY");
        c.sim_alias(boot, "BOOT");
    }
}

#[derive(Interface)]
pub struct SolarInputPorts<T = Node> {
    pub solar_pos: T,
    /// The negative terminal of the panel. It is a diode voltage below GND while the converter does not run.
    pub solar_neg: T,
    pub gnd: T,
    pub low_drive: T,
}

/// A MOSFET between the panel and GND. Its body diode lets the current of the panel pass, but not that of a panel with the
/// wrong polarity, nor one from the battery into the panel at night. While the converter runs, the MOSFET is on and loses
/// less than the diode.
#[derive(Debug, Clone)]
pub struct SolarInput;

impl SubcircuitGenerator for SolarInput {
    type Options = ();
    type Interface = SolarInputPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: SolarInputPorts) {
        let SolarInputPorts {
            solar_pos,
            solar_neg,
            gnd,
            low_drive,
        } = ports;
        between(c, "varistor", Varistor::new(), solar_pos, solar_neg);
        between(c, "c_input", for_100v("10nF"), solar_pos, solar_neg);

        // The pulses for the lower MOSFET charge the gate, and it stays charged between them.
        let q = c.instantiate_part(Named("q_reverse", PowerMosfet::new()));
        c.connect(q.d, solar_neg);
        c.connect(q.s, gnd);
        diode(c, "d_gate", Ss14fl::new(), low_drive, q.g);
        between(c, "r_gate_off", Resistor0603::new("1M"), q.g, gnd);

        test_point(c, "tp_solar_neg", solar_neg);
    }
}

#[derive(Interface)]
pub struct BatteryFilterPorts<T = Node> {
    /// Before the shunt.
    pub inductor: T,
    /// After it.
    pub battery: T,
    pub gnd: T,
}

/// The capacitors of the battery side.
#[derive(Debug, Clone)]
pub struct BatteryFilter;

impl SubcircuitGenerator for BatteryFilter {
    type Options = ();
    type Interface = BatteryFilterPorts;
    type ProbePoints = ();

    fn construct_subcircuit(
        &self,
        _options: &(),
        c: &mut CircuitBuilder,
        ports: BatteryFilterPorts,
    ) {
        let BatteryFilterPorts {
            inductor,
            battery,
            gnd,
        } = ports;
        between(c, "c_film1", FilmCapacitor::new(), inductor, gnd);
        between(c, "c_film2", FilmCapacitor::new(), gnd, battery);
        between(c, "c_bulk1", BatteryCapacitor::new(), battery, gnd);
        between(c, "c_bulk2", BatteryCapacitor::new(), battery, gnd);
        test_point(c, "tp_battery", battery);
    }
}
