use std::{env, path::PathBuf};

fn main() {
    let target = env::var("TARGET").unwrap();
    assert!(matches!(target.as_str(), "x86_64-unknown-linux-musl" | "aarch64-unknown-linux-musl" | "aarch64-apple-darwin"),
        "supported targets: x86_64-unknown-linux-musl, aarch64-unknown-linux-musl, aarch64-apple-darwin");
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let aom = root.join("vendor/libaom");
    let avif = root.join("vendor/libavif");
    println!("cargo:rerun-if-changed={}", aom.display());
    println!("cargo:rerun-if-changed={}", avif.display());
    println!("cargo:rerun-if-changed=shim.c");
    println!("cargo:rerun-if-changed=config");
    println!("cargo:rerun-if-env-changed=NASM");
    build_avif(&avif, &aom);
    build_aom_cc(&aom, &target);
    println!("cargo:rustc-link-lib=m");
}

fn build_avif(avif: &std::path::Path, aom: &std::path::Path) {
    let mut build = cc::Build::new();
    build.include(avif.join("include")).include(aom)
        .define("AVIF_CODEC_AOM", "1").define("AVIF_CODEC_AOM_ENCODE", "1")
        .warnings(false);
    for name in ["alpha", "avif", "colr", "colrconvert", "diag", "exif", "gainmap", "io", "mem", "obu", "properties", "rawdata", "read", "reformat", "reformat_libsharpyuv", "reformat_libyuv", "sampletransform", "stream", "utils", "write", "codec_aom"] {
        build.file(avif.join("src").join(format!("{name}.c")));
    }
    build.file("shim.c").compile("avif");
}

// Source and ISA lists follow the CMake Release archives for each target.
fn build_aom_cc(aom: &std::path::Path, target: &str) {
    let base = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("config");
    let config = base.join(target);
    let shared = base.join("common");
    let arm_shared = base.join("arm64");
    let x86 = target.starts_with("x86_64");
    let build = || {
        let mut b = cc::Build::new();
        b.include(aom).include(&config).include(&arm_shared).include(&shared).include(aom.join("common"))
            .std("c99").opt_level(3).pic(true).warnings(false)
            .flag("-U_FORTIFY_SOURCE").define("_FORTIFY_SOURCE", "0")
            .define("_LARGEFILE_SOURCE", None).define("_FILE_OFFSET_BITS", "64")
            .define("NDEBUG", None);
        if !x86 { b.flag_if_supported("-flax-vector-conversions=none"); }
        b
    };
    let mut core = build();
    for file in COMMON { core.file(aom.join(file)); }
    if !x86 { for file in ARM_CORE { core.file(aom.join(file)); } }
    let cfg = if x86 { &config } else { &arm_shared };
    core.file(cfg.join("config/aom_config.c"));
    for file in ["gen_src/aom_av1_no_op.c", "gen_src/aom_dsp_no_op.c"] { core.file(shared.join(file)); }
    let x86_groups: &[(&str, &[&str])] = &[("-msse2", SSE2), ("-msse3", SSE3), ("-mssse3", SSSE3),
        ("-msse4.1", SSE41), ("-msse4.2", SSE42), ("-mavx", AVX), ("-mavx2", AVX2)];
    let mac_groups: &[(&str, &[&str])] = &[("-march=armv8-a+crc", CRC32),
        ("-march=armv8.2-a+dotprod", DOTPROD), ("-march=armv8.2-a+dotprod+i8mm", I8MM),
        ("-march=armv8.2-a+dotprod+i8mm+sve", SVE), ("-march=armv9-a+i8mm+sve2", SVE2)];
    let groups = if x86 { x86_groups } else if target == "aarch64-apple-darwin" { mac_groups } else { &[] };
    for &(flag, files) in groups {
        let mut simd = build();
        simd.flag(flag).cargo_metadata(false);
        if flag == "-mavx2" {
            simd.flag_if_supported("-mno-avx256-split-unaligned-load")
                .flag_if_supported("-mno-avx256-split-unaligned-store");
        }
        for file in files { simd.file(aom.join(file)); }
        for obj in simd.compile_intermediates() { core.object(obj); }
    }
    if x86 {
        let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
        for file in ASM {
            let source = aom.join(file);
            let obj = out.join(source.file_name().unwrap()).with_extension("o");
            let status = std::process::Command::new(env::var_os("NASM").unwrap_or_else(|| "nasm".into()))
                .arg("-f").arg("elf64").arg("-DPIC")
                .arg(format!("-I{}/", aom.display())).arg(format!("-I{}/", config.display()))
                .arg("-o").arg(&obj).arg(source).status().expect("run nasm");
            assert!(status.success(), "nasm failed for {file}");
            core.object(obj);
        }
    }
    core.compile("aom");
}

