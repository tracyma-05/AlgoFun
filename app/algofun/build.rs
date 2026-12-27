//! Embeds the app icon as icon resource 1: Explorer shows it for the exe, and
//! GPUI loads resource 1 as the icon of every window (title bar, taskbar).

fn main() {
    println!("cargo:rerun-if-changed=assets/icon/app.ico");
    println!("cargo:rerun-if-changed=assets/app.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/app.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("compiling the icon resource");
    }
}
