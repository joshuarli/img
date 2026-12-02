use std::{env, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let webp = root.join("vendor/libwebp");
    println!("cargo:rerun-if-changed={}", webp.display());
    println!("cargo:rerun-if-changed=shim.c");
    let dst = cmake::Config::new(&webp)
        .profile("Release")
        .define("BUILD_SHARED_LIBS", "OFF")
        .define("CMAKE_INSTALL_LIBDIR", "lib")
        .define("WEBP_ENABLE_SIMD", "ON")
        .define("WEBP_BUILD_ANIM_UTILS", "OFF")
        .define("WEBP_BUILD_CWEBP", "OFF")
        .define("WEBP_BUILD_DWEBP", "OFF")
        .define("WEBP_BUILD_GIF2WEBP", "OFF")
        .define("WEBP_BUILD_IMG2WEBP", "OFF")
        .define("WEBP_BUILD_VWEBP", "OFF")
        .define("WEBP_BUILD_WEBPINFO", "OFF")
        .define("WEBP_BUILD_WEBPMUX", "OFF")
        .define("WEBP_BUILD_EXTRAS", "OFF")
        .define("WEBP_BUILD_LIBWEBPMUX", "ON")
        .build();
    cc::Build::new()
        .include(&webp)
        .include(webp.join("src"))
        .include(dst.join("include"))
        .warnings(false)
        .file("shim.c")
        .compile("img_webp_shim");
    println!("cargo:rustc-link-search=native={}", dst.join("lib").display());
    println!("cargo:rustc-link-lib=static=webpmux");
    println!("cargo:rustc-link-lib=static=webp");
    println!("cargo:rustc-link-lib=static=sharpyuv");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" { println!("cargo:rustc-link-lib=m"); }
}