const COMMON: &[&str] = &[
    "aom_dsp/aom_dsp_rtcd.c",
    "aom_scale/aom_scale_rtcd.c",
    "av1/common/av1_rtcd.c",
    "aom/src/aom_codec.c",
    "aom/src/aom_decoder.c",
    "aom/src/aom_encoder.c",
    "aom/src/aom_image.c",
    "aom/src/aom_integer.c",
    "aom_dsp/aom_convolve.c",
    "aom_dsp/bitreader_buffer.c",
    "aom_dsp/bitwriter_buffer.c",
    "aom_dsp/blend_a64_hmask.c",
    "aom_dsp/blend_a64_mask.c",
    "aom_dsp/blend_a64_vmask.c",
    "aom_dsp/entcode.c",
    "aom_dsp/intrapred.c",
    "aom_dsp/loopfilter.c",
    "aom_dsp/odintrin.c",
    "aom_dsp/avg.c",
    "aom_dsp/bitwriter.c",
    "aom_dsp/blk_sse_sum.c",
    "aom_dsp/entenc.c",
    "aom_dsp/fft.c",
    "aom_dsp/fwd_txfm.c",
    "aom_dsp/psnr.c",
    "aom_dsp/quantize.c",
    "aom_dsp/sad.c",
    "aom_dsp/sad_av1.c",
    "aom_dsp/subtract.c",
    "aom_dsp/sse.c",
    "aom_dsp/ssim.c",
    "aom_dsp/sum_squares.c",
    "aom_dsp/variance.c",
    "aom_dsp/pyramid.c",
    "aom_dsp/binary_codes_writer.c",
    "aom_dsp/flow_estimation/corner_detect.c",
    "aom_dsp/flow_estimation/corner_match.c",
    "aom_dsp/flow_estimation/disflow.c",
    "aom_dsp/flow_estimation/flow_estimation.c",
    "aom_dsp/grain_table.c",
    "aom_dsp/noise_model.c",
    "aom_dsp/noise_util.c",
    "aom_dsp/flow_estimation/ransac.c",
    "aom_mem/aom_mem.c",
    "aom_util/aom_thread.c",
    "aom_scale/generic/yv12config.c",
    "aom_scale/generic/yv12extend.c",
    "common/args_helper.c",
    "av1/arg_defs.c",
    "av1/common/alloccommon.c",
    "av1/common/av1_inv_txfm1d.c",
    "av1/common/av1_inv_txfm2d.c",
    "av1/common/av1_loopfilter.c",
    "av1/common/av1_txfm.c",
    "av1/common/blockd.c",
    "av1/common/cdef.c",
    "av1/common/cdef_block.c",
    "av1/common/cfl.c",
    "av1/common/common_data.c",
    "av1/common/convolve.c",
    "av1/common/debugmodes.c",
    "av1/common/entropy.c",
    "av1/common/entropymode.c",
    "av1/common/entropymv.c",
    "av1/common/frame_buffers.c",
    "av1/common/idct.c",
    "av1/common/mvref_common.c",
    "av1/common/obu_util.c",
    "av1/common/pred_common.c",
    "av1/common/quant_common.c",
    "av1/common/reconinter.c",
    "av1/common/reconintra.c",
    "av1/common/resize.c",
    "av1/common/restoration.c",
    "av1/common/scale.c",
    "av1/common/scan.c",
    "av1/common/seg_common.c",
    "av1/common/thread_common.c",
    "av1/common/tile_common.c",
    "av1/common/timing.c",
    "av1/common/txb_common.c",
    "av1/common/warped_motion.c",
    "av1/av1_cx_iface.c",
    "av1/encoder/aq_complexity.c",
    "av1/encoder/aq_cyclicrefresh.c",
    "av1/encoder/aq_variance.c",
    "av1/encoder/allintra_vis.c",
    "av1/encoder/av1_fwd_txfm1d.c",
    "av1/encoder/av1_fwd_txfm2d.c",
    "av1/encoder/av1_quantize.c",
    "av1/encoder/bitstream.c",
    "av1/encoder/cnn.c",
    "av1/encoder/compound_type.c",
    "av1/encoder/context_tree.c",
    "av1/encoder/cost.c",
    "av1/encoder/encodeframe.c",
    "av1/encoder/encodeframe_utils.c",
    "av1/encoder/encodemb.c",
    "av1/encoder/encodemv.c",
    "av1/encoder/encode_strategy.c",
    "av1/encoder/encoder.c",
    "av1/encoder/encoder_utils.c",
    "av1/encoder/encodetxb.c",
    "av1/encoder/ethread.c",
    "av1/encoder/extend.c",
    "av1/encoder/external_partition.c",
    "av1/encoder/firstpass.c",
    "av1/encoder/global_motion.c",
    "av1/encoder/global_motion_facade.c",
    "av1/encoder/gop_structure.c",
    "av1/encoder/hash.c",
    "av1/encoder/hash_motion.c",
    "av1/encoder/hybrid_fwd_txfm.c",
    "av1/encoder/interp_search.c",
    "av1/encoder/level.c",
    "av1/encoder/lookahead.c",
    "av1/encoder/mcomp.c",
    "av1/encoder/ml.c",
    "av1/encoder/motion_search_facade.c",
    "av1/encoder/mv_prec.c",
    "av1/encoder/palette.c",
    "av1/encoder/partition_search.c",
    "av1/encoder/partition_strategy.c",
    "av1/encoder/pass2_strategy.c",
    "av1/encoder/pickcdef.c",
    "av1/encoder/picklpf.c",
    "av1/encoder/pickrst.c",
    "av1/encoder/ratectrl.c",
    "av1/encoder/rd.c",
    "av1/encoder/rdopt.c",
    "av1/encoder/nonrd_pickmode.c",
    "av1/encoder/nonrd_opt.c",
    "av1/encoder/reconinter_enc.c",
    "av1/encoder/segmentation.c",
    "av1/encoder/speed_features.c",
    "av1/encoder/superres_scale.c",
    "av1/encoder/svc_layercontext.c",
    "av1/encoder/temporal_filter.c",
    "av1/encoder/tokenize.c",
    "av1/encoder/tpl_model.c",
    "av1/encoder/tx_search.c",
    "av1/encoder/txb_rdopt.c",
    "av1/encoder/intra_mode_search.c",
    "av1/encoder/wedge_utils.c",
    "av1/encoder/var_based_part.c",
    "av1/encoder/av1_noise_estimate.c",
    "third_party/fastfeat/fast.c",
    "third_party/fastfeat/fast_9.c",
    "third_party/fastfeat/nonmax.c",
    "third_party/vector/vector.c",
    "av1/encoder/dwt.c",
];

