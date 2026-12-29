//! Builds the C files of `original/firmware/` with the stand-ins in `hal/`, as a shared library for this computer.

use std::{env, fs, path::Path, process::Command};

fn main() {
    let original = Path::new("../original/firmware");
    let library = Path::new(&env::var("OUT_DIR").unwrap()).join("libfirmware.so");

    let mut gcc = Command::new("gcc");
    gcc.args(["-shared", "-fPIC", "-O2", "-o"]).arg(&library);
    // Each loaded copy uses its own variables, and nothing is missing.
    gcc.args(["-Wl,-Bsymbolic", "-Wl,--no-undefined"]);
    // As on the microcontroller: `char` has no sign, and no operation is fused with the next one.
    gcc.args(["-funsigned-char", "-ffp-contract=off"]);
    // `hal/host.c` calls `main`, and the C library of this computer has a `printf` of its own.
    gcc.args(["-Dmain=firmware_main", "-Dprintf=host_printf"]);
    gcc.arg("-Ihal");
    for directory in ["Core/Inc", "USB_DEVICE/App"] {
        gcc.arg("-I").arg(original.join(directory));
    }
    gcc.arg("hal/host.c").arg(original.join("Core/Src/main.c"));
    for component in fs::read_dir(original.join("Components")).unwrap() {
        let component = component.unwrap().path();
        gcc.arg("-I").arg(component.join("Inc"));
        // The profiles are only headers.
        if let Ok(sources) = fs::read_dir(component.join("Src")) {
            gcc.args(sources.map(|source| source.unwrap().path()));
        }
    }
    gcc.arg("-lm");
    let status = gcc.status().expect("gcc is needed to build the C firmware");
    assert!(status.success(), "gcc failed");

    println!("cargo::rustc-env=FIRMWARE={}", library.display());
    println!("cargo::rerun-if-changed=hal");
    println!("cargo::rerun-if-changed={}", original.display());
}
