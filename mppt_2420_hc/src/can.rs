//! The CAN bus on two RJ45 connectors, with the supply of the bus (the sheet `CAN`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    parts::PartExt,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{
        CAN, CONFIG, Capacitor0603, Nrvts260, Polyfuse, Rj45, Tcan334, TerminationJumper,
        TerminationResistor, between, diode, test_point,
    },
    signals::CanSignals,
};

#[derive(Interface)]
pub struct CanPorts<T = Node> {
    pub battery: T,
    pub v3v3: T,
    pub gnd: T,
    pub signals: CanSignals<T>,
}

#[derive(Debug, Clone)]
pub struct Can;

impl SubcircuitGenerator for Can {
    type Options = ();
    type Interface = CanPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: CanPorts) {
        let CanPorts {
            battery,
            v3v3,
            gnd,
            signals,
        } = ports;
        let transceiver = c.instantiate_part(Named("transceiver", Tcan334::new()));
        c.connect(transceiver.vcc, v3v3);
        c.connect(transceiver.gnd, gnd);
        c.connect(transceiver.txd, signals.tx);
        c.connect(transceiver.rxd, signals.rx);
        c.connect(transceiver.stb, signals.standby);
        c.no_connect(transceiver.shdn);
        let c_transceiver = Capacitor0603::new("100nF").with_field(CONFIG, CAN);
        between(c, "c_transceiver", c_transceiver, v3v3, gnd);

        let [bus_gnd, bus_supply, terminated] = std::array::from_fn(|_| c.add_node());
        let (high, low) = (transceiver.canh, transceiver.canl);
        between(c, "termination", TerminationJumper::new(), high, terminated);
        between(
            c,
            "r_termination",
            TerminationResistor::new(),
            terminated,
            low,
        );

        // The diodes prevent loops through the grounds of several devices, the fuses an overcurrent if several feed the bus.
        diode(c, "d_supply", Nrvts260::new(), battery, bus_supply);
        diode(c, "d_gnd", Nrvts260::new(), bus_gnd, gnd);
        for (name, fuse, label) in [
            ("connector1", "fuse1", "CAN_PWR1"),
            ("connector2", "fuse2", "CAN_PWR2"),
        ] {
            let connector = c.instantiate_part(Named(name, Rj45::new()));
            c.connect(connector.p1, high);
            c.connect(connector.p2, low);
            c.connect(connector.p3, bus_gnd);
            c.connect(connector.p7, bus_gnd);
            c.connect(connector.p5, connector.p4);
            c.no_connect(connector.p6);
            c.no_connect(connector.p8);
            between(c, fuse, Polyfuse::new(), connector.p4, bus_supply);
            c.label(connector.p4, NetLabel::local(label));
        }

        test_point(c, "tp_tx", signals.tx);
        test_point(c, "tp_rx", signals.rx);
        test_point(c, "tp_standby", signals.standby);
        for (node, name) in [(high, "CAN_H"), (low, "CAN_L"), (bus_gnd, "CAN_GND")] {
            c.label(node, NetLabel::local(name));
        }
    }
}
