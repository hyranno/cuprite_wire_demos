//! The LEDs on the board and the buzzer (the sheet `LEDs & Buzzer`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{Buzzer, Led0603, Mosfet2n7002, NetTie, Resistor0603, Schottky, between, diode},
    signals::StageLeds,
};

#[derive(Interface)]
pub struct IndicatorPorts<T = Node> {
    pub v24: T,
    pub v3v3: T,
    pub gnd: T,
    pub stages: StageLeds<T>,
    /// High: on.
    pub buzzer: T,
}

#[derive(Debug, Clone)]
pub struct Indicators;

impl SubcircuitGenerator for Indicators {
    type Options = ();
    type Interface = IndicatorPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: IndicatorPorts) {
        let IndicatorPorts {
            v24,
            v3v3,
            gnd,
            stages,
            buzzer,
        } = ports;
        // A narrow trace from the wide ones of the heater.
        let v24_led = c.add_node();
        between(c, "tie_24v", NetTie::new(), v24_led, v24);
        for (name, color, resistance, supply) in [
            ("24v", "Green", "2k2", v24_led),
            ("3v3", "Green", "120R", v3v3),
            ("preheat", "Yellow", "120R", stages.preheat),
            ("soak", "Yellow", "120R", stages.soak),
            ("reflow", "Yellow", "120R", stages.reflow),
            ("cooling", "Yellow", "120R", stages.cooling),
        ] {
            let anode = c.add_node();
            let resistor = Resistor0603::new(resistance);
            between(c, &format!("r_{name}"), resistor, supply, anode);
            diode(c, &format!("led_{name}"), Led0603::new(color), anode, gnd);
        }

        let sounder = c.instantiate_part(Named("buzzer", Buzzer::new()));
        let q = c.instantiate_part(Named("q_buzzer", Mosfet2n7002::new()));
        c.connect(sounder.pos, v3v3);
        c.connect(sounder.neg, q.d);
        c.connect(q.s, gnd);
        let freewheel = Schottky::new("MBR1020VL");
        diode(c, "d_buzzer", freewheel, sounder.neg, v3v3);
        between(c, "r_gate", Resistor0603::new("100R"), q.g, buzzer);
        between(c, "r_gate_off", Resistor0603::new("10k"), gnd, q.g);
    }
}
