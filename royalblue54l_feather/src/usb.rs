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
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: UsbPorts) {
        let connector = c.instantiate_part(Named("connector", UsbC::new()));
        for (contacts, port) in [
            (
                &[connector.A4, connector.A9, connector.B4, connector.B9][..],
                ports.vbus,
            ),
            (
                &[
                    connector.A1,
                    connector.A12,
                    connector.B1,
                    connector.B12,
                    connector.shield,
                ],
                ports.gnd,
            ),
            (&[connector.A5], ports.cc1),
            (&[connector.B5], ports.cc2),
            (&[connector.A6, connector.B6], ports.dp),
            (&[connector.A7, connector.B7], ports.dm),
        ] {
            for &contact in contacts {
                c.connect(contact, port);
            }
        }
        // The cable brings the supply, which ERC cannot see through the passive contacts.
        c.power_flag(ports.vbus);
        for sideband in [connector.A8, connector.B8] {
            c.no_connect(sideband);
        }

        let esd = c.instantiate_part(Named("esd", Tpd3e001::new()));
        c.connect(esd.vcc, ports.vbus);
        c.connect(esd.gnd, ports.gnd);
        c.connect(esd.io2, ports.dm);
        c.connect(esd.io3, ports.dp);
        c.no_connect(esd.io1);

        test_point(c, "tp_vbus", ports.vbus);
        test_point(c, "tp_cc2", ports.cc2);
        test_point(c, "tp_dp", ports.dp);
        test_point(c, "tp_dm", ports.dm);
    }
}
