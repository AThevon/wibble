//! The app's executable looks for embedded frameworks in the bundle's
//! `Contents/Frameworks` (Sparkle, which `scripts/bundle.sh` puts there).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-link-arg-bin=wibble=-Wl,-rpath,@executable_path/../Frameworks");
}
