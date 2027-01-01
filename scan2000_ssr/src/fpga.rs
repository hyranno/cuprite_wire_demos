//! The FPGA with what belongs to it, and the memory that it loads its configuration from (the sheet `fpga`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    parts::PartExt,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{
        Capacitor10u, Capacitor100n, D1n4448, Ice40hx1k, Oscillator16MHz, ProgrammingHeader,
        Resistor10k, Resistor33k, Resistor100, SolderJumper2, W25q16, between,
    },
    signals::{Commands, Configuration, Controls},
};

/// The pins for the channels 1 to 20.
const CHANNEL_PINS: [&str; 20] = [
    "94", "95", "96", "97", "101", "102", "104", "105", "106", "107", //
    "90", "87", "81", "80", "79", "78", "76", "75", "74", "73",
];
/// The supply of the banks of pins. Each has a capacitor.
const IO_SUPPLY_PINS: [&str; 8] = ["123", "133", "89", "100", "46", "57", "6", "30"];
const CORE_SUPPLY_PINS: [&str; 4] = ["27", "51", "92", "111"];
const GND_PINS: [&str; 9] = ["5", "13", "14", "59", "69", "86", "103", "132", "140"];
/// Pins for signals that nothing is connected to, and pins without a function.
const UNUSED_PINS: [&str; 86] = [
    // Bank 0
    "112", "113", "114", "115", "116", "117", "118", "119", "120", "121", "122", "129", "134",
    "135", "136", "137", "138", "139", "141", "142", "143", "144", //
    // Bank 1
    "88", "98", "99", //
    // Bank 2
    "37", "38", "39", "41", "42", "43", "44", "45", "47", "48", "49", "50", "52", "56", "58", "60",
    "61", "62", "63", "64", //
    // Bank 3
    "4", "7", "8", "9", "10", "11", "12", "19", "21", "22", "23", "24", "25", "26", "28", "29",
    "31", "32", "33", "34", //
    // A supply to program the memory inside, which is not used
    "109", //
    // Without a function
    "15", "16", "17", "18", "40", "53", "54", "55", "77", "82", "83", "84", "85", "110", "124",
    "125", "126", "127", "130", "131",
];

#[derive(Interface)]
pub struct FpgaPorts<T = Node> {
    pub v3v3: T,
    pub v1v2: T,
    pub gnd: T,
    pub commands: Commands<T>,
    pub controls: Controls<T>,
    pub configuration: Configuration<T>,
}

#[derive(Debug, Clone)]
pub struct Fpga;

impl SubcircuitGenerator for Fpga {
    type Options = ();
    type Interface = FpgaPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: FpgaPorts) {
        let FpgaPorts {
            v3v3, v1v2, gnd, ..
        } = ports;
        let fpga = c.instantiate_part(Named("fpga", Ice40hx1k::new()));
        let c_100n = Capacitor100n::new;
        for pin in IO_SUPPLY_PINS {
            c.connect(fpga[pin], v3v3);
            between(c, &format!("c_io_{pin}"), c_100n(), fpga[pin], gnd);
        }
        c.connect(fpga["72"], v3v3);
        between(c, "c_spi", c_100n(), fpga["72"], gnd);
        for pin in CORE_SUPPLY_PINS {
            c.connect(fpga[pin], v1v2);
            between(c, &format!("c_core_{pin}"), c_100n(), fpga[pin], gnd);
        }
        for pin in GND_PINS {
            c.connect(fpga[pin], gnd);
        }
        for pin in UNUSED_PINS {
            c.no_connect(fpga[pin]);
        }

        let Commands { clk, data, strobe } = ports.commands;
        c.connect(fpga["1"], data);
        c.connect(fpga["2"], clk);
        c.connect(fpga["3"], strobe);
        for (pin, control) in CHANNEL_PINS.into_iter().zip(ports.controls.channels) {
            c.connect(fpga[pin], control);
        }
        c.connect(fpga["93"], ports.controls.bus2_input);
        c.connect(fpga["91"], ports.controls.bus2_sense);

        let configuration = ports.configuration;
        c.connect(fpga["65"], configuration.cdone);
        c.connect(fpga["66"], configuration.creset_n);
        c.connect(fpga["67"], configuration.sdo);
        c.connect(fpga["68"], configuration.sdi);
        c.connect(fpga["70"], configuration.sck);
        c.connect(fpga["71"], configuration.cs_n);

        // Closed for 10 channels. Open for 20: then the pull-up in the FPGA makes it high.
        let mode = SolderJumper2::new().exclude_from_bom();
        between(c, "mode_jumper", mode, gnd, fpga["20"]);

        self.clock(c, fpga["128"], v3v3, gnd);
        self.pll_supply(c, fpga["36"], fpga["35"], v1v2);
        self.programming_supply(c, fpga["108"], v3v3, gnd);
    }
}

