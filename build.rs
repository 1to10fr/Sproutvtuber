//! Embeds the app icon and version info into the Windows .exe so Explorer,
//! the taskbar and shortcuts show the logo. A failure here only costs the icon.

fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/icon.ico");
        res.set("ProductName", "Rustyvtuber");
        res.set("FileDescription", "Rustyvtuber");
        if let Err(e) = res.compile() {
            println!("cargo:warning=could not embed the Windows icon: {e}");
        }
    }
    println!("cargo:rerun-if-changed=assets/icons/icon.ico");
}
