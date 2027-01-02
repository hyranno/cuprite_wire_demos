//! `cargo run -p linear_lab_psu -- <directory>` writes `board.net`, the KiCad netlist, and
//! `board.snapshot`, which gives the reference of each part by its name in the code. `schematic/` gets
//! a drawing of each block as JSON, for netlist2svg.

use std::{error::Error, fs, path::PathBuf};

use cuprite_wire::schematic::SchematicOptions;

fn main() -> Result<(), Box<dyn Error>> {
    let directory: PathBuf = std::env::args_os()
        .nth(1)
        .ok_or("usage: linear_lab_psu <directory>")?
        .into();
    fs::create_dir_all(&directory)?;
    let netlist = linear_lab_psu::board().to_netlist()?;
    fs::write(directory.join("board.net"), netlist.to_kicad()?.to_string())?;
    fs::write(
        directory.join("board.snapshot"),
        netlist.snapshot().to_string(),
    )?;
    let drawings = directory.join("schematic");
    fs::create_dir_all(&drawings)?;
    for path in netlist.subcircuit_paths() {
        let drawing = netlist.to_schematic_with(&SchematicOptions::new().subcircuit(&path))?;
        let file = format!("{}.json", path.trim_matches('/').replace('/', "_"));
        fs::write(drawings.join(file), drawing.to_string())?;
    }
    Ok(())
}
