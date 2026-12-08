fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rustc-link-lib=advapi32");
        println!("cargo:rerun-if-changed=assets/aura.rc");
        println!("cargo:rerun-if-changed=assets/aura.ico");
        let _ = embed_resource::compile("assets/aura.rc", embed_resource::NONE);
    }
}
