//! Gives the Windows program its icon and version details. Other systems take them from the package.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("assets/icon.ico")
        .set("ProductName", "Vibecoder")
        .compile()
        .expect("cannot embed the icon");
}
