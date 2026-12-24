//! `cargo run -p royalblue54l_feather -- <directory>` writes `board.net`, the KiCad netlist, and
//! `board.snapshot`, which gives the reference of each part by its name in the code. `schematic/` gets
//! a drawing of each block as JSON, for netlist2svg.

use std::{error::Error, fs, path::PathBuf};

use cuprite_wire::schematic::SchematicOptions;

/// The blocks with a drawing. Those inside another block are drawn with it.
const BLOCKS: [&str; 7] = [
    "usb", "pmic", "debugger", "mcu", "headers", "battery", "qwiic",
];

fn main() -> Result<(), Box<dyn Error>> {
    let directory: PathBuf = std::env::args_os()
        .nth(1)
        .ok_or("usage: royalblue54l_feather <directory>")?
        .into();
    fs::create_dir_all(&directory)?;
    let netlist = royalblue54l_feather::board().build(&()).to_netlist()?;
    fs::write(directory.join("board.net"), netlist.to_kicad()?.to_string())?;
    fs::write(
        directory.join("board.snapshot"),
        netlist.snapshot().to_string(),
    )?;
    let drawings = directory.join("schematic");
    fs::create_dir_all(&drawings)?;
    for block in BLOCKS {
        let options = SchematicOptions::new().subcircuit(format!("/{block}/"));
        let drawing = netlist.to_schematic_with(&options)?;
        fs::write(drawings.join(format!("{block}.json")), drawing.to_string())?;
    }
    Ok(())
}
