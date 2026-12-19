fn main() {
    // see dbus_connection_open_private in src/a11y.rs: libatspi must find ours first
    println!("cargo:rustc-link-arg=-Wl,--export-dynamic-symbol=dbus_connection_open_private");
    println!("cargo:rerun-if-changed=build.rs");
}
