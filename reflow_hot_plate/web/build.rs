//! Passes the link arguments of `cuprite_wire_web` on to the program (see its README). There are none for a native build.

fn main() {
    let args = std::env::var("DEP_CUPRITE_WIRE_WEB_LINK_ARGS").unwrap_or_default();
    for arg in args.split('\t').filter(|arg| !arg.is_empty()) {
        println!("cargo::rustc-link-arg-bins={arg}");
    }
}
