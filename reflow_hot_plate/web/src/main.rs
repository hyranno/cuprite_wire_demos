//! The closed loop of the hot plate for a page in a browser, which sets the controls of the panel. The page is in `www/`,
//! and `tools/build_web.py` builds it. It prints each run of the control loop as a line:
//!
//! `step <time> <PT100> <thermocouple> <shown> <target> <duty> <state>`

use cuprite_wire_web::WebPanel;
use reflow_hot_plate_bench::{BENCH, PANEL, Step, with_firmware};

/// Between two readings of the page, in seconds: as often as the control loop runs.
const INTERVAL: f64 = 0.1;

/// The page may stay open for this long, in seconds of the simulation.
const END: f64 = 3600.0;

fn main() {
    // The page takes the values while it runs, so ngspice need not keep them.
    let deck = BENCH
        .netlist()
        .deck()
        .directive(".save none")
        .control([format!("tran 10m {END}")]);
    if cfg!(not(target_os = "emscripten")) {
        print!("{deck}");
        return;
    }

    let mut panel = WebPanel::new(&BENCH.panel(), INTERVAL);
    let run = with_firmware(print_step, |models| {
        deck.run_with(models.with(PANEL, &mut panel))
    });
    if let Err(error) = run {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn print_step(step: Step) {
    let Step {
        time,
        rtd,
        thermocouple,
        shown,
        target,
        duty,
        state,
    } = step;
    println!("step {time:.3} {rtd} {thermocouple} {shown} {target} {duty} {state:?}");
}
