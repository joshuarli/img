use std::{env, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let webp = root.join("vendor/libwebp");
    println!("cargo:rerun-if-changed={}", webp.display());
    println!("cargo:rerun-if-changed=shim.c");
    println!("cargo:rerun-if-changed=config");
    if env::var("TARGET").unwrap() == "x86_64-unknown-linux-musl" {
        build_webp_cc(&webp);
        return;
    }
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

// These source lists and flags mirror the x86_64-musl CMake Release build.
// Keep the CMake path for targets whose generated configuration has not yet
// been captured and verified on its target platform.
fn build_webp_cc(webp: &std::path::Path) {
    let config = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("config/x86_64-unknown-linux-musl");
    let build = || {
        let mut build = cc::Build::new();
        build.include(&config).include(webp).include(webp.join("src"))
            .define("HAVE_CONFIG_H", None).define("NDEBUG", None)
            .opt_level(3).pic(true).flag("-pthread").flag("-fvisibility=hidden")
            .warnings(false);
        build
    };
    let mut shim = cc::Build::new();
    shim.include(webp).include(webp.join("src")).warnings(false)
        .file("shim.c").compile("img_webp_shim");
    let mut mux = build();
    for file in MUX { mux.file(webp.join(file)); }
    mux.compile("webpmux");

    let mut core = build();
    for file in CORE { core.file(webp.join(file)); }
    let mut sse41 = build();
    sse41.flag("-msse4.1").cargo_metadata(false);
    for file in SSE41 { sse41.file(webp.join(file)); }
    let mut avx2 = build();
    avx2.flag("-mavx2").cargo_metadata(false);
    for file in AVX2 { avx2.file(webp.join(file)); }
    for obj in sse41.compile_intermediates().into_iter().chain(avx2.compile_intermediates()) {
        core.object(obj);
    }
    core.compile("webp");
    let mut sharp = build();
    for file in SHARPYUV { sharp.file(webp.join(file)); }
    sharp.compile("sharpyuv");
    println!("cargo:rustc-link-lib=m");
}

const CORE: &[&str] = &[
    "src/dec/alpha_dec.c",
    "src/dec/buffer_dec.c",
    "src/dec/frame_dec.c",
    "src/dec/idec_dec.c",
    "src/dec/io_dec.c",
    "src/dec/quant_dec.c",
    "src/dec/tree_dec.c",
    "src/dec/vp8_dec.c",
    "src/dec/vp8l_dec.c",
    "src/dec/webp_dec.c",
    "src/enc/alpha_enc.c",
    "src/enc/analysis_enc.c",
    "src/enc/backward_references_cost_enc.c",
    "src/enc/backward_references_enc.c",
    "src/enc/config_enc.c",
    "src/enc/cost_enc.c",
    "src/enc/filter_enc.c",
    "src/enc/frame_enc.c",
    "src/enc/histogram_enc.c",
    "src/enc/iterator_enc.c",
    "src/enc/near_lossless_enc.c",
    "src/enc/picture_enc.c",
    "src/enc/picture_csp_enc.c",
    "src/enc/picture_psnr_enc.c",
    "src/enc/picture_rescale_enc.c",
    "src/enc/picture_tools_enc.c",
    "src/enc/predictor_enc.c",
    "src/enc/quant_enc.c",
    "src/enc/syntax_enc.c",
    "src/enc/token_enc.c",
    "src/enc/tree_enc.c",
    "src/enc/vp8l_enc.c",
    "src/enc/webp_enc.c",
    "src/dsp/alpha_processing.c",
    "src/dsp/cpu.c",
    "src/dsp/dec.c",
    "src/dsp/dec_clip_tables.c",
    "src/dsp/filters.c",
    "src/dsp/lossless.c",
    "src/dsp/rescaler.c",
    "src/dsp/upsampling.c",
    "src/dsp/yuv.c",
    "src/dsp/alpha_processing_sse2.c",
    "src/dsp/dec_sse2.c",
    "src/dsp/filters_sse2.c",
    "src/dsp/lossless_sse2.c",
    "src/dsp/rescaler_sse2.c",
    "src/dsp/upsampling_sse2.c",
    "src/dsp/yuv_sse2.c",
    "src/dsp/alpha_processing_neon.c",
    "src/dsp/dec_neon.c",
    "src/dsp/filters_neon.c",
    "src/dsp/lossless_neon.c",
    "src/dsp/rescaler_neon.c",
    "src/dsp/upsampling_neon.c",
    "src/dsp/yuv_neon.c",
    "src/dsp/dec_msa.c",
    "src/dsp/filters_msa.c",
    "src/dsp/lossless_msa.c",
    "src/dsp/rescaler_msa.c",
    "src/dsp/upsampling_msa.c",
    "src/dsp/dec_mips32.c",
    "src/dsp/rescaler_mips32.c",
    "src/dsp/yuv_mips32.c",
    "src/dsp/alpha_processing_mips_dsp_r2.c",
    "src/dsp/dec_mips_dsp_r2.c",
    "src/dsp/filters_mips_dsp_r2.c",
    "src/dsp/lossless_mips_dsp_r2.c",
    "src/dsp/rescaler_mips_dsp_r2.c",
    "src/dsp/upsampling_mips_dsp_r2.c",
    "src/dsp/yuv_mips_dsp_r2.c",
    "src/dsp/cost.c",
    "src/dsp/enc.c",
    "src/dsp/lossless_enc.c",
    "src/dsp/ssim.c",
    "src/dsp/cost_sse2.c",
    "src/dsp/enc_sse2.c",
    "src/dsp/lossless_enc_sse2.c",
    "src/dsp/ssim_sse2.c",
    "src/dsp/cost_neon.c",
    "src/dsp/enc_neon.c",
    "src/dsp/lossless_enc_neon.c",
    "src/dsp/enc_msa.c",
    "src/dsp/lossless_enc_msa.c",
    "src/dsp/cost_mips32.c",
    "src/dsp/enc_mips32.c",
    "src/dsp/lossless_enc_mips32.c",
    "src/dsp/cost_mips_dsp_r2.c",
    "src/dsp/enc_mips_dsp_r2.c",
    "src/dsp/lossless_enc_mips_dsp_r2.c",
    "src/utils/bit_reader_utils.c",
    "src/utils/color_cache_utils.c",
    "src/utils/filters_utils.c",
    "src/utils/huffman_utils.c",
    "src/utils/palette.c",
    "src/utils/quant_levels_dec_utils.c",
    "src/utils/rescaler_utils.c",
    "src/utils/random_utils.c",
    "src/utils/thread_utils.c",
    "src/utils/utils.c",
    "src/utils/bit_writer_utils.c",
    "src/utils/huffman_encode_utils.c",
    "src/utils/quant_levels_utils.c",
];

const SSE41: &[&str] = &[
    "src/dsp/alpha_processing_sse41.c",
    "src/dsp/dec_sse41.c",
    "src/dsp/lossless_sse41.c",
    "src/dsp/upsampling_sse41.c",
    "src/dsp/yuv_sse41.c",
    "src/dsp/enc_sse41.c",
    "src/dsp/lossless_enc_sse41.c",
];

const AVX2: &[&str] = &[
    "src/dsp/lossless_avx2.c",
    "src/dsp/lossless_enc_avx2.c",
];

const MUX: &[&str] = &[
    "src/mux/anim_encode.c",
    "src/mux/muxedit.c",
    "src/mux/muxinternal.c",
    "src/mux/muxread.c",
];

const SHARPYUV: &[&str] = &[
    "sharpyuv/sharpyuv_sse2.c",
    "sharpyuv/sharpyuv_neon.c",
    "sharpyuv/sharpyuv_cpu.c",
    "sharpyuv/sharpyuv_csp.c",
    "sharpyuv/sharpyuv_dsp.c",
    "sharpyuv/sharpyuv_gamma.c",
    "sharpyuv/sharpyuv.c",
];
