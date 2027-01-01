//! `cargo run -p scan2000_ssr -- <directory>` writes `board.net`, the KiCad netlist, and
//! `board.snapshot`, which gives the reference of each part by its name in the code. `schematic/` gets
//! a drawing of each block as JSON, for netlist2svg.

use std::{error::Error, fs, path::PathBuf};

use cuprite_wire::schematic::SchematicOptions;

/// The blocks with a drawing each. The channels of the banks are all like the first one.
const BLOCKS: [&str; 9] = [
    "slot",
    "buffers",
    "supply",
    "fpga",
    "memory",
    "bank1",
    "bank1/channel1",
    "bank2",
    "buses",
];

fn main() -> Result<(), Box<dyn Error>> {
    let directory: PathBuf = std::env::args_os()
        .nth(1)
        .ok_or("usage: scan2000_ssr <directory>")?
        .into();
    fs::create_dir_all(&directory)?;
    let netlist = scan2000_ssr::board().to_netlist()?;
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
        fs::write(
            drawings.join(format!("{}.json", block.replace('/', "_"))),
            drawing.to_string(),
        )?;
    }
    Ok(())
}