const ARM_CORE: &[&str] = &[
    "aom_dsp/arm/aom_convolve_copy_neon.c",
    "aom_dsp/arm/aom_convolve8_neon.c",
    "aom_dsp/arm/aom_scaled_convolve8_neon.c",
    "aom_dsp/arm/loopfilter_neon.c",
    "aom_dsp/arm/intrapred_neon.c",
    "aom_dsp/arm/blend_a64_mask_neon.c",
    "aom_dsp/arm/highbd_blend_a64_hmask_neon.c",
    "aom_dsp/arm/highbd_blend_a64_mask_neon.c",
    "aom_dsp/arm/highbd_blend_a64_vmask_neon.c",
    "aom_dsp/arm/highbd_convolve8_neon.c",
    "aom_dsp/arm/highbd_intrapred_neon.c",
    "aom_dsp/arm/highbd_loopfilter_neon.c",
    "aom_dsp/flow_estimation/arm/disflow_neon.c",
    "aom_dsp/arm/avg_pred_neon.c",
    "aom_dsp/arm/fwd_txfm_neon.c",
    "aom_dsp/arm/sadxd_neon.c",
    "aom_dsp/arm/sad_neon.c",
    "aom_dsp/arm/masked_sad_neon.c",
    "aom_dsp/arm/subpel_variance_neon.c",
    "aom_dsp/arm/variance_neon.c",
    "aom_dsp/arm/hadamard_neon.c",
    "aom_dsp/arm/avg_neon.c",
    "aom_dsp/arm/obmc_variance_neon.c",
    "aom_dsp/arm/obmc_sad_neon.c",
    "aom_dsp/arm/sse_neon.c",
    "aom_dsp/arm/subtract_neon.c",
    "aom_dsp/arm/sum_squares_neon.c",
    "aom_dsp/arm/blk_sse_sum_neon.c",
    "aom_dsp/arm/highbd_avg_neon.c",
    "aom_dsp/arm/highbd_avg_pred_neon.c",
    "aom_dsp/arm/highbd_hadamard_neon.c",
    "aom_dsp/arm/highbd_masked_sad_neon.c",
    "aom_dsp/arm/highbd_obmc_sad_neon.c",
    "aom_dsp/arm/highbd_obmc_variance_neon.c",
    "aom_dsp/arm/highbd_quantize_neon.c",
    "aom_dsp/arm/highbd_sad_neon.c",
    "aom_dsp/arm/highbd_sadxd_neon.c",
    "aom_dsp/arm/highbd_sse_neon.c",
    "aom_dsp/arm/highbd_subpel_variance_neon.c",
    "aom_dsp/arm/highbd_variance_neon.c",
    "aom_ports/aarch64_cpudetect.c",
    "av1/common/arm/av1_convolve_horiz_rs_neon.c",
    "av1/common/arm/av1_convolve_scale_neon.c",
    "av1/common/arm/av1_inv_txfm_neon.c",
    "av1/common/arm/av1_txfm_neon.c",
    "av1/common/arm/blend_a64_hmask_neon.c",
    "av1/common/arm/blend_a64_vmask_neon.c",
    "av1/common/arm/cdef_block_neon.c",
    "av1/common/arm/cfl_neon.c",
    "av1/common/arm/compound_convolve_neon.c",
    "av1/common/arm/convolve_neon.c",
    "av1/common/arm/highbd_inv_txfm_neon.c",
    "av1/common/arm/reconinter_neon.c",
    "av1/common/arm/reconintra_neon.c",
    "av1/common/arm/resize_neon.c",
    "av1/common/arm/selfguided_neon.c",
    "av1/common/arm/warp_plane_neon.c",
    "av1/common/arm/wiener_convolve_neon.c",
    "av1/common/arm/highbd_compound_convolve_neon.c",
    "av1/common/arm/highbd_convolve_horiz_rs_neon.c",
    "av1/common/arm/highbd_convolve_neon.c",
    "av1/common/arm/highbd_convolve_scale_neon.c",
    "av1/common/arm/highbd_reconinter_neon.c",
    "av1/common/arm/highbd_reconintra_neon.c",
    "av1/common/arm/highbd_warp_plane_neon.c",
    "av1/common/arm/highbd_wiener_convolve_neon.c",
    "av1/encoder/arm/av1_error_neon.c",
    "av1/encoder/arm/av1_fwd_txfm2d_neon.c",
    "av1/encoder/arm/av1_k_means_neon.c",
    "av1/encoder/arm/cnn_neon.c",
    "av1/encoder/arm/encodetxb_neon.c",
    "av1/encoder/arm/highbd_fwd_txfm_neon.c",
    "av1/encoder/arm/hybrid_fwd_txfm_neon.c",
    "av1/encoder/arm/pickrst_neon.c",
    "av1/encoder/arm/quantize_neon.c",
    "av1/encoder/arm/rdopt_neon.c",
    "av1/encoder/arm/reconinter_enc_neon.c",
    "av1/encoder/arm/temporal_filter_neon.c",
    "av1/encoder/arm/wedge_utils_neon.c",
    "av1/encoder/arm/ml_neon.c",
    "av1/encoder/arm/av1_highbd_quantize_neon.c",
    "av1/encoder/arm/highbd_pickrst_neon.c",
    "av1/encoder/arm/highbd_rdopt_neon.c",
    "av1/encoder/arm/highbd_temporal_filter_neon.c",
];

