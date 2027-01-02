#!/bin/bash
# The commands of README.md, the independent ones in parallel, and two rules of CLAUDE.md that they
# do not cover. Logs go to $1, an empty directory given as an absolute path.
set -u
export L=$1
cd "$(git rev-parse --show-toplevel)" || exit 1

job() {
  local line=$1
  local name=${line%%@*}
  local start=$SECONDS
  bash -c "set -eo pipefail; ${line#*@}" >"$L/$name.log" 2>&1
  echo "$? $name $((SECONDS - start))s" >>"$L/status"
}
export -f job

# The third-party files that main has are neither changed nor deleted. New ones may be added.
frozen_files() {
  local base changed
  base=$(git merge-base main HEAD) || return
  changed=$(git diff --no-renames --diff-filter=a --name-status "$base" -- ':(glob)*/original/**' ':(glob)*/libs/**') || return
  [ -z "$changed" ] || { echo "third-party files differ from main:"; echo "$changed"; return 1; }
}
# cuprite_wire and its companions come from crates.io only.
crates_io() {
  python3 - <<'EOF'
import sys, tomllib
packages = tomllib.load(open("Cargo.lock", "rb"))["package"]
cuprite = [p for p in packages if p["name"].startswith("cuprite")]
wrong = [p for p in cuprite if p.get("source") != "registry+https://github.com/rust-lang/crates.io-index"]
for p in wrong:
    print(p["name"], p["version"], "is from", p.get("source", "a path"))
sys.exit(bool(wrong) or not cuprite)
EOF
}
export -f frozen_files crates_io

jobs_list() {
  echo "frozen_files@frozen_files"
  echo "crates_io@crates_io"
  # Every test target but closed_loop in a process of its own, and closed_loop by its tests.
  for d in b_parasite beogram_riaa linear_lab_psu mppt_2420_hc royalblue54l_feather scan2000_ssr shrike_analog reflow_hot_plate; do
    for t in "$d"/tests/*.rs; do
      t=$(basename "$t" .rs)
      [ "$t" = closed_loop ] || echo "test_${d}_$t@cargo test --locked -p $d --test $t"
    done
    echo "lib_$d@cargo test --locked -p $d --lib --bins"
  done
  echo "c_firmware@cargo test --locked -p reflow_hot_plate_c_firmware"
  echo "mppt_firmware@cargo test --locked -p mppt_2420_hc_firmware"
  # With the firmware, if it has been built (mppt_2420_hc/README.md).
  if [ -n "${MPPT_FIRMWARE:-}" ]; then
    echo "mppt_pins@cargo test --locked -p mppt_2420_hc_firmware --test pins -- --ignored"
    for t in $(grep -A2 '^#\[test\]' mppt_2420_hc/firmware/tests/closed_loop.rs | sed -n 's/^fn \(\w*\).*/\1/p'); do
      echo "mppt_loop_$t@cargo test --locked -p mppt_2420_hc_firmware --test closed_loop -- --ignored --exact $t"
    done
  fi
  echo "parasite_firmware@cargo test --locked -p b_parasite_firmware"
  # The same (b_parasite/README.md).
  if [ -n "${PARASITE_FIRMWARE:-}" ]; then
    echo "parasite_pins@cargo test --locked -p b_parasite_firmware --test pins -- --ignored"
    for t in every_30_ms every_100_ms; do
      echo "parasite_wake_$t@cargo test --locked -p b_parasite_firmware --test wake -- --ignored --exact $t"
    done
  fi
  echo "lib_firmware@cargo test --locked -p reflow_hot_plate_firmware --lib"
  echo "doc@cargo test --locked --doc"
  for t in $(grep -A1 '^#\[test\]' reflow_hot_plate/tests/closed_loop.rs | sed -n 's/^fn \(\w*\).*/\1/p'); do
    echo "loop_$t@cargo test --locked -p reflow_hot_plate --test closed_loop -- --exact $t"
  done
  echo "compare_unit@python3 -m unittest discover tools/compare"
  for d in b_parasite beogram_riaa linear_lab_psu mppt_2420_hc royalblue54l_feather scan2000_ssr shrike_analog; do
    echo "net_$d@cargo run --locked -p $d -- out/$d; python3 tools/compare/compare.py $d/refs.toml $d/original.net out/$d"
  done
  echo 'net_reflow@cargo run --locked -p reflow_hot_plate -- out/reflow_hot_plate; for b in control_board front_panel heatbed; do python3 tools/compare/compare.py reflow_hot_plate/boards/$b/refs.toml reflow_hot_plate/boards/$b/original.net out/reflow_hot_plate/$b; done'
  echo 'board_mppt_2420_hc@python3 tools/compare/compare_board.py mppt_2420_hc/board.toml mppt_2420_hc/original.net'
  echo 'originals@E="python3 tools/compare/export_original.py --check"; $E b_parasite/original/parasite.kicad_sch b_parasite/original.net; $E beogram_riaa/original/RIAA.kicad_sch beogram_riaa/original.net; $E linear_lab_psu/original/Zasilacz_laboratoryjny.kicad_sch linear_lab_psu/original.net; $E mppt_2420_hc/converted/mppt-2420-hc.kicad_sch mppt_2420_hc/original.net; $E royalblue54l_feather/original/RoyalBlue54L-Feather.kicad_sch royalblue54l_feather/original.net; $E scan2000_ssr/original/SCAN2000.kicad_sch scan2000_ssr/original.net; $E shrike_analog/original/ShrikeLite_Analog_2ch.kicad_sch shrike_analog/original.net; for b in control_board front_panel heatbed; do $E reflow_hot_plate/original/$b/$b.kicad_sch reflow_hot_plate/boards/$b/original.net; done'
}

