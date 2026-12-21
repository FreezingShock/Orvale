//! Embeds the Orvale icon (`brand/icon/orvale.ico`) as the Windows executable icon. Other platforms skip it,
//! and their window icon comes from `orvale_shell::icon` at run time.
fn main() {
    println!("cargo:rerun-if-changed=../../brand/icon/orvale.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        #[cfg(windows)]
        {
            let mut res = winres::WindowsResource::new();
            res.set_icon("../../brand/icon/orvale.ico");
            res.compile().expect("embed the Windows icon");
        }
    }
}
