use std::{env, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let turbo = root.join("vendor/libjpeg-turbo");
    println!("cargo:rerun-if-changed={}", turbo.display());
    println!("cargo:rerun-if-changed=shim.c");
    println!("cargo:rerun-if-changed=config");
    println!("cargo:rerun-if-env-changed=NASM");
    if env::var("TARGET").unwrap() == "x86_64-unknown-linux-musl" {
        build_jpeg_cc(&turbo);
        return;
    }
    let dst = cmake::Config::new(&turbo)
        .profile("Release")
        .define("ENABLE_SHARED", "OFF")
        .define("ENABLE_STATIC", "ON")
        .define("REQUIRE_SIMD", "ON")
        .define("WITH_TURBOJPEG", "OFF")
        .define("WITH_TOOLS", "OFF")
        .define("WITH_TESTS", "OFF")
        .define("WITH_ARITH_DEC", "OFF")
        .define("WITH_ARITH_ENC", "OFF")
        .define("CMAKE_POSITION_INDEPENDENT_CODE", "ON")
        .define("CMAKE_INSTALL_LIBDIR", "lib")
        .build();
    cc::Build::new().include(dst.join("include")).warnings(false).file("shim.c").compile("img_turbo");
    println!("cargo:rustc-link-search=native={}", dst.join("lib").display());
    println!("cargo:rustc-link-lib=static=jpeg");
}

// Source lists and NASM options match the x86_64-musl CMake Release build.
fn build_jpeg_cc(turbo: &std::path::Path) {
    let config = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("config/x86_64-unknown-linux-musl");
    cc::Build::new().include(&config).include(turbo.join("src"))
        .warnings(false).file("shim.c").compile("img_turbo");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut build = cc::Build::new();
    build.include(&config).include(turbo.join("src"))
        .opt_level(3).pic(true).define("NDEBUG", None).warnings(false);
    for file in SOURCES { build.file(turbo.join(file)); }
    for file in ASM {
        let source = turbo.join(file);
        let obj = out.join(source.file_name().unwrap()).with_extension("o");
        let status = std::process::Command::new(env::var_os("NASM").unwrap_or_else(|| "nasm".into()))
            .arg("-f").arg("elf64").args(["-DELF", "-D__x86_64__", "-DPIC"])
            .arg(format!("-I{}/", turbo.join("simd/nasm").display()))
            .arg(format!("-I{}/", turbo.join("simd/x86_64").display()))
            .arg("-o").arg(&obj).arg(source).status().expect("run nasm");
        assert!(status.success(), "nasm failed for {file}");
        build.object(obj);
    }
    build.compile("jpeg");
}

