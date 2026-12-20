fn main() {
    println!("cargo:rerun-if-changed=build/windows/wen.rc");
    println!("cargo:rerun-if-changed=build/windows/wen.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("build/windows/wen.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("failed to embed Windows resources");
    }
}