impl Fpga {
    fn clock(&self, c: &mut CircuitBuilder, out: Node, v3v3: Node, gnd: Node) {
        let oscillator = c.instantiate_part(Named("oscillator", Oscillator16MHz::new()));
        c.connect(oscillator.vdd, v3v3);
        c.connect(oscillator.standby_n, v3v3);
        c.connect(oscillator.gnd, gnd);
        c.connect(oscillator.out, out);
        between(c, "c_oscillator", Capacitor100n::new(), v3v3, gnd);
    }

    /// A filter for the PLL. The FPGA connects `ground` to GND inside, and the original does not do it on the board.
    fn pll_supply(&self, c: &mut CircuitBuilder, supply: Node, ground: Node, v1v2: Node) {
        between(c, "r_pll", Resistor100::new(), v1v2, supply);
        between(c, "c_pll1", Capacitor10u::new(), supply, ground);
        between(c, "c_pll2", Capacitor100n::new(), supply, ground);
        // ERC sees neither the supply through the resistor nor the connection inside.
        c.power_flag(supply);
        c.power_flag(ground);
    }

    /// 2.5 V or so, from 3.3 V by the voltage of a diode. The resistor gives the diode some current.
    fn programming_supply(&self, c: &mut CircuitBuilder, supply: Node, v3v3: Node, gnd: Node) {
        let diode = c.instantiate_part(Named("d_vpp", D1n4448::new()));
        c.connect(diode.a, v3v3);
        c.connect(diode.k, supply);
        between(c, "r_vpp", Resistor33k::new(), supply, gnd);
        between(c, "c_vpp", Capacitor100n::new(), supply, gnd);
        // ERC does not see that it comes through the diode.
        c.power_flag(supply);
    }
}

#[derive(Interface)]
pub struct MemoryPorts<T = Node> {
    pub v3v3: T,
    pub gnd: T,
    pub configuration: Configuration<T>,
}

/// The flash memory with the configuration, and the header to write it.
#[derive(Debug, Clone)]
pub struct Memory;

impl SubcircuitGenerator for Memory {
    type Options = ();
    type Interface = MemoryPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: MemoryPorts) {
        let MemoryPorts {
            v3v3,
            gnd,
            configuration,
        } = ports;
        let flash = c.instantiate_part(Named("flash", W25q16::new()));
        c.connect(flash.vcc, v3v3);
        c.connect(flash.gnd, gnd);
        c.connect(flash.clk, configuration.sck);
        c.connect(flash.cs_n, configuration.cs_n);
        c.connect(flash.data_out, configuration.sdi);
        c.connect(flash.data_in, configuration.sdo);
        between(c, "c_flash", Capacitor100n::new(), v3v3, gnd);
        // `io2` and `io3` are write protect and hold, as long as only one data line is used.
        for (name, node) in [
            ("r_io2", flash.io2),
            ("r_io3", flash.io3),
            ("r_cs", configuration.cs_n),
            ("r_cdone", configuration.cdone),
        ] {
            between(c, name, Resistor10k::new(), v3v3, node);
        }

        let header = c.instantiate_part(Named("header", ProgrammingHeader::new()));
        for (contact, node) in [
            (header.v3v3, v3v3),
            (header.gnd, gnd),
            (header.cdone, configuration.cdone),
            (header.creset_n, configuration.creset_n),
            (header.sdi, configuration.sdi),
            (header.sdo, configuration.sdo),
            (header.sck, configuration.sck),
            (header.cs_n, configuration.cs_n),
        ] {
            c.connect(contact, node);
        }
        c.no_connect(header.nc3);
        c.no_connect(header.nc4);
    }
}
