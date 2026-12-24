//! The USB-C connector with its ESD protection (in the sheet `Debugger` of the original).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{Tpd3e001, UsbC, test_point};

#[derive(Interface)]
pub struct UsbPorts<T = Node> {
    /// 5 V from the host.
    pub vbus: T,
    pub gnd: T,
    pub cc1: T,
    pub cc2: T,
    /// D+
    pub dp: T,
    /// D-
    pub dm: T,
}

#[derive(Debug, Clone)]
pub struct Usb;

impl SubcircuitGenerator for Usb {
    type Options = ();
    type Interface = UsbPorts;

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: UsbPorts) {
        let connector = c.instantiate_part(Named("connector", UsbC::new()));
        for (contacts, port) in [
            (&["A4", "A9", "B4", "B9"][..], ports.vbus),
            (&["A1", "A12", "B1", "B12", "shield"], ports.gnd),
            (&["A5"], ports.cc1),
            (&["B5"], ports.cc2),
            (&["A6", "B6"], ports.dp),
            (&["A7", "B7"], ports.dm),
        ] {
            for &contact in contacts {
                c.connect(connector[contact], port);
            }
        }
        // The cable brings the supply, which ERC cannot see through the passive contacts.
        c.power_flag(ports.vbus);
        for sideband in ["A8", "B8"] {
            c.no_connect(connector[sideband]);
        }

        let esd = c.instantiate_part(Named("esd", Tpd3e001::new()));
        c.connect(esd["vcc"], ports.vbus);
        c.connect(esd["gnd"], ports.gnd);
        c.connect(esd["io2"], ports.dm);
        c.connect(esd["io3"], ports.dp);
        c.no_connect(esd["io1"]);

        test_point(c, "tp_vbus", ports.vbus);
        test_point(c, "tp_cc2", ports.cc2);
        test_point(c, "tp_dp", ports.dp);
        test_point(c, "tp_dm", ports.dm);
    }
}
