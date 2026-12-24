//! The on-board debugger: an nRF52833 between USB and the SWD and UART of the target (sheet `Debugger`,
//! without the USB connector, which is in [`crate::usb`]).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node, PartNodes},
    naming::NetLabel,
    parts::{Part, PartExt},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{
    Capacitor0402, Crystal32MHz, Nrf52833, Resistor0402, TagConnectSwd, Txb0106, lcsc, test_point,
};

/// Adds a capacitor from `rail` to `gnd`.
fn bypass(
    c: &mut CircuitBuilder,
    name: &str,
    capacitor: impl Part + 'static,
    rail: Node,
    gnd: Node,
) {
    let capacitor = c.instantiate_part(Named(name, capacitor));
    c.connect(capacitor["1"], rail);
    c.connect(capacitor["2"], gnd);
}

fn c_100n() -> impl Part + 'static {
    lcsc(Capacitor0402::new("100n"), "C307331")
}

fn c_1u() -> impl Part + 'static {
    lcsc(Capacitor0402::new("1u"), "C52923")
}

fn c_4u7() -> impl Part + 'static {
    lcsc(Capacitor0402::new("4.7u"), "C23733")
}

fn r_100k() -> impl Part + 'static {
    lcsc(Resistor0402::new("100k"), "C25741")
}

/// The SWD and UART of the target, at the voltage of the side they are on.
///
/// `uart_rx` and `uart_tx` are named as on the target: the debugger drives `uart_rx`.
#[derive(Interface)]
pub struct DebuggerPorts<T = Node> {
    /// USB supply of the debugger.
    pub vbus: T,
    pub gnd: T,
    pub usb_dp: T,
    pub usb_dm: T,
    /// Supply of the target, for its side of the level shifter.
    pub target_vdd: T,
    pub uart_rx: T,
    pub uart_tx: T,
    pub reset: T,
    pub swdio: T,
    pub swdclk: T,
}

#[derive(Debug, Clone)]
pub struct Debugger;

impl SubcircuitGenerator for Debugger {
    type Options = ();
    type Interface = DebuggerPorts;

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: DebuggerPorts) {
        let mcu = c.instantiate_part(Named("mcu", Nrf52833::new()));
        let gnd = ports.gnd;
        c.connect(mcu["usb_dp"], ports.usb_dp);
        c.connect(mcu["usb_dm"], ports.usb_dm);

        let vdd = self.supply(c, &mcu, &ports);
        self.crystal(c, &mcu, gnd);
        self.own_swd(c, &mcu, vdd, gnd);

        let shifter = c.instantiate_subcircuit(Named("shifter", LevelShifter));
        for (a, b) in [
            (shifter.gnd, gnd),
            (shifter.vcc_a, vdd),
            (shifter.vcc_b, ports.target_vdd),
            (shifter.uart_rx_a, mcu["p0_31"]),
            (shifter.uart_tx_a, mcu["p0_30"]),
            (shifter.reset_a, mcu["p0_29"]),
            (shifter.swdio_a, mcu["p0_28"]),
            (shifter.swdclk_a, mcu["p0_02"]),
            (shifter.uart_rx_b, ports.uart_rx),
            (shifter.uart_tx_b, ports.uart_tx),
            (shifter.reset_b, ports.reset),
            (shifter.swdio_b, ports.swdio),
            (shifter.swdclk_b, ports.swdclk),
        ] {
            c.connect(a, b);
        }
        let pull_up = c.instantiate_part(Named("r_reset", r_100k()));
        c.connect(pull_up["1"], vdd);
        c.connect(pull_up["2"], shifter.reset_a);

        for pin in [
            "p0_00", "p0_01", "p0_03", "p0_04", "p0_05", "p0_09", "p0_10", "p0_11", "p0_15",
            "p0_17", "p0_20", "p1_09", "dec5", "ant", "dcc",
        ] {
            c.no_connect(mcu[pin]);
        }
    }
}

