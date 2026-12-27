//! The netlist of the board against the committed one. After an intended change, write it again with
//! `CUPRITE_WIRE_UPDATE_SNAPSHOTS=1 cargo test board_snapshot`.

use royalblue54l_feather::board;

#[test]
fn board_snapshot() {
    let netlist = board().to_netlist().unwrap();
    netlist
        .snapshot()
        .assert_matches(concat!(env!("CARGO_MANIFEST_DIR"), "/board.snapshot"));
}

/// Every part has its reference in `refs.toml`, and every reference there has a part.
#[test]
fn references_are_kept() {
    let netlist = board().to_netlist().unwrap();
    assert!(netlist.warnings.is_empty(), "{:#?}", netlist.warnings);
}
