//! The netlist of the board against the committed one. After an intended change, write it again with
//! `CUPRITE_WIRE_UPDATE_SNAPSHOTS=1 cargo test board_snapshot`.

use royalblue54l_feather::board;

#[test]
fn board_snapshot() {
    let netlist = board().build(&()).to_netlist().unwrap();
    netlist
        .snapshot()
        .assert_matches(concat!(env!("CARGO_MANIFEST_DIR"), "/board.snapshot"));
}
