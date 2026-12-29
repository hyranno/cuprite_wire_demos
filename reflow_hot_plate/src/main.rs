//! `cargo run -p reflow_hot_plate -- <directory>` writes a directory for each board: `board.net`, the KiCad
//! netlist, `board.snapshot`, which gives the reference of each part by its name in the code, and in
//! `schematic/` a drawing as JSON, for netlist2svg.

use std::{error::Error, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let directory: PathBuf = std::env::args_os()
        .nth(1)
        .ok_or("usage: reflow_hot_plate <directory>")?
        .into();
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
        fs::write(
            drawings.join(format!("{name}.json")),
            netlist.to_schematic().to_string(),
        )?;
    }
    Ok(())
}
