//! The digital inputs and outputs, and the switch for the mode. They go to the RP2040, and have nothing to do with the FPGA.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{DipSwitch, Header2x08, between, esd_protection, resistor};

#[derive(Interface)]
pub struct DigitalPorts<T = Node> {
    pub gnd: T,
    /// At the header.
    pub outside: [T; 8],
    /// At the RP2040.
    pub inside: [T; 8],
}

/// Connects the header: the signals have the odd pins, and each has a ground beside it.
fn header(c: &mut CircuitBuilder, value: &str, signals: &[Node; 8], gnd: Node) {
    let header = c.instantiate_part(Named("header", Header2x08::new(value)));
    for (i, signal) in signals.iter().enumerate() {
        c.connect(header[(2 * i + 1).to_string().as_str()], *signal);
        c.connect(header[(2 * i + 2).to_string().as_str()], gnd);
    }
}

#[derive(Debug, Clone)]
pub struct DigitalInputs;

impl SubcircuitGenerator for DigitalInputs {
    type Options = ();
    type Interface = DigitalPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: DigitalPorts) {
        let DigitalPorts {
            gnd,
            outside,
            inside,
        } = ports;
        header(c, "DIN 8ch (PIO in)", &outside, gnd);
        for (i, (outside, inside)) in outside.into_iter().zip(inside).enumerate() {
            esd_protection(c, &format!("d_esd{i}"), outside, gnd);
            between(c, &format!("r{i}"), resistor("100"), outside, inside);
        }
    }
}

#[derive(Debug, Clone)]
pub struct DigitalOutputs;

impl SubcircuitGenerator for DigitalOutputs {
    type Options = ();
    type Interface = DigitalPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: DigitalPorts) {
        let DigitalPorts {
            gnd,
            outside,
            inside,
        } = ports;
        header(c, "DOUT 8ch (PIO out)", &outside, gnd);
        for (i, (outside, inside)) in outside.into_iter().zip(inside).enumerate() {
            between(c, &format!("r{i}"), resistor("33"), inside, outside);
        }
    }
}

#[derive(Interface)]
pub struct ModePorts<T = Node> {
    pub v3: T,
    pub gnd: T,
    /// Low when the switch is on.
    pub modes: [T; 2],
}

#[derive(Debug, Clone)]
pub struct ModeSwitch;

impl SubcircuitGenerator for ModeSwitch {
    type Options = ();
    type Interface = ModePorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: ModePorts) {
        let ModePorts { v3, gnd, modes } = ports;
        let [mode0, mode1] = modes;
        let pins = [("1", mode0), ("4", gnd), ("2", mode1), ("3", gnd)];
        c.instantiate_connected(Named("switch", DipSwitch::new()), pins);
        between(c, "r_mode0", resistor("10k"), v3, mode0);
        between(c, "r_mode1", resistor("10k"), v3, mode1);
    }
}
