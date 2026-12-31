//! `cargo run -p mppt_2420_hc -- <directory> [<skin>]` writes `board.net`, the KiCad netlist, and
//! `board.snapshot`, which gives the reference of each part by its name in the code. `schematic/` gets
//! a drawing of each block as JSON, for netlist2svg. With a skin made by `cargo cuprite skin`, the drawings have symbols
//! for the MOSFETs, and netlist2svg needs the same skin. Without one, the MOSFETs are boxes.

use std::{error::Error, fs, path::PathBuf};

use cuprite_wire::schematic::SchematicOptions;

/// The blocks, each with a drawing. `led2` is like `led1`.
const BLOCKS: [&str; 19] = [
    "terminals",
    "solar_input",
    "half_bridge",
    "inductor_current",
    "battery_filter",
    "v_solar",
    "v_battery",
    "load_current",
    "load_switch",
    "selector",
    "supply_3v3",
    "supply_12v",
    "charge_pump",
    "mcu",
    "flash",
    "temperature",
    "uext",
    "can",
    "led1",
];

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let directory: PathBuf = arguments
        .next()
        .ok_or("usage: mppt_2420_hc <directory> [<skin>]")?
        .into();
    let mut options = SchematicOptions::new();
    if let Some(skin) = arguments.next() {
        options = options.mosfet_symbols(&fs::read_to_string(skin)?)?;
    }
    let drawings = directory.join("schematic");
    fs::create_dir_all(&drawings)?;
    let netlist = mppt_2420_hc::board().to_netlist()?;
    fs::write(directory.join("board.net"), netlist.to_kicad()?.to_string())?;
    fs::write(
        directory.join("board.snapshot"),
        netlist.snapshot().to_string(),
    )?;
    for block in BLOCKS {
        let options = options.clone().subcircuit(format!("/{block}/"));
        let drawing = netlist.to_schematic_with(&options)?;
        fs::write(drawings.join(format!("{block}.json")), drawing.to_string())?;
    }
    Ok(())
}
