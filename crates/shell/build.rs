//! Gives the program its icon, its manifest and what Explorer says about it.
#[path="res/mark.rs"]
mod mark;
fn main() {
    let dir = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    mark::write(&dir);
    let icon = dir.join("ksn-tar.ico");
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon(icon.to_str().unwrap())
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "ksn-tar")
        .set("FileDescription", "ksn-tar")
        .set("CompanyName", "Smooth contributors")
        .set("OriginalFilename", "ksn-tar.exe")
        .set("InternalName", "ksn-tar")
        .set("LegalCopyright", "Smooth contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        panic!("Cannot embed ksn-tar resources: {e}");
    }
}
