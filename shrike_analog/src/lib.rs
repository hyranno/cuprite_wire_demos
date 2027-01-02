//! The analog carrier board of the Shrike Analyzer by gear, for the Shrike Lite: two ADCs and two DACs whose digital half is in an
//! FPGA, and digital inputs and outputs, rewritten with cuprite_wire. An unofficial rewrite: see `NOTICE`.

pub mod adc;
pub mod dac;
pub mod digital;
pub mod module;
pub mod parts;
pub mod signals;
pub mod supply;

use cuprite_wire::{
    circuit::{BuiltCircuit, CircuitBuilder, Named, Node, References},
    naming::NetLabel,
    parts::PartExt,
};

use adc::{AdcChannel, AdcPorts};
use dac::{DacChannel, DacPorts};
use digital::{DigitalInputs, DigitalOutputs, DigitalPorts, ModeSwitch};
use module::{Module, ModulePorts};
use parts::{Header1x08, Mcp6004, SolderJumper, TestHole, Tlv3202, between, test_point};
use supply::{AnalogSupply, SupplyPorts};

/// The nets that the simulations need: what is outside of the board, and the signals.
pub struct BoardPorts {
    pub module: ModulePorts,
    pub supply: SupplyPorts,
    pub adcs: [AdcPorts; 2],
    pub dacs: [DacPorts; 2],
    pub inputs: DigitalPorts,
    pub outputs: DigitalPorts,
}

/// The whole board, with the references of the original.
pub fn board() -> BuiltCircuit {
    let (circuit, _) = circuit();
    circuit.build(&()).with_references(references())
}

/// The table `[refs]` of `refs.toml`, which the comparison with the original reads too.
fn references() -> References {
    let config: toml::Table = include_str!("../refs.toml").parse().expect("valid TOML");
    let refs = config["refs"].as_table().expect("[refs] is a table");
    refs.iter()
        .map(|(path, reference)| (path, reference.as_str().expect("a reference is a string")))
        .collect()
}

/// The board without references, and its nets.
pub fn circuit() -> (CircuitBuilder, BoardPorts) {
    let mut c = CircuitBuilder::new();
    let module = c.instantiate_subcircuit(Named("module", Module));
    let (v3, gnd) = (module.v3, module.gnd);

    // Both channels share the two chips: each block places the units that it uses.
    let amplifiers = c.shared_part(Named("amplifiers", Mcp6004::new()));
    let comparators = c.shared_part(Named("comparators", Tlv3202::new()));
    let supply = AnalogSupply {
        amplifiers: amplifiers.clone(),
        comparators: comparators.clone(),
    };
    let supply = c.instantiate_subcircuit(Named("supply", supply));
    c.connect(supply.v3, v3);
    c.connect(supply.gnd, gnd);

    // The units are those of the original.
    let adcs = [(0, 2, 1), (1, 3, 2)].map(|(channel, buffer_unit, comparator_unit)| {
        let block = AdcChannel {
            channel,
            amplifiers: amplifiers.clone(),
            buffer_unit,
            comparators: comparators.clone(),
            comparator_unit,
        };
        let adc = c.instantiate_subcircuit(Named(&format!("adc{channel}"), block));
        c.connect(adc.v3, v3);
        c.connect(adc.gnd, gnd);
        c.connect(adc.vref, supply.vref);
        c.connect_interface(&adc.signals, &module.adc_loops[channel]);
        adc
    });
    let dacs = [(0, 1), (1, 4)].map(|(channel, buffer_unit)| {
        let block = DacChannel {
            channel,
            amplifiers: amplifiers.clone(),
            buffer_unit,
        };
        let dac = c.instantiate_subcircuit(Named(&format!("dac{channel}"), block));
        c.connect(dac.gnd, gnd);
        c.connect(dac.pulses, module.dac_pulses[channel]);
        dac
    });
    analog_connector(&mut c, &adcs, &dacs, gnd);

    let inputs = c.instantiate_subcircuit(Named("inputs", DigitalInputs));
    c.connect(inputs.gnd, gnd);
    c.connect_pins(inputs.inside, module.inputs);
    let outputs = c.instantiate_subcircuit(Named("outputs", DigitalOutputs));
    c.connect(outputs.gnd, gnd);
    c.connect_pins(outputs.inside, module.outputs);
    let mode = c.instantiate_subcircuit(Named("mode", ModeSwitch));
    c.connect(mode.v3, v3);
    c.connect(mode.gnd, gnd);
    c.connect_pins(mode.modes, module.modes);

    for i in 1..=3 {
        test_point(&mut c, &format!("tp_gnd{i}"), TestHole::new("GND"), gnd);
    }

    // The wider tracks of the original.
    c.net_class(v3, "Power");
    c.net_class(gnd, "Power");
    let ports = BoardPorts {
        module,
        supply,
        adcs,
        dacs,
        inputs,
        outputs,
    };
    label(&mut c, &ports);
    (c, ports)
}

/// The header for the analog signals, each with a ground beside it, and a jumper from each output to the input with the same number,
/// for the calibration.
fn analog_connector(c: &mut CircuitBuilder, adcs: &[AdcPorts; 2], dacs: &[DacPorts; 2], gnd: Node) {
    let [dac0, dac1] = dacs;
    let [adc0, adc1] = adcs;
    let pins = [
        ("1", dac0.output),
        ("3", dac1.output),
        ("5", adc0.input),
        ("7", adc1.input),
        ("2", gnd),
        ("4", gnd),
        ("6", gnd),
        ("8", gnd),
    ];
    c.instantiate_connected(Named("analog", Header1x08::new("Analog_IO")), pins);
    for (i, (dac, adc)) in dacs.iter().zip(adcs).enumerate() {
        let jumper = SolderJumper::new(format!("DAC{i}->ADC{i}")).exclude_from_bom();
        between(c, &format!("loopback{i}"), jumper, dac.output, adc.input);
    }
}

/// The names of the nets in the original, but for those inside a block.
fn label(c: &mut CircuitBuilder, ports: &BoardPorts) {
    c.label(ports.module.gnd, NetLabel::global("GND"));
    c.label(ports.module.v3, NetLabel::global("+3V3"));
    c.label(ports.supply.v3_analog, NetLabel::local("3V3_A"));
    c.label(ports.supply.vref, NetLabel::local("VREF_1V65"));
    for (i, (adc, dac)) in ports.adcs.iter().zip(&ports.dacs).enumerate() {
        c.label(adc.input, NetLabel::local(format!("ADC{i}_IN")));
        c.label(
            adc.signals.comparator,
            NetLabel::local(format!("ADC{i}_CMP")),
        );
        c.label(adc.signals.feedback, NetLabel::local(format!("ADC{i}_FB")));
        c.label(dac.pulses, NetLabel::local(format!("DAC{i}_PDM")));
        c.label(dac.output, NetLabel::local(format!("DAC{i}_OUT")));
    }
    for i in 0..8 {
        let (input, output) = (&ports.inputs, &ports.outputs);
        c.label(input.outside[i], NetLabel::local(format!("DIN{i}")));
        c.label(input.inside[i], NetLabel::local(format!("GPIO{}", 22 + i)));
        c.label(output.outside[i], NetLabel::local(format!("DOUT{i}")));
        c.label(output.inside[i], NetLabel::local(format!("GPIO{}", 14 + i)));
    }
    for (i, mode) in ports.module.modes.iter().enumerate() {
        c.label(*mode, NetLabel::local(format!("GPIO{}", 5 + i)));
    }
}
