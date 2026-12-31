//! The connectors to the parts in the case: the transformer, the two knobs, the output and the panel meter.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{Header1x03, Terminal1x02, between};

/// A potentiometer of 10 kΩ on the front panel.
#[derive(Interface)]
pub struct Knob<T = Node> {
    pub top: T,
    pub wiper: T,
    pub bottom: T,
}

#[derive(Interface)]
pub struct ConnectorPorts<T = Node> {
    pub ac1: T,
    pub ac2: T,
    pub gnd: T,
    pub out_pos: T,
    pub out_neg: T,
    pub current: Knob<T>,
    pub voltage: Knob<T>,
}

#[derive(Debug, Clone)]
pub struct Connectors;

impl SubcircuitGenerator for Connectors {
    type Options = ();
    type Interface = ConnectorPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: ConnectorPorts) {
        let transformer = Terminal1x02::new("IN.TRANS");
        between(c, "transformer", transformer, ports.ac1, ports.ac2);
        let output = Terminal1x02::new("OUTPUT");
        between(c, "output", output, ports.out_pos, ports.out_neg);

        for (name, value, knob) in [
            ("current", "REG. I", ports.current),
            ("voltage", "REG. V", ports.voltage),
        ] {
            let header = c.instantiate_part(Named(name, Header1x03::new(value)));
            c.connect(header.p1, knob.top);
            c.connect(header.p2, knob.wiper);
            c.connect(header.p3, knob.bottom);
        }

        // 10 V for the panel meter, from a module outside of the board. The board only passes it on.
        let meter_supply = c.add_node();
        c.label(meter_supply, NetLabel::local("C_OUT+"));
        for name in ["meter_supply_in", "meter_supply_out"] {
            let terminal = Terminal1x02::new("Conn_01x02");
            between(c, name, terminal, meter_supply, ports.gnd);
        }
    }
}
