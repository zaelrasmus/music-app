fn main() {
    // The icon is compiled *into* the executable as a Windows resource, and
    // Cargo will not notice it changed.
    //
    // `tauri_build::build()` declares its own inputs -- the config, the
    // frontend output -- and the icon is not among them. A build script that
    // names any input is only re-run when one of those changes, so replacing
    // `icons/icon.ico` and rebuilding does nothing at all: measured, `cargo
    // build` finished in two seconds without relinking, and the executable
    // still carried the previous icon. Nothing warns about this. The app just
    // keeps the old face through every build, including a release one.
    //
    // Named specifically rather than watching the whole folder: this one file
    // is what ends up in the binary, while the PNGs beside it are read at
    // packaging time and need no rebuild.
    println!("cargo:rerun-if-changed=icons/icon.ico");

    tauri_build::build()
}
