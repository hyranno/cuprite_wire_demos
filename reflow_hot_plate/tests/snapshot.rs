//! The netlist of each board against the committed one. After an intended change, write them again with
//! `CUPRITE_WIRE_UPDATE_SNAPSHOTS=1 cargo test board_snapshot`.

use reflow_hot_plate::boards;

#[test]
fn board_snapshots() {
    for (name, board) in boards() {
        let path = format!(
            "{}/boards/{name}/board.snapshot",
            env!("CARGO_MANIFEST_DIR")
        );
        board.to_netlist().unwrap().snapshot().assert_matches(path);
    }
}

/// Every part has its reference in `refs.toml`, and every reference there has a part.
#[test]
fn references_are_kept() {
    for (name, board) in boards() {
        let netlist = board.to_netlist().unwrap();
        assert!(
            netlist.warnings.is_empty(),
            "{name}: {:#?}",
            netlist.warnings
        );
    }
}
