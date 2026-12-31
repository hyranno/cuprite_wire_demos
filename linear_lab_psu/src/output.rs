//! The pass transistors, the shunt and what protects them.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{
    Bc547, Bd139, D1n4148, D1n5408, Electrolytic, FilmCapacitor, Offboard2n3055, Resistor,
    ShuntResistor, between, diode,
};

#[derive(Interface)]
pub struct OutputPorts<T = Node> {
    pub bus: T,
    pub negative: T,
    pub gnd: T,
    /// From the voltage loop.
    pub drive: T,
    pub out_pos: T,
    pub out_neg: T,
}

#[derive(Debug, Clone)]
pub struct Output;

impl SubcircuitGenerator for Output {
    type Options = ();
    type Interface = OutputPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: OutputPorts) {
        let OutputPorts {
            bus,
            negative,
            gnd,
            drive,
            out_pos,
            out_neg,
        } = ports;
        // A Darlington pair of two transistors.
        let driver = c.instantiate_part(Named("driver", Bd139::new()));
        let pass = c.instantiate_part(Named("pass", Offboard2n3055::new()));
        c.connect(driver.c, bus);
        c.connect(pass.c, bus);
        c.connect(driver.e, pass.b);
        c.connect(pass.e, out_pos);
        between(c, "r_drive", Resistor::new("1k"), driver.b, drive);
        between(c, "r_pass_off", Resistor::new("1k"), pass.b, out_pos);
        // Keeps the base from going far below the output.
        diode(c, "d_base", D1n4148::new(), out_pos, driver.b);

        // Holds the drive low while the negative supply is missing, as after switching off: the op-amps
        // cannot be trusted then.
        let shutdown = c.instantiate_part(Named("shutdown", Bc547::new()));
        c.connect(shutdown.c, drive);
        c.connect(shutdown.e, gnd);
        let r_shutdown_on = Resistor::new("10k");
        between(c, "r_shutdown_on", r_shutdown_on, bus, shutdown.b);
        let r_shutdown_off = Resistor::new("1.5k");
        between(c, "r_shutdown_off", r_shutdown_off, shutdown.b, negative);

        // The current of the load comes back through the shunt.
        between(c, "r_shunt", ShuntResistor::new("0.47"), gnd, out_neg);
        between(c, "c_bus", FilmCapacitor::new("220nF"), bus, out_neg);
        between(c, "c_out", Electrolytic::new(), out_pos, out_neg);
        // Against a load that drives the output below 0 V.
        diode(c, "d_reverse", D1n5408::new(), out_neg, out_pos);

        // The negative supply of the reference, which ERC does not see through the shunt.
        c.power_flag(out_neg);
    }
}