const SSE2: &[&str] = &[
    "aom_dsp/x86/aom_convolve_copy_sse2.c",
    "aom_dsp/x86/intrapred_sse2.c",
    "aom_dsp/x86/loopfilter_sse2.c",
    "aom_dsp/x86/highbd_convolve_sse2.c",
    "aom_dsp/x86/highbd_intrapred_sse2.c",
    "aom_dsp/x86/highbd_loopfilter_sse2.c",
    "aom_dsp/x86/avg_intrin_sse2.c",
    "aom_dsp/x86/fft_sse2.c",
    "aom_dsp/x86/fwd_txfm_sse2.c",
    "aom_dsp/x86/quantize_sse2.c",
    "aom_dsp/x86/adaptive_quantize_sse2.c",
    "aom_dsp/x86/blk_sse_sum_sse2.c",
    "aom_dsp/x86/sum_squares_sse2.c",
    "aom_dsp/x86/variance_sse2.c",
    "aom_dsp/x86/highbd_adaptive_quantize_sse2.c",
    "aom_dsp/x86/highbd_quantize_intrin_sse2.c",
    "aom_dsp/x86/highbd_subtract_sse2.c",
    "aom_dsp/x86/highbd_variance_sse2.c",
    "av1/common/x86/cfl_sse2.c",
    "av1/common/x86/convolve_2d_sse2.c",
    "av1/common/x86/convolve_sse2.c",
    "av1/common/x86/jnt_convolve_sse2.c",
    "av1/common/x86/resize_sse2.c",
    "av1/common/x86/wiener_convolve_sse2.c",
    "av1/encoder/x86/av1_fwd_txfm_sse2.c",
    "av1/encoder/x86/av1_k_means_sse2.c",
    "av1/encoder/x86/av1_quantize_sse2.c",
    "av1/encoder/x86/encodetxb_sse2.c",
    "av1/encoder/x86/error_intrin_sse2.c",
    "av1/encoder/x86/reconinter_enc_sse2.c",
    "av1/encoder/x86/temporal_filter_sse2.c",
    "av1/encoder/x86/wedge_utils_sse2.c",
    "av1/encoder/x86/highbd_block_error_intrin_sse2.c",
    "av1/encoder/x86/highbd_temporal_filter_sse2.c",
];

