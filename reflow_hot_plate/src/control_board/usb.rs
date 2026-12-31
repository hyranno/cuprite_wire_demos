//! The USB-C connector with its ESD protection (the sheet `USB Connector`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    control_board::USB_D,
    parts::{Capacitor0603, FerriteBead0603, Resistor0603, UsbC, Usblc6, between},
    signals::UsbData,
};

#[derive(Interface)]
pub struct UsbPorts<T = Node> {
    /// Supplies the board without the 24 V.
    pub v5: T,
    pub gnd: T,
    /// For the pull-up that shows the host a device of full speed.
    pub vdd: T,
    pub data: UsbData<T>,
}

#[derive(Debug, Clone)]
pub struct Usb;

impl SubcircuitGenerator for Usb {
    type Options = ();
    type Interface = UsbPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: UsbPorts) {
        let UsbPorts { v5, gnd, vdd, data } = ports;
        let usb = c.instantiate_part(Named("connector", UsbC::new()));
        let [vbus, dp, dm] = std::array::from_fn(|_| c.add_node());
        for (contacts, node) in [
            (&[usb.A4, usb.A9, usb.B4, usb.B9][..], vbus),
            (&[usb.A1, usb.A12, usb.B1, usb.B12, usb.shield], gnd),
            (&[usb.A6, usb.B6], dp),
            (&[usb.A7, usb.B7], dm),
        ] {
            for &contact in contacts {
                c.connect(contact, node);
            }
        }
        for sideband in [usb.A8, usb.B8] {
            c.no_connect(sideband);
        }
        // They ask the host for 5 V.
        between(c, "r_cc1", Resistor0603::new("5k1"), gnd, usb.A5);
        between(c, "r_cc2", Resistor0603::new("5k1"), gnd, usb.B5);

        let esd = c.instantiate_part(Named("esd", Usblc6::new()));
        c.connect(esd.vbus, vbus);
        c.connect(esd.gnd, gnd);
        c.connect(esd.io1_in, dm);
        c.connect(esd.io1_out, data.dm);
        c.connect(esd.io2_in, dp);
        c.connect(esd.io2_out, data.dp);
        between(c, "r_pull_up", Resistor0603::new("1k47"), vdd, data.dp);

        between(c, "c_vbus", Capacitor0603::new("100n"), vbus, gnd);
        between(c, "fb_vbus", FerriteBead0603::new("470R"), v5, vbus);

        for (node, name) in [(vbus, "VBUS"), (dp, "DATA+"), (dm, "DATA-")] {
            c.label(node, NetLabel::local(name));
        }
        c.net_class(dp, USB_D);
        c.net_class(dm, USB_D);
    }
}
