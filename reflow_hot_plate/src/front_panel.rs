//! The front panel: the display, four buttons and two LEDs. A flat cable connects it to the control board.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    subcircuit::SubcircuitGenerator,
};

use crate::parts::{
    Fiducial, Hole5mm, Led3mm, MountingHole, OledModule, PanelConnector, PushButton, Resistor0603,
    ordered,
};

/// Its interface is the contacts of the cable, from contact 1.
#[derive(Debug, Clone)]
pub struct FrontPanel;

impl SubcircuitGenerator for FrontPanel {
    type Options = ();
    type Interface = [Node; 10];
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, contacts: [Node; 10]) {
        let [
            supply,
            down,
            up,
            right,
            left,
            status,
            scl,
            gnd,
            sda,
            second_gnd,
        ] = contacts;
        c.connect(second_gnd, gnd);
        let cable =
            c.instantiate_part(Named("cable", ordered(PanelConnector::new(), "52808-1070")));
        for (index, contact) in contacts.into_iter().enumerate() {
            c.connect(cable[(index + 1).to_string().as_str()], contact);
        }

        let display = c.instantiate_part(Named("display", OledModule::new()));
        c.connect(display.gnd, gnd);
        c.connect(display.vcc, supply);
        c.connect(display.scl, scl);
        c.connect(display.sda, sda);

        // The microcontroller has the pull-ups.
        for (name, value, signal) in [
            ("up", "Up", up),
            ("down", "Down", down),
            ("left", "Left", left),
            ("right", "Right", right),
        ] {
            let button = ordered(PushButton::new(value), "PTS645SM702LFS");
            let button = c.instantiate_part(Named(name, button));
            c.connect(button.p1, gnd);
            c.connect(button.p2, signal);
        }

        let power_led = ordered(Led3mm::new("Green"), "WP424GDT");
        let power_led = c.instantiate_part(Named("power_led", power_led));
        let r_power_led = c.instantiate_part(Named("r_power_led", Resistor0603::new("270R")));
        c.connect(r_power_led.p1, supply);
        c.connect(r_power_led.p2, power_led.a);
        c.connect(power_led.k, gnd);

        // Its resistor is on the control board.
        let status_led = ordered(Led3mm::new("Orange"), "WP424EDT");
        let status_led = c.instantiate_part(Named("status_led", status_led));
        c.connect(status_led.a, status);
        c.connect(status_led.k, gnd);

        for name in ["hole1", "hole2", "hole3", "hole4"] {
            c.instantiate_part(Named(name, MountingHole::new()));
        }
        // The power switch goes through it. Its wires go to the control board.
        c.instantiate_part(Named("power_switch_hole", Hole5mm::new()));
        for name in ["fiducial1", "fiducial2", "fiducial3"] {
            c.instantiate_part(Named(name, Fiducial::new()));
        }

        c.label(supply, NetLabel::global("+3.3V"));
        c.label(gnd, NetLabel::global("GND"));
        for (node, name) in [
            (up, "UP"),
            (down, "DOWN"),
            (left, "LEFT"),
            (right, "RIGHT"),
            (status, "STATUS"),
            (scl, "SCL"),
            (sda, "SDA"),
        ] {
            c.label(node, NetLabel::local(name));
        }
    }
}
