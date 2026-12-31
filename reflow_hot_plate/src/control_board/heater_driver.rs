//! The switch of the heater (the sheet `Heatbed Driver`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    parts::PartExt,
    subcircuit::{Interface, SubcircuitGenerator},
};

use super::H_PWR;
use crate::parts::{
    Bzt52hC15, Irf1018e, NetTie, Resistor0603, ScrewPadVia, Skl310, Tlp183, between, diode,
    test_point,
};

#[derive(Interface)]
pub struct HeaterDriverPorts<T = Node> {
    pub v24: T,
    pub gnd: T,
    /// High: on.
    pub control: T,
    /// The wires to the heatbed: 24 V, and the switched one.
    pub heater: [T; 2],
}

/// An optocoupler brings the 3.3 V of the microcontroller to about 12 V at the gate.
#[derive(Debug, Clone)]
pub struct HeaterDriver;

impl SubcircuitGenerator for HeaterDriver {
    type Options = ();
    type Interface = HeaterDriverPorts;
    type ProbePoints = ();

    fn construct_subcircuit(
        &self,
        _options: &(),
        c: &mut CircuitBuilder,
        ports: HeaterDriverPorts,
    ) {
        let HeaterDriverPorts {
            v24,
            gnd,
            control,
            heater,
        } = ports;
        for (name, wire) in ["terminal_24v", "terminal_switched"]
            .into_iter()
            .zip(heater)
        {
            let terminal = ScrewPadVia::new().exclude_from_bom();
            let terminal = c.instantiate_part(Named(name, terminal));
            c.connect(terminal.p1, wire);
        }
        let [supply, switched] = heater;
        c.connect(supply, v24);

        let opto = c.instantiate_part(Named("opto", Tlp183::new()));
        between(c, "r_opto", Resistor0603::new("100R"), control, opto.a);
        c.connect(opto.k, gnd);

        // The 24 V through a narrow trace, and half of them at the gate.
        let v24_gate = c.add_node();
        between(c, "tie_24v", NetTie::new(), v24_gate, v24);
        let q = c.instantiate_part(Named("q_heater", Irf1018e::new()));
        c.connect(opto.e, q.g);
        between(c, "r_gate_on", Resistor0603::new("1k"), v24_gate, opto.c);
        between(c, "r_gate_off", Resistor0603::new("1k"), q.g, gnd);
        diode(c, "d_gate", Bzt52hC15::new(), gnd, q.g);

        c.connect(q.s, gnd);
        c.connect(q.d, switched);
        c.net_class(switched, H_PWR);
        diode(c, "d_freewheel", Skl310::new(), switched, v24);

        test_point(c, "tp_opto", opto.a);
        test_point(c, "tp_gate", q.g);
        // For the simulations: the net has no name in the original.
        c.sim_alias(q.g, "GATE");
    }
}