const SSE3: &[&str] = &[
    "av1/encoder/x86/ml_sse3.c",
];

const SSSE3: &[&str] = &[
    "aom_dsp/x86/aom_subpixel_8t_intrin_ssse3.c",
    "aom_dsp/x86/intrapred_ssse3.c",
    "aom_dsp/x86/highbd_convolve_ssse3.c",
    "aom_dsp/x86/masked_sad_intrin_ssse3.c",
    "aom_dsp/x86/masked_variance_intrin_ssse3.c",
    "aom_dsp/x86/quantize_ssse3.c",
    "aom_dsp/x86/variance_impl_ssse3.c",
    "aom_dsp/x86/variance_ssse3.c",
    "av1/common/x86/av1_inv_txfm_ssse3.c",
    "av1/common/x86/cfl_ssse3.c",
    "av1/common/x86/jnt_convolve_ssse3.c",
    "av1/common/x86/resize_ssse3.c",
    "av1/common/x86/highbd_convolve_2d_ssse3.c",
    "av1/common/x86/highbd_wiener_convolve_ssse3.c",
    "av1/common/x86/reconinter_ssse3.c",
];

const SSE41: &[&str] = &[
    "aom_dsp/x86/blend_a64_hmask_sse4.c",
    "aom_dsp/x86/blend_a64_mask_sse4.c",
    "aom_dsp/x86/blend_a64_vmask_sse4.c",
    "aom_dsp/x86/intrapred_sse4.c",
    "aom_dsp/flow_estimation/x86/corner_match_sse4.c",
    "aom_dsp/flow_estimation/x86/disflow_sse4.c",
    "aom_dsp/x86/avg_intrin_sse4.c",
    "aom_dsp/x86/sse_sse4.c",
    "aom_dsp/x86/obmc_sad_sse4.c",
    "aom_dsp/x86/obmc_variance_sse4.c",
    "aom_dsp/x86/highbd_variance_sse4.c",
    "av1/common/x86/av1_convolve_horiz_rs_sse4.c",
    "av1/common/x86/av1_convolve_scale_sse4.c",
    "av1/common/x86/av1_txfm_sse4.c",
    "av1/common/x86/cdef_block_sse4.c",
    "av1/common/x86/filterintra_sse4.c",
    "av1/common/x86/highbd_inv_txfm_sse4.c",
    "av1/common/x86/intra_edge_sse4.c",
    "av1/common/x86/reconinter_sse4.c",
    "av1/common/x86/selfguided_sse4.c",
    "av1/common/x86/warp_plane_sse4.c",
    "av1/common/x86/highbd_convolve_2d_sse4.c",
    "av1/common/x86/highbd_jnt_convolve_sse4.c",
    "av1/common/x86/highbd_warp_plane_sse4.c",
    "av1/encoder/x86/av1_fwd_txfm1d_sse4.c",
    "av1/encoder/x86/av1_fwd_txfm2d_sse4.c",
    "av1/encoder/x86/encodetxb_sse4.c",
    "av1/encoder/x86/highbd_fwd_txfm_sse4.c",
    "av1/encoder/x86/rdopt_sse4.c",
    "av1/encoder/x86/pickrst_sse4.c",
    "av1/encoder/x86/av1_highbd_quantize_sse4.c",
];

