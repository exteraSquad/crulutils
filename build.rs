fn main() {
    let src_dir = "src/cxx/bithash";

    println!("cargo:rerun-if-changed={src_dir}/bithash.c");
    println!("cargo:rerun-if-changed={src_dir}/bithash.h");

    cc::Build::new()
        .file(format!("{src_dir}/bithash.c"))
        .include(src_dir)
        .define("BITHASH_BUILD", None)
        .warnings(true)
        .compile("bithash");
}