jobs_list | xargs -d '\n' -P 8 -n 1 bash -c 'job "$1"' _
# These need the netlists.
footprint_jobs() {
  local fetch='f() { python3 tools/fetch_footprints.py $1/footprints.toml out/$1/footprints; }; f'
  local check='cargo cuprite check-footprints --deny-warnings'
  echo "footprints_b_parasite@$fetch b_parasite; $check --footprints out/b_parasite/footprints out/b_parasite/board.net"
  echo "footprints_beogram_riaa@$fetch beogram_riaa; $check --footprints out/beogram_riaa/footprints out/beogram_riaa/board.net"
  echo "footprints_linear_lab_psu@$check out/linear_lab_psu/board.net"
  # Not --deny-warnings for the charge controller: the pads `~` of its fiducials (FID1 to FID3) are a known warning.
  echo "footprints_mppt_2420_hc@$fetch mppt_2420_hc; cargo cuprite check-footprints --footprints out/mppt_2420_hc/footprints out/mppt_2420_hc/board.net"
  echo "footprints_royalblue54l_feather@$fetch royalblue54l_feather; $check --footprints out/royalblue54l_feather/footprints --footprints royalblue54l_feather/libs/nordic-lib-kicad/footprints out/royalblue54l_feather/board.net"
  echo "footprints_scan2000_ssr@$fetch scan2000_ssr; $check --footprints out/scan2000_ssr/footprints out/scan2000_ssr/board.net"
  echo "footprints_shrike_analog@$fetch shrike_analog; $check --footprints out/shrike_analog/footprints out/shrike_analog/board.net"
  echo "footprints_reflow_hot_plate@$fetch reflow_hot_plate; for b in control_board front_panel heatbed; do $check --footprints out/reflow_hot_plate/footprints out/reflow_hot_plate/\$b/board.net; done"
}
footprint_jobs | xargs -d '\n' -P 4 -n 1 bash -c 'job "$1"' _

sort "$L/status"
for n in $(grep -v '^0 ' "$L/status" | cut -d' ' -f2); do
  echo "== $n"
  tail -25 "$L/$n.log"
done
grep -h "test result" "$L"/*.log | awk '{p += $4; f += $6} END {print p " passed, " f " failed"}'
