//! `cargo run -p reflow_hot_plate -- <directory> [<skin>]` writes a directory for each board: `board.net`, the KiCad
//! netlist, `board.snapshot`, which gives the reference of each part by its name in the code, and in
//! `schematic/` drawings as JSON, for netlist2svg: one of the board, or one of each block of the control board.
//! With a skin made by `cargo cuprite skin`, the drawings have symbols for the MOSFETs, and netlist2svg needs the same skin.
//! Without one, the MOSFETs are boxes.

use std::{error::Error, fs, path::PathBuf};

use cuprite_wire::schematic::SchematicOptions;

/// The blocks of the control board.
const BLOCKS: [&str; 9] = [
    "supply",
    "mcu",
    "panel",
    "aux",
    "indicators",
    "usb",
    "pt100",
    "thermocouple",
    "heater",
];

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let directory: PathBuf = arguments
        .next()
        .ok_or("usage: reflow_hot_plate <directory> [<skin>]")?
        .into();
    let mut options = SchematicOptions::new();
    if let Some(skin) = arguments.next() {
        options = options.mosfet_symbols(&fs::read_to_string(skin)?)?;
    }
    for (name, board) in reflow_hot_plate::boards() {
        let directory = directory.join(name);
        let drawings = directory.join("schematic");
        fs::create_dir_all(&drawings)?;
        let netlist = board.to_netlist()?;
        fs::write(directory.join("board.net"), netlist.to_kicad()?.to_string())?;
        fs::write(
            directory.join("board.snapshot"),
            netlist.snapshot().to_string(),
        )?;
        if name == "control_board" {
            for block in BLOCKS {
                let options = options.clone().subcircuit(format!("/{block}/"));
                let drawing = netlist.to_schematic_with(&options)?;
                fs::write(drawings.join(format!("{block}.json")), drawing.to_string())?;
            }
        } else {
            fs::write(
                drawings.join(format!("{name}.json")),
                netlist.to_schematic_with(&options)?.to_string(),
            )?;
        }
    }
    Ok(())
}
