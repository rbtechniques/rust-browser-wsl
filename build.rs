fn main() {
    println!("cargo:rerun-if-changed=assets/brand/app.ico");
    if std::env::var_os("CARGO_CFG_TARGET_OS").as_deref() == Some(std::ffi::OsStr::new("windows")) {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/brand/app.ico");
        resource
            .compile()
            .expect("could not embed the application icon");
    }
}