impl Debugger {
    /// VBUS goes to VDDH, so the regulator in the nRF52833 makes the supply `nRF52_VDD`, returned here.
    fn supply(&self, c: &mut CircuitBuilder, mcu: &PartNodes, ports: &DebuggerPorts) -> Node {
        let gnd = ports.gnd;
        for pin in ["vss", "vss_pa", "vss_ep"] {
            c.connect(mcu[pin], gnd);
        }
        c.connect(mcu["vddh"], ports.vbus);
        c.connect(mcu["vbus"], ports.vbus);
        bypass(c, "c_vbus", c_4u7(), ports.vbus, gnd);

        let vdd = c.add_node();
        c.label(vdd, NetLabel::local("nRF52_VDD"));
        for pin in ["vdd1", "vdd2", "vdd3", "vdd4"] {
            c.connect(mcu[pin], vdd);
        }
        // The symbol of the nRF52833 does not tell that its VDD is an output here.
        c.power_flag(vdd);
        bypass(c, "c_vdd1", c_4u7(), vdd, gnd);
        bypass(c, "c_vdd2", c_1u(), vdd, gnd);
        bypass(c, "c_vdd3", c_100n(), vdd, gnd);
        bypass(c, "c_vdd4", c_100n(), vdd, gnd);
        test_point(c, "tp_vdd", vdd);
        let load = c.instantiate_part(Named("r_vdd", r_100k()));
        c.connect(load["1"], vdd);
        c.connect(load["2"], gnd);

        // The internal supplies need only their capacitors.
        c.connect(mcu["dec4"], mcu["dec6"]);
        bypass(c, "c_dec1", c_100n(), mcu["dec1"], gnd);
        bypass(
            c,
            "c_dec3",
            lcsc(Capacitor0402::new("100p"), "C1546"),
            mcu["dec3"],
            gnd,
        );
        bypass(c, "c_dec4", c_1u(), mcu["dec4"], gnd);
        bypass(c, "c_decusb", c_4u7(), mcu["decusb"], gnd);
        vdd
    }

    fn crystal(&self, c: &mut CircuitBuilder, mcu: &PartNodes, gnd: Node) {
        let crystal = c.instantiate_part(Named("crystal", Crystal32MHz::new()));
        c.connect(crystal["case1"], gnd);
        c.connect(crystal["case2"], gnd);
        for (end, pin, name) in [("x1", "xc1", "c_xc1"), ("x2", "xc2", "c_xc2")] {
            c.connect(crystal[end], mcu[pin]);
            let load = c.instantiate_part(Named(name, lcsc(Capacitor0402::new("12p"), "C1547")));
            c.connect(load["1"], gnd);
            c.connect(load["2"], mcu[pin]);
        }
    }

    /// The SWD of the nRF52833 itself, to program it.
    fn own_swd(&self, c: &mut CircuitBuilder, mcu: &PartNodes, vdd: Node, gnd: Node) {
        let header = TagConnectSwd::new().dnp().exclude_from_bom();
        let header = c.instantiate_part(Named("swd", header));
        c.connect(header["vcc"], vdd);
        c.connect(header["gnd"], gnd);
        c.no_connect(header["swo"]);
        for (signal, pin, name) in [
            ("reset", "p0_18_reset", "tp_reset"),
            ("swclk", "swdclk", "tp_swclk"),
            ("swdio", "swdio", "tp_swdio"),
        ] {
            c.connect(header[signal], mcu[pin]);
            test_point(c, name, mcu[pin]);
        }
    }
}

/// Side A is the debugger, side B the target.
#[derive(Interface)]
pub struct LevelShifterPorts<T = Node> {
    pub gnd: T,
    pub vcc_a: T,
    pub vcc_b: T,
    pub uart_rx_a: T,
    pub uart_rx_b: T,
    pub uart_tx_a: T,
    pub uart_tx_b: T,
    pub reset_a: T,
    pub reset_b: T,
    pub swdio_a: T,
    pub swdio_b: T,
    pub swdclk_a: T,
    pub swdclk_b: T,
}

/// Lets the debugger and the target run at different voltages. Always enabled.
#[derive(Debug, Clone)]
pub struct LevelShifter;

impl SubcircuitGenerator for LevelShifter {
    type Options = ();
    type Interface = LevelShifterPorts;

    fn construct_subcircuit(
        &self,
        _options: &(),
        c: &mut CircuitBuilder,
        ports: LevelShifterPorts,
    ) {
        let shifter = c.instantiate_part(Named("shifter", Txb0106::new()));
        for (pin, port) in [
            ("vcca", ports.vcc_a),
            ("oe", ports.vcc_a),
            ("vccb", ports.vcc_b),
            ("gnd", ports.gnd),
            ("ep", ports.gnd),
            // Channel 1 is not used.
            ("a1", ports.gnd),
            ("b1", ports.gnd),
            ("a2", ports.uart_rx_a),
            ("b2", ports.uart_rx_b),
            ("a3", ports.uart_tx_a),
            ("b3", ports.uart_tx_b),
            ("a4", ports.reset_a),
            ("b4", ports.reset_b),
            ("a5", ports.swdio_a),
            ("b5", ports.swdio_b),
            ("a6", ports.swdclk_a),
            ("b6", ports.swdclk_b),
        ] {
            c.connect(shifter[pin], port);
        }
        bypass(c, "c_a", c_100n(), ports.vcc_a, ports.gnd);
        bypass(c, "c_b", c_100n(), ports.vcc_b, ports.gnd);
    }
}