const SSE42: &[&str] = &[
    "av1/encoder/x86/hash_sse42.c",
];

const AVX: &[&str] = &[
    "aom_dsp/x86/aom_quantize_avx.c",
];

const AVX2: &[&str] = &[
    "aom_dsp/x86/aom_convolve_copy_avx2.c",
    "aom_dsp/x86/aom_subpixel_8t_intrin_avx2.c",
    "aom_dsp/x86/intrapred_avx2.c",
    "aom_dsp/x86/loopfilter_avx2.c",
    "aom_dsp/x86/blend_a64_mask_avx2.c",
    "aom_dsp/x86/highbd_convolve_avx2.c",
    "aom_dsp/x86/highbd_loopfilter_avx2.c",
    "aom_dsp/flow_estimation/x86/corner_match_avx2.c",
    "aom_dsp/flow_estimation/x86/disflow_avx2.c",
    "aom_dsp/x86/avg_intrin_avx2.c",
    "aom_dsp/x86/fft_avx2.c",
    "aom_dsp/x86/masked_sad_intrin_avx2.c",
    "aom_dsp/x86/subtract_avx2.c",
    "aom_dsp/x86/adaptive_quantize_avx2.c",
    "aom_dsp/x86/quantize_avx2.c",
    "aom_dsp/x86/sad4d_avx2.c",
    "aom_dsp/x86/sad_avx2.c",
    "aom_dsp/x86/sad_impl_avx2.c",
    "aom_dsp/x86/variance_avx2.c",
    "aom_dsp/x86/sse_avx2.c",
    "aom_dsp/x86/variance_impl_avx2.c",
    "aom_dsp/x86/obmc_sad_avx2.c",
    "aom_dsp/x86/obmc_variance_avx2.c",
    "aom_dsp/x86/blk_sse_sum_avx2.c",
    "aom_dsp/x86/sum_squares_avx2.c",
    "aom_dsp/x86/highbd_adaptive_quantize_avx2.c",
    "aom_dsp/x86/highbd_quantize_intrin_avx2.c",
    "aom_dsp/x86/highbd_sad_avx2.c",
    "aom_dsp/x86/highbd_variance_avx2.c",
    "av1/common/x86/av1_inv_txfm_avx2.c",
    "av1/common/x86/cdef_block_avx2.c",
    "av1/common/x86/cfl_avx2.c",
    "av1/common/x86/convolve_2d_avx2.c",
    "av1/common/x86/convolve_avx2.c",
    "av1/common/x86/highbd_inv_txfm_avx2.c",
    "av1/common/x86/jnt_convolve_avx2.c",
    "av1/common/x86/reconinter_avx2.c",
    "av1/common/x86/resize_avx2.c",
    "av1/common/x86/selfguided_avx2.c",
    "av1/common/x86/warp_plane_avx2.c",
    "av1/common/x86/wiener_convolve_avx2.c",
    "av1/common/x86/highbd_convolve_2d_avx2.c",
    "av1/common/x86/highbd_jnt_convolve_avx2.c",
    "av1/common/x86/highbd_wiener_convolve_avx2.c",
    "av1/common/x86/highbd_warp_affine_avx2.c",
    "av1/encoder/x86/av1_quantize_avx2.c",
    "av1/encoder/x86/error_intrin_avx2.c",
    "av1/encoder/x86/av1_fwd_txfm2d_avx2.c",
    "av1/encoder/x86/highbd_fwd_txfm_avx2.c",
    "av1/encoder/x86/wedge_utils_avx2.c",
    "av1/encoder/x86/encodetxb_avx2.c",
    "av1/encoder/x86/rdopt_avx2.c",
    "av1/encoder/x86/av1_k_means_avx2.c",
    "av1/encoder/x86/temporal_filter_avx2.c",
    "av1/encoder/x86/pickrst_avx2.c",
    "av1/encoder/x86/cnn_avx2.c",
    "av1/encoder/x86/ml_avx2.c",
    "av1/encoder/x86/av1_highbd_quantize_avx2.c",
    "av1/encoder/x86/highbd_block_error_intrin_avx2.c",
    "av1/encoder/x86/highbd_temporal_filter_avx2.c",
];