const SOURCES: &[&str] = &[
    "src/jcapimin.c",
    "src/wrapper/jcapistd-8.c",
    "src/wrapper/jcapistd-12.c",
    "src/wrapper/jcapistd-16.c",
    "src/wrapper/jccoefct-8.c",
    "src/wrapper/jccoefct-12.c",
    "src/wrapper/jccolor-8.c",
    "src/wrapper/jccolor-12.c",
    "src/wrapper/jccolor-16.c",
    "src/wrapper/jcdctmgr-8.c",
    "src/wrapper/jcdctmgr-12.c",
    "src/wrapper/jcdiffct-8.c",
    "src/wrapper/jcdiffct-12.c",
    "src/wrapper/jcdiffct-16.c",
    "src/jchuff.c",
    "src/jcicc.c",
    "src/jcinit.c",
    "src/jclhuff.c",
    "src/wrapper/jclossls-8.c",
    "src/wrapper/jclossls-12.c",
    "src/wrapper/jclossls-16.c",
    "src/wrapper/jcmainct-8.c",
    "src/wrapper/jcmainct-12.c",
    "src/wrapper/jcmainct-16.c",
    "src/jcmarker.c",
    "src/jcmaster.c",
    "src/jcomapi.c",
    "src/jcparam.c",
    "src/jcphuff.c",
    "src/wrapper/jcprepct-8.c",
    "src/wrapper/jcprepct-12.c",
    "src/wrapper/jcprepct-16.c",
    "src/wrapper/jcsample-8.c",
    "src/wrapper/jcsample-12.c",
    "src/wrapper/jcsample-16.c",
    "src/jctrans.c",
    "src/jdapimin.c",
    "src/wrapper/jdapistd-8.c",
    "src/wrapper/jdapistd-12.c",
    "src/wrapper/jdapistd-16.c",
    "src/jdatadst.c",
    "src/jdatasrc.c",
    "src/wrapper/jdcoefct-8.c",
    "src/wrapper/jdcoefct-12.c",
    "src/wrapper/jdcolor-8.c",
    "src/wrapper/jdcolor-12.c",
    "src/wrapper/jdcolor-16.c",
    "src/wrapper/jddctmgr-8.c",
    "src/wrapper/jddctmgr-12.c",
    "src/wrapper/jddiffct-8.c",
    "src/wrapper/jddiffct-12.c",
    "src/wrapper/jddiffct-16.c",
    "src/jdhuff.c",
    "src/jdicc.c",
    "src/jdinput.c",
    "src/jdlhuff.c",
    "src/wrapper/jdlossls-8.c",
    "src/wrapper/jdlossls-12.c",
    "src/wrapper/jdlossls-16.c",
    "src/wrapper/jdmainct-8.c",
    "src/wrapper/jdmainct-12.c",
    "src/wrapper/jdmainct-16.c",
    "src/jdmarker.c",
    "src/jdmaster.c",
    "src/wrapper/jdmerge-8.c",
    "src/wrapper/jdmerge-12.c",
    "src/jdphuff.c",
    "src/wrapper/jdpostct-8.c",
    "src/wrapper/jdpostct-12.c",
    "src/wrapper/jdpostct-16.c",
    "src/wrapper/jdsample-8.c",
    "src/wrapper/jdsample-12.c",
    "src/wrapper/jdsample-16.c",
    "src/jdtrans.c",
    "src/jerror.c",
    "src/jfdctflt.c",
    "src/wrapper/jfdctfst-8.c",
    "src/wrapper/jfdctfst-12.c",
    "src/wrapper/jfdctint-8.c",
    "src/wrapper/jfdctint-12.c",
    "src/wrapper/jidctflt-8.c",
    "src/wrapper/jidctflt-12.c",
    "src/wrapper/jidctfst-8.c",
    "src/wrapper/jidctfst-12.c",
    "src/wrapper/jidctint-8.c",
    "src/wrapper/jidctint-12.c",
    "src/wrapper/jidctred-8.c",
    "src/wrapper/jidctred-12.c",
    "src/jmemmgr.c",
    "src/jmemnobs.c",
    "src/jpeg_nbits.c",
    "src/wrapper/jquant1-8.c",
    "src/wrapper/jquant1-12.c",
    "src/wrapper/jquant2-8.c",
    "src/wrapper/jquant2-12.c",
    "src/wrapper/jutils-8.c",
    "src/wrapper/jutils-12.c",
    "src/wrapper/jutils-16.c",
    "simd/jsimd.c",
];

const ASM: &[&str] = &[
    "simd/x86_64/jsimdcpu.asm",
    "simd/x86_64/jfdctflt-sse.asm",
    "simd/x86_64/jccolor-sse2.asm",
    "simd/x86_64/jcgray-sse2.asm",
    "simd/x86_64/jchuff-sse2.asm",
    "simd/x86_64/jcphuff-sse2.asm",
    "simd/x86_64/jcsample-sse2.asm",
    "simd/x86_64/jdcolor-sse2.asm",
    "simd/x86_64/jdmerge-sse2.asm",
    "simd/x86_64/jdsample-sse2.asm",
    "simd/x86_64/jfdctfst-sse2.asm",
    "simd/x86_64/jfdctint-sse2.asm",
    "simd/x86_64/jidctflt-sse2.asm",
    "simd/x86_64/jidctfst-sse2.asm",
    "simd/x86_64/jidctint-sse2.asm",
    "simd/x86_64/jidctred-sse2.asm",
    "simd/x86_64/jquantf-sse2.asm",
    "simd/x86_64/jquanti-sse2.asm",
    "simd/x86_64/jccolor-avx2.asm",
    "simd/x86_64/jcgray-avx2.asm",
    "simd/x86_64/jcsample-avx2.asm",
    "simd/x86_64/jdcolor-avx2.asm",
    "simd/x86_64/jdmerge-avx2.asm",
    "simd/x86_64/jdsample-avx2.asm",
    "simd/x86_64/jfdctint-avx2.asm",
    "simd/x86_64/jidctint-avx2.asm",
    "simd/x86_64/jquanti-avx2.asm",
];