const ASM: &[&str] = &[
    "aom_dsp/x86/intrapred_asm_sse2.asm",
    "aom_dsp/x86/aom_high_subpixel_8t_sse2.asm",
    "aom_dsp/x86/aom_high_subpixel_bilinear_sse2.asm",
    "aom_dsp/x86/highbd_intrapred_asm_sse2.asm",
    "aom_dsp/x86/sad4d_sse2.asm",
    "aom_dsp/x86/sad_sse2.asm",
    "aom_dsp/x86/subtract_sse2.asm",
    "aom_dsp/x86/highbd_sad4d_sse2.asm",
    "aom_dsp/x86/highbd_sad_sse2.asm",
    "aom_dsp/x86/highbd_subpel_variance_impl_sse2.asm",
    "aom_dsp/x86/highbd_variance_impl_sse2.asm",
    "aom_dsp/x86/ssim_sse2_x86_64.asm",
    "aom_dsp/x86/aom_subpixel_8t_ssse3.asm",
    "aom_dsp/x86/aom_subpixel_bilinear_ssse3.asm",
    "aom_dsp/x86/subpel_variance_ssse3.asm",
    "aom_dsp/x86/fwd_txfm_ssse3_x86_64.asm",
    "aom_dsp/x86/quantize_ssse3_x86_64.asm",
    "av1/encoder/x86/dct_sse2.asm",
    "av1/encoder/x86/error_sse2.asm",
    "av1/encoder/x86/av1_quantize_ssse3_x86_64.asm",
];

const CRC32: &[&str] = &[
    "av1/encoder/arm/hash_arm_crc32.c",
];

const DOTPROD: &[&str] = &[
    "aom_dsp/arm/aom_convolve8_neon_dotprod.c",
    "aom_dsp/arm/aom_scaled_convolve8_neon_dotprod.c",
    "aom_dsp/arm/sad_neon_dotprod.c",
    "aom_dsp/arm/sadxd_neon_dotprod.c",
    "aom_dsp/arm/sse_neon_dotprod.c",
    "aom_dsp/arm/sum_squares_neon_dotprod.c",
    "aom_dsp/arm/variance_neon_dotprod.c",
    "aom_dsp/arm/highbd_variance_neon_dotprod.c",
    "av1/common/arm/av1_convolve_scale_neon_dotprod.c",
    "av1/common/arm/compound_convolve_neon_dotprod.c",
    "av1/common/arm/convolve_neon_dotprod.c",
    "av1/common/arm/resize_neon_dotprod.c",
    "av1/encoder/arm/temporal_filter_neon_dotprod.c",
];

const I8MM: &[&str] = &[
    "aom_dsp/arm/aom_convolve8_neon_i8mm.c",
    "aom_dsp/arm/aom_scaled_convolve8_neon_i8mm.c",
    "av1/common/arm/av1_convolve_scale_neon_i8mm.c",
    "av1/common/arm/compound_convolve_neon_i8mm.c",
    "av1/common/arm/convolve_neon_i8mm.c",
    "av1/common/arm/resize_neon_i8mm.c",
    "av1/common/arm/warp_plane_neon_i8mm.c",
];

const SVE: &[&str] = &[
    "aom_dsp/arm/highbd_convolve8_sve.c",
    "aom_dsp/flow_estimation/arm/disflow_sve.c",
    "aom_dsp/arm/avg_sve.c",
    "aom_dsp/arm/blk_sse_sum_sve.c",
    "aom_dsp/arm/sum_squares_sve.c",
    "aom_dsp/arm/highbd_sse_sve.c",
    "aom_dsp/arm/highbd_variance_sve.c",
    "av1/common/arm/highbd_warp_plane_sve.c",
    "av1/common/arm/warp_plane_sve.c",
    "av1/encoder/arm/av1_error_sve.c",
    "av1/encoder/arm/pickrst_sve.c",
    "av1/encoder/arm/wedge_utils_sve.c",
    "av1/encoder/arm/highbd_pickrst_sve.c",
];

const SVE2: &[&str] = &[
    "av1/common/arm/convolve_sve2.c",
    "av1/common/arm/highbd_compound_convolve_sve2.c",
    "av1/common/arm/highbd_convolve_sve2.c",
];
