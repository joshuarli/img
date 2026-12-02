# WebP measurements

The current campaign baseline and measurement protocol are in the [roadmap](roadmap.md#campaign-native-webp-competitiveness). Detailed matched-score captures and reproduction context are in [BENCHMARKS](../BENCHMARKS.md). Measurements below describe the configurations tested, not a claim of current parity.

## Production scoreboard

These are the retained production results, not a benchmark rerun for
stabilization. The [capture and replay commands](../BENCHMARKS.md#running-benchmarks)
include corpus preparation, output-hash verification, and independent scoring.
The [raw x86-64 campaign records](../benchmarks/results/codecs/webp/)
contain the paired timings, bytes, and verification data. The earlier
holdout capture retains the historical 75/80 observations; see the
published tables below for the ICC audit and tie reclassification.

| Workload | Production result | Detailed evidence |
| --- | --- | --- |
| x86-64 in-process coffee encode, methods 4/5/6 | Identical bytes; median wall 1.021×/1.015×/1.013× upstream across 15 alternating pairs per method | [Encoder profiles and paired results](#linux-x86-64-encode-and-vp8-decode-profiles) |
| Direct lossy / exact lossless | 26/26 qualifying lossy cells and 39/39 lossless cells matched cwebp bytes; 52 lossy grid cells unqualified | [Direct lossy](#development-direct-lossy-at-verified-floors), [lossless and CLI](#current-master-development-reruns) |
| Packed decode / complete CLI | 26/26 decode fixtures matched dwebp samples; equivalent CLI settings matched bytes on all 13 originals. Wall parity is not uniform; decode RSS remains unqualified. | [Per-image CLI and decode evidence](#current-master-development-reruns) |
| Search speed, named and reserved VP8 | Named coffee and grass passed; reserved holdout: 50/50 at each of 78 and 86 | [Per-image holdout evidence](#reserved-x86-64-webp-holdout) |
| Search compression, named and reserved VP8 | Named coffee and grass passed both floors. Reserved holdout: 70: 32 reduction passes + 8 qualifying ties; 75: 30 reduction passes + 9 qualifying ties. 21 target misses, no byte, wall or fidelity regressions. | [Per-image compression classifications](#compression-qualification-at-floors-70-and-75) |

Freeze the acceptance definitions: compare median of interleaved, load-gated
wall ratios at the same workload boundary and count output-file bytes. Both
winners must meet the exact requested floor in ICC-preserving independent
SSIMULACRA2; do not round or add a tolerance. A speed pass is ≤0.80× wall
without a byte increase. A compression pass is ≤0.98× bytes or a verified
tie, with ≤1.00× wall. Equal bytes are not a qualifying tie if retained evidence
shows a smaller passing candidate.

Report bytes separately from target passes and wall or fidelity misses:

| Compression matrix | Smaller | Equal | Larger | Wall misses | Fidelity misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Development, 70 | 18 | 0 | 8 | 2 | 0 |
| Development, 75 | 18 | 1 | 7 | 2 | 1 |
| Holdout, 70 | 42 | 8 | 0 | 0 | 0 |
| Holdout, 75 | 37 | 13 | 0 | 0 | 0 |

Wall and fidelity misses can overlap the byte categories. The higher
compression pass count after moving floors and counting ties is an
accounting change, not another encoder improvement.

## Linux x86-64 production qualification

Production baseline `16def0fd6961`, on an Ubuntu 22.04.5 KVM guest with
four visible Intel Xeon cores. Both sides use libwebp 1.6.0 with encoder
threading enabled. The scored comparison uses img Fast with one job and
the isolated reference's default threading, with its method 4 quality
grid and exact lossless levels 1, 6 and 9. Both sides publish to a new
file. The pinned coffee and grass VP8 inputs contain 31,288 and 82,802
bytes, respectively. Use the [scored optimize runner](../BENCHMARKS.md#running-benchmarks)
at the named floors below, with an untimed external cwebp capture to
check the output hashes. Every retained output matched its capture and
passed independent `ssimulacra2` scoring after `dwebp` decoding.

Five alternating pairs per case passed `perf-gate-ready` before and
`perf-gate-ready -1` after each pair, without build overlap. Wall and
RSS columns are medians per tool; ratio spread is the range of the five
paired wall ratios. Bytes and decoded scores are img / reference.

| Workload | Floor | Wall ms | Wall ratio [range] | Bytes | Decoded score | Peak RSS MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Coffee speed | 78 | 454.4 / 2,828.1 | 0.163 [0.158, 0.192] | 29,688 / 30,002 | 78.394 / 78.843 | 22.4 / 65.7 |
| Grass speed | 86 | 618.9 / 4,604.0 | 0.134 [0.123, 0.138] | 81,926 / 81,926 | 86.278 / 86.278 | 23.9 / 62.9 |
| Coffee compression | 75 | 456.4 / 2,805.3 | 0.162 [0.158, 0.178] | 28,590 / 30,002 | 75.665 / 78.843 | 22.4 / 65.9 |
| Grass compression | 80 | 628.1 / 4,641.8 | 0.135 [0.125, 0.142] | 72,822 / 81,926 | 81.001 / 86.278 | 23.8 / 62.9 |

The speed limit is 0.80× wall with no byte increase; the historical
compression limit was 0.98× bytes with no wall increase. All four named cases meet
their respective limits. This measures the search policy, not a
different encoder core. During setup the gate refused loads from 5.39
to 9.39 on four cores, over the 0.7-per-core ceiling. A sampled
`vmstat` interval also showed 9% steal, but a gate refusal does not
identify its cause. No refused or overlapping pair contributed timing.

### Encoder adoption

At quality 75 on coffee RGB, the production `StillImage::encode` path,
direct C libwebp, and external cwebp returned identical payloads at
methods 4, 5 and 6. Each side timed nine encodes in process from the
same samples, excluding startup, input decoding and file output.
Fifteen alternating process pairs per method passed both load gates
without build overlap. The ratio for a pair is img's median encode
time divided by libwebp's median encode time.

| Method | Identical bytes | Median wall ratio | Pair range | Pairs ≤1.05× |
| ---: | ---: | ---: | ---: | ---: |
| 4 | 31,288 | 1.024 | 0.951–1.261 | 12/15 |
| 5 | 30,018 | 1.028 | 0.715–1.954 | 8/15 |
| 6 | 29,372 | 1.080 | 0.879–1.595 | 6/15 |

The method 4 median is below the limit despite outliers. Method 5
does not establish parity with this spread, and method 6 exceeds the
limit on the observed median. The data do not establish a production
overhead or qualify adoption across all three methods.

### Development CLI and decode comparisons

The same guest ran all 13 development originals listed below. The CLI
comparison is file-to-file conversion at quality 75 and method 4 with
encoder threading enabled (`img convert --effort fast` vs
`cwebp -m 4 -q 75 -alpha_q 100 -mt -metadata all -exact`). It includes img's
durable publication step; it does not isolate encoding or match a decoded
score floor. Each row retained five alternating pairs. Decode used the
prepared VP8 and VP8L inputs from those originals, production
`examples/webp-decode.rs` and `dwebp -mt -pam`. Each fixture retained
nine alternating pairs. All 26 decode fixtures produced identical RGBA8
samples, including alpha. Both load gates passed, there was no build
overlap, and timed outputs matched their respective preflight hashes.

Wall columns are median paired ratios (img / reference). For CLI outputs
that differed, bytes are img / cwebp. The timed cwebp command used
`-exact` while img disables it for lossy encoding. On the three alpha
inputs with differing bytes, removing `-exact` reproduced img's timed
output hash in all three untimed checks. The three CLI wall ratios are
not like-for-like; see the [matching-settings reruns](#current-master-development-reruns).

| Original | CLI bytes | CLI wall | VP8 decode wall | VP8L decode wall |
| --- | ---: | ---: | ---: | ---: |
| coffee.png | identical | 0.975× | 2.129× | 1.049× |
| grass.png | identical | 0.921× | 1.842× | 0.995× |
| camera.png | identical | 1.030× | 2.096× | 1.085× |
| chelsea.png | identical | 1.057× | 1.764× | 1.078× |
| mm-logo-alpha.png | 42,826 / 67,296 | 0.857× | 1.800× | 0.701× |
| photopea-ui.png | identical | 0.848× | 1.997× | 1.076× |
| large.png | identical | 1.043× | 2.238× | 1.504× |
| photo-01.jpg | identical | 1.129× | 2.830× | 1.121× |
| texture-18.png | identical | 1.096× | 1.447× | 1.014× |
| ui-text-10.png | identical | 2.268× | 1.202× | 1.124× |
| ui-text-21.png | identical | 1.262× | 1.544× | 1.130× |
| synthetic-04.png | 20,282 / 20,220 | 1.155× | 1.541× | 0.973× |
| synthetic-12.png | 13,444 / 13,526 | 1.121× | 1.555× | 1.009× |

VP8 was slower on every fixture by median wall at the packed-PAM
boundary. This is not a decoder-only profile: img calls the production
Rust decoder and expands opaque RGB to RGBA when writing PAM, whereas
dwebp uses the threaded native decoder. The measurement does not
attribute the gap to either operation. The decode RSS capture gave
the same 112 MiB on both executables across successive fixtures,
including the 48×48 UI input, after a large fixture. Do not use it
to establish decode memory parity; an independently launched RSS
measurement is still needed.

### Development direct lossy at verified floors

The 13 WebP development originals were normalized once to 8-bit RGB or
RGBA PNG, without resizing. For each original and method, cwebp 1.6.0
encoded qualities 0 through 100 in steps of five. The smallest output
whose independently decoded SSIMULACRA2 score met each floor set the
quality for both img and cwebp. Method 4 uses img Fast; method 6 uses
Best. Both encoders used codec threading and alpha quality 100 where
applicable. The cwebp lossy comparison omitted `-exact` to match img.
This is a finite grid, not a claim that every intermediate quality was
exhausted.

Five alternating pairs per timed cell passed both load gates without
build overlap. Timings include PNG decoding and file publication;
the grid search and independent `dwebp` plus `ssimulacra2` verification
are outside the timed interval. All 26 timed cells produced identical
bytes with both tools and met the floor. The other 52 did not reach
the floor in the reference grid, so they have no like-for-like timing.

These direct results use the `dbdea6e` binary. The production diff
through `a9a4bbd` adds the VP8 frame decoder and its dispatch only. These
CLI cases decode PNG, not WebP, and use the same WebP quality encoder,
publication path and codec dependencies on both revisions. No timed
sample or score verification uses img's WebP decoder.

Cells give quality, identical bytes, independent score and median
paired img/cwebp wall ratio. A dash means the reference grid missed
the floor.

| Original | m4 · 80 | m4 · 90 | m4 · 95 | m6 · 80 | m6 · 90 | m6 · 95 |
| --- | --- | --- | --- | --- | --- | --- |
| coffee.png | 90, 62,814, 82.48, 0.991× | — | — | 90, 60,088, 82.36, 1.005× | — | — |
| grass.png | 60, 71,352, 80.04, 1.024× | 90, 123,212, 92.33, 1.029× | 100, 176,330, 95.75, 1.024× | 65, 71,974, 81.00, 1.015× | 90, 122,768, 92.38, 1.007× | 100, 175,918, 95.73, 1.315× |
| camera.png | 85, 37,290, 82.14, 1.015× | 100, 88,118, 91.00, 1.029× | — | 85, 35,772, 81.89, 1.003× | 100, 85,150, 90.73, 1.007× | — |
| chelsea.png | 85, 24,314, 81.92, 1.034× | 95, 47,140, 90.25, 1.033× | — | 85, 23,300, 81.59, 1.037× | 95, 45,744, 90.24, 0.997× | — |
| mm-logo-alpha.png | 30, 41,184, 84.12, 1.020× | — | — | 30, 39,016, 84.11, 1.016× | — | — |
| photopea-ui.png | 80, 20,528, 81.94, 0.904× | — | — | 80, 20,176, 81.40, 0.896× | — | — |
| large.png | 85, 17,216, 80.31, 0.978× | — | — | 85, 17,216, 80.31, 0.984× | — | — |
| photo-01.jpg | 95, 1,560,004, 85.05, 0.949× | — | — | 95, 1,396,278, 84.66, 0.983× | — | — |
| texture-18.png | — | — | — | — | — | — |
| ui-text-10.png | — | — | — | — | — | — |
| ui-text-21.png | 75, 6,092, 81.91, 1.203× | — | — | 70, 5,766, 80.81, 1.121× | — | — |
| synthetic-04.png | — | — | — | — | — | — |
| synthetic-12.png | — | — | — | — | — | — |

The three paired medians above 1.05× were grass method 6 at floor 95
(0.701–1.385× across pairs) and UI text 21 at floor 80, methods 4
(1.194–1.628×) and 6 (1.109–1.150×). These are whole-command ratios
and do not establish encoder-core regressions. Child peak RSS on this
run was not isolated from the benchmark parent's pre-exec high-water
mark, so it is not a per-tool memory comparison.

Nine new gated, alternating pairs per boundary on `a9a4bbd` tested those
three cells with the same PNG samples and settings. All timed outputs
matched the original hashes.

| Original, method, floor | New file wall ratio [range] | Stdout wall ratio [range] |
| --- | ---: | ---: |
| grass.png, 6, 95 | 1.002× [0.748, 1.033] | 0.997× [0.928, 1.102] |
| ui-text-21.png, 4, 80 | 1.225× [1.052, 1.339] | 1.128× [1.089, 1.603] |
| ui-text-21.png, 6, 80 | 1.178× [1.069, 1.211] | 1.081× [0.911, 1.107] |

Grass did not reproduce the original miss. For UI text 21, moving to
stdout narrowed but did not erase the wall gap. Separate syscall traces
showed img syncing the file and directory and publishing with an
exclusive rename; cwebp did none of those operations. That is a
deliberate durability difference, not an encoder cost. Callgrind at
the stdout boundary counted 64.74 vs 66.07 million instructions at
method 4 and 105.86 vs 107.19 million at method 6, with identical
outputs. Those totals do not support excess instruction work on this
CLI input. The residual stdout wall gap, particularly at method 4,
was not isolated to startup, PNG decoding, or encoding. It remains a
whole-command miss, not evidence for a codec fix.

### Development full scored search

On master `a9a4bbd`, img Fast and the pinned libwebp 1.6.0 in-process
reference optimized all 26 prepared VP8 and VP8L sources at floors 80,
90 and 95. The reference searched method 4 qualities 0/25/50/75/95/100
and exact lossless levels 1/6/9, and could retain the input unchanged.
Its selected output matched the external cwebp search by SHA-256 in all
78 cells. All timed outputs matched preflight hashes and both tools met
every floor under independent `dwebp` and `ssimulacra2` verification.
Rechecking the six scored Chelsea VP8/VP8L cells with the embedded ICC
profile restored left all scores unchanged. The four retained Chelsea
direct lossy winners also kept their scores at the published precision.

All 78 cells retained five alternating pairs with both load gates passing.
The runner discarded five build-overlap attempts and one attempt where
the host became busy. Median paired wall ranged from 0.038× to 1.326×.
Five cells had higher wall medians, all on the logo with alpha; 30 had
larger outputs, including three of those five. In 46 cells img was no
slower and no larger. These are observed paired medians, not significance
claims; where the range crosses 1.0, the pairs disagree on wall ordering.

Cells give bytes and independently decoded scores (img/reference),
then median paired wall ratio [range] and disposition. A score of 100
does not by itself imply a size reduction; either tool can keep the source.

| Original | Prepared source | 80 | 90 | 95 |
| --- | --- | --- | --- | --- |
| coffee.png | coffee-vp8.webp | 30,920/31,288 (0.988×), 80.303/100.000, 0.134× wall [0.078, 0.171]; within | 31,288/31,288 (1.000×), 100.000/100.000, 0.151× wall [0.141, 0.157]; within | 31,288/31,288 (1.000×), 100.000/100.000, 0.149× wall [0.140, 0.150]; within |
| coffee.png | coffee-vp8l.webp | 53,672/87,442 (0.614×), 80.731/86.499, 0.151× wall [0.128, 0.157]; within | 339,206/336,030 (1.009×), 100.000/100.000, 0.161× wall [0.160, 0.166]; size regression | 339,206/336,030 (1.009×), 100.000/100.000, 0.161× wall [0.160, 0.162]; size regression |
| grass.png | grass-vp8.webp | 72,822/81,926 (0.889×), 81.001/86.278, 0.122× wall [0.119, 0.125]; within | 82,802/82,802 (1.000×), 100.000/100.000, 0.116× wall [0.091, 0.125]; within | 82,802/82,802 (1.000×), 100.000/100.000, 0.129× wall [0.116, 0.131]; within |
| grass.png | grass-vp8l.webp | 71,352/82,802 (0.862×), 80.036/84.195, 0.148× wall [0.146, 0.158]; within | 114,330/146,582 (0.780×), 91.134/94.420, 0.153× wall [0.106, 0.201]; within | 155,406/176,330 (0.881×), 95.093/95.747, 0.159× wall [0.159, 0.160]; within |
| camera.png | camera-vp8.webp | 25,022/25,320 (0.988×), 81.758/100.000, 0.161× wall [0.144, 0.165]; within | 25,320/25,320 (1.000×), 100.000/100.000, 0.163× wall [0.160, 0.167]; within | 25,320/25,320 (1.000×), 100.000/100.000, 0.162× wall [0.158, 0.278]; within |
| camera.png | camera-vp8l.webp | 37,290/64,648 (0.577×), 82.136/89.230, 0.149× wall [0.139, 0.155]; within | 77,884/88,118 (0.884×), 90.527/91.002, 0.158× wall [0.152, 0.168]; within | 126,758/123,720 (1.025×), 100.000/100.000, 0.149× wall [0.148, 0.150]; size regression |
| chelsea.png | chelsea-vp8.webp | 19,992/19,992 (1.000×), 100.000/100.000, 0.106× wall [0.104, 0.107]; within | 19,992/19,992 (1.000×), 100.000/100.000, 0.107× wall [0.106, 0.107]; within | 19,992/19,992 (1.000×), 100.000/100.000, 0.106× wall [0.101, 0.107]; within |
| chelsea.png | chelsea-vp8l.webp | 27,534/50,250 (0.548×), 82.101/90.006, 0.081× wall [0.065, 0.089]; within | 53,680/64,648 (0.830×), 90.570/91.468, 0.083× wall [0.082, 0.086]; within | 159,906/159,700 (1.001×), 100.000/100.000, 0.084× wall [0.074, 0.086]; size regression |
| mm-logo-alpha.png | mm-logo-alpha-vp8.webp | 43,170/63,492 (0.680×), 81.853/84.998, 1.023× wall [1.005, 1.138]; wall regression | 66,202/67,296 (0.984×), 90.585/100.000, 1.055× wall [0.937, 1.099]; wall regression | 67,296/67,296 (1.000×), 100.000/100.000, 0.980× wall [0.760, 1.009]; within |
| mm-logo-alpha.png | mm-logo-alpha-vp8l.webp | 24,624/23,696 (1.039×), 100.000/100.000, 1.326× wall [1.242, 1.748]; wall and size regression | 24,624/23,696 (1.039×), 100.000/100.000, 1.299× wall [1.232, 1.330]; wall and size regression | 24,624/23,696 (1.039×), 100.000/100.000, 1.292× wall [0.954, 1.322]; wall and size regression |
| photopea-ui.png | photopea-ui-vp8.webp | 16,530/16,530 (1.000×), 80.400/80.400, 0.726× wall [0.704, 0.742]; within | 18,486/18,486 (1.000×), 100.000/100.000, 0.775× wall [0.703, 1.494]; within | 18,486/18,486 (1.000×), 100.000/100.000, 0.714× wall [0.703, 0.741]; within |
| photopea-ui.png | photopea-ui-vp8l.webp | 18,108/18,302 (0.989×), 80.530/80.744, 0.806× wall [0.714, 2.455]; within | 30,052/28,792 (1.044×), 100.000/100.000, 0.787× wall [0.629, 0.850]; size regression | 30,052/28,792 (1.044×), 100.000/100.000, 0.780× wall [0.765, 0.794]; size regression |
| large.png | large-vp8.webp | 9,912/10,362 (0.957×), 83.073/87.621, 0.338× wall [0.310, 0.357]; within | 10,554/10,554 (1.000×), 100.000/100.000, 0.321× wall [0.261, 0.335]; within | 10,554/10,554 (1.000×), 100.000/100.000, 0.328× wall [0.322, 0.337]; within |
| large.png | large-vp8l.webp | 6,124/4,668 (1.312×), 100.000/100.000, 0.422× wall [0.397, 0.455]; size regression | 6,124/4,668 (1.312×), 100.000/100.000, 0.423× wall [0.392, 0.430]; size regression | 6,124/4,668 (1.312×), 100.000/100.000, 0.428× wall [0.410, 0.437]; size regression |
| photo-01.jpg | photo-01-vp8.webp | 334,042/334,042 (1.000×), 100.000/100.000, 0.323× wall [0.321, 0.341]; within | 334,042/334,042 (1.000×), 100.000/100.000, 0.366× wall [0.344, 0.401]; within | 334,042/334,042 (1.000×), 100.000/100.000, 0.342× wall [0.338, 0.361]; within |
| photo-01.jpg | photo-01-vp8l.webp | 1,069,336/1,583,592 (0.675×), 82.443/84.986, 0.308× wall [0.287, 0.316]; within | 6,871,012/6,868,670 (1.000×), 100.000/100.000, 0.326× wall [0.287, 0.335]; size regression | 6,871,012/6,868,670 (1.000×), 100.000/100.000, 0.332× wall [0.321, 0.347]; size regression |
| texture-18.png | texture-18-vp8.webp | 65,720/65,720 (1.000×), 100.000/100.000, 0.055× wall [0.053, 0.056]; within | 65,720/65,720 (1.000×), 100.000/100.000, 0.058× wall [0.054, 0.068]; within | 65,720/65,720 (1.000×), 100.000/100.000, 0.056× wall [0.053, 0.056]; within |
| texture-18.png | texture-18-vp8l.webp | 195,204/193,158 (1.011×), 100.000/100.000, 0.039× wall [0.038, 0.059]; size regression | 195,204/193,158 (1.011×), 100.000/100.000, 0.040× wall [0.039, 0.042]; size regression | 195,204/193,158 (1.011×), 100.000/100.000, 0.038× wall [0.032, 0.040]; size regression |
| ui-text-10.png | ui-text-10-vp8.webp | 920/920 (1.000×), 100.000/100.000, 0.160× wall [0.120, 0.365]; within | 920/920 (1.000×), 100.000/100.000, 0.139× wall [0.130, 0.188]; within | 920/920 (1.000×), 100.000/100.000, 0.182× wall [0.132, 0.192]; within |
| ui-text-10.png | ui-text-10-vp8l.webp | 192/188 (1.021×), 100.000/100.000, 0.712× wall [0.639, 1.339]; size regression | 192/188 (1.021×), 100.000/100.000, 0.746× wall [0.684, 1.298]; size regression | 192/188 (1.021×), 100.000/100.000, 0.731× wall [0.340, 1.689]; size regression |
| ui-text-21.png | ui-text-21-vp8.webp | 6,024/6,024 (1.000×), 87.841/87.841, 0.162× wall [0.118, 0.185]; within | 6,092/6,092 (1.000×), 100.000/100.000, 0.173× wall [0.159, 0.177]; within | 6,092/6,092 (1.000×), 100.000/100.000, 0.177× wall [0.160, 0.179]; within |
| ui-text-21.png | ui-text-21-vp8l.webp | 532/530 (1.004×), 100.000/100.000, 0.270× wall [0.210, 0.273]; size regression | 532/530 (1.004×), 100.000/100.000, 0.270× wall [0.250, 0.274]; size regression | 532/530 (1.004×), 100.000/100.000, 0.278× wall [0.273, 0.293]; size regression |
| synthetic-04.png | synthetic-04-vp8.webp | 20,220/19,826 (1.020×), 100.000/82.346, 0.054× wall [0.043, 0.076]; size regression | 20,220/20,220 (1.000×), 100.000/100.000, 0.067× wall [0.053, 0.080]; within | 20,220/20,220 (1.000×), 100.000/100.000, 0.054× wall [0.049, 0.064]; within |
| synthetic-04.png | synthetic-04-vp8l.webp | 4,576/4,308 (1.062×), 100.000/100.000, 0.109× wall [0.106, 0.142]; size regression | 4,576/4,308 (1.062×), 100.000/100.000, 0.118× wall [0.096, 0.136]; size regression | 4,576/4,308 (1.062×), 100.000/100.000, 0.121× wall [0.111, 0.159]; size regression |
| synthetic-12.png | synthetic-12-vp8.webp | 13,128/13,206 (0.994×), 83.434/84.684, 0.051× wall [0.049, 0.075]; within | 13,526/13,526 (1.000×), 100.000/100.000, 0.051× wall [0.048, 0.056]; within | 13,526/13,526 (1.000×), 100.000/100.000, 0.049× wall [0.046, 0.063]; within |
| synthetic-12.png | synthetic-12-vp8l.webp | 2,872/2,762 (1.040×), 100.000/100.000, 0.117× wall [0.082, 0.157]; size regression | 2,872/2,762 (1.040×), 100.000/100.000, 0.131× wall [0.113, 0.176]; size regression | 2,872/2,762 (1.040×), 100.000/100.000, 0.112× wall [0.095, 0.157]; size regression |

### Development scored-search regressions

Untimed candidate traces reproduced the measured img hashes and
identified each reference winner. In 29 of the 30 larger-output cells,
all from VP8L inputs, the reference won with exact lossless level 9.
Fast search budgets one lossless attempt, rather than comparing exact
levels 1, 6 and 9, and may use a cheaper probe. This explains why exact
winners can differ in size even though direct lossless encodes match
at each matched level. Testing level 9 everywhere would change Fast's
work budget; these are size losses for that policy, not mismatched
lossless encoding at a given level.

The remaining size miss was `synthetic-04-vp8.webp` at floor 80.
At quality 75 external cwebp without `-exact` matched the size and
internal score of img's candidate (19,902 bytes, 79.729); with `-exact`
it produced 19,826 bytes at internal score 80.236. Independent scores
were 81.478 and 82.346. Img held to its internal floor, rejected the
first candidate (and found no smaller passing candidate), and kept the
20,220-byte source. The reference retained the second candidate.
This isolates an encoder setting and a threshold crossing, not a
missing grid point. It does not establish that changing the lossy
default helps across alpha inputs: for the VP8 logo, `-exact` made all
six grid outputs larger, and img delivered fewer bytes at both slower
floors.

The five slower cells all use the alpha logo. On its VP8 input, img
uses three additional midpoint candidates and returns smaller outputs
at both slower floors (43,170 vs 63,492 bytes at 80; 66,202 vs the
67,296-byte identity at 90). On the VP8L input, all six reference
lossy grid outputs exceed the source size, so the reference never
decodes or scores them. Img instead decodes and scores six grid and
three refinement candidates, all larger than the source, before
selecting its 24,624-byte lossless result; the reference chooses
23,696 bytes at level 9. The same exact-alpha and two-background
metric applies to both tools when they score a lossy candidate, but
the work differs: img uses scores even for oversized grid outputs
to select the next quality. Skipping those scores outright would
change refinement and could lose smaller passing results. This is
a search-policy cost, not a different alpha fidelity requirement.

### Current-master development reruns

All runs below used `a9a4bbd` on the same four-core guest. Ratios are
medians of alternating pairs, with min–max pair ranges. Both load gates
passed, no build overlapped, and timed output hashes matched preflight.

The four named scored cases retained five pairs each and reproduced the
baseline output bytes and decoded scores. All four still meet their
respective speed or compression targets.

| Original | Floor | Bytes | Decoded score | Wall ratio [range] |
| --- | ---: | ---: | ---: | ---: |
| coffee.png | 75 | 28,590 / 30,002 | 75.665 / 78.843 | 0.146× [0.126, 0.178] |
| coffee.png | 78 | 29,688 / 30,002 | 78.394 / 78.843 | 0.147× [0.137, 0.148] |
| grass.png | 80 | 72,822 / 81,926 | 81.001 / 86.278 | 0.121× [0.116, 0.123] |
| grass.png | 86 | 81,926 / 81,926 | 86.278 / 86.278 | 0.121× [0.096, 0.130] |

The three alpha CLI conversions were rerun with matching lossy settings
(no `-exact`), method 4, quality 75, and five pairs each. All three were
byte-identical; wall includes file publication.

| Original | Identical bytes | Wall ratio [range] |
| --- | ---: | ---: |
| mm-logo-alpha.png | 42,826 | 0.780× [0.764, 1.046] |
| synthetic-04.png | 20,282 | 1.152× [1.100, 1.474] |
| synthetic-12.png | 13,444 | 1.114× [0.812, 1.357] |

All 26 packed-PAM decode comparisons matched RGBA8 samples against
`dwebp 1.6.0 -mt -pam`, with nine pairs per fixture. Alpha-bearing
inputs remain on image-webp, so the comparable alpha VP8 medians did
not improve. This is whole-process packed-PAM output, not decoder-only
work; RSS still shows the same inherited high-water floor on both sides
for small fixtures and is not suitable for a memory comparison here.

| Original | VP8 wall ratio [range] | VP8L wall ratio [range] |
| --- | ---: | ---: |
| coffee.png | 1.013× [0.898, 1.150] | 1.042× [0.512, 1.687] |
| grass.png | 1.020× [0.675, 1.050] | 1.001× [0.988, 1.053] |
| camera.png | 1.008× [0.573, 1.145] | 1.077× [0.663, 1.244] |
| chelsea.png | 1.059× [0.561, 1.391] | 1.087× [1.041, 1.120] |
| mm-logo-alpha.png | 1.880× [1.709, 1.909] | 0.742× [0.708, 0.782] |
| photopea-ui.png | 0.959× [0.390, 1.424] | 1.074× [0.803, 1.854] |
| large.png | 0.910× [0.267, 1.087] | 1.433× [1.131, 2.524] |
| photo-01.jpg | 0.911× [0.664, 0.964] | 1.095× [0.537, 1.113] |
| texture-18.png | 1.018× [0.967, 1.762] | 1.039× [1.006, 1.184] |
| ui-text-10.png | 1.180× [1.065, 1.311] | 1.200× [0.483, 2.329] |
| ui-text-21.png | 1.065× [0.985, 1.116] | 1.134× [1.043, 1.164] |
| synthetic-04.png | 1.552× [1.484, 1.800] | 0.959× [0.898, 0.991] |
| synthetic-12.png | 1.545× [1.080, 1.587] | 1.055× [0.981, 1.217] |

Exact lossless used normalized RGB/RGBA PNG inputs, `cwebp 1.6.0 -mt -exact`,
and five pairs per cell. All 39 outputs matched by hash and independently
reproduced exact RGBA. The wall ratios include durable file publication.

| Original | z1: bytes; wall ratio | z6: bytes; wall ratio | z9: bytes; wall ratio |
| --- | ---: | ---: | ---: |
| coffee.png | 355,726; 1.158× [1.155, 1.165] | 339,206; 1.045× [1.023, 1.053] | 336,030; 1.004× [0.965, 1.034] |
| grass.png | 213,430; 1.132× [0.908, 1.145] | 212,560; 1.046× [1.034, 1.058] | 211,134; 1.004× [0.962, 1.098] |
| camera.png | 137,196; 1.148× [1.072, 2.252] | 126,758; 1.053× [0.963, 1.235] | 123,720; 1.010× [0.957, 1.038] |
| chelsea.png | 163,580; 1.186× [1.153, 2.285] | 156,798; 1.034× [0.611, 1.048] | 156,592; 0.988× [0.931, 1.013] |
| mm-logo-alpha.png | 24,624; 0.852× [0.516, 0.861] | 25,886; 0.913× [0.895, 0.928] | 23,696; 1.044× [0.819, 1.143] |
| photopea-ui.png | 35,856; 0.996× [0.979, 1.012] | 30,052; 1.038× [1.016, 1.042] | 28,792; 1.009× [0.998, 1.404] |
| large.png | 13,442; 1.138× [1.089, 1.370] | 6,124; 1.091× [1.052, 1.121] | 4,668; 0.975× [0.954, 1.053] |
| photo-01.jpg | 7,113,156; 1.104× [1.072, 1.174] | 6,852,318; 1.036× [0.977, 1.650] | 6,849,976; 1.039× [0.980, 1.107] |
| texture-18.png | 256,428; 1.246× [1.220, 1.306] | 195,204; 1.031× [1.013, 1.047] | 193,158; 1.001× [0.993, 1.047] |
| ui-text-10.png | 192; 2.064× [1.774, 4.431] | 192; 2.162× [1.870, 2.969] | 188; 1.147× [1.102, 1.220] |
| ui-text-21.png | 532; 1.480× [1.348, 1.603] | 532; 1.338× [1.229, 1.355] | 530; 1.152× [1.001, 1.283] |
| synthetic-04.png | 4,686; 1.191× [1.158, 2.220] | 4,576; 1.033× [1.023, 1.059] | 4,308; 0.994× [0.970, 1.070] |
| synthetic-12.png | 2,890; 1.181× [1.066, 1.230] | 2,872; 1.049× [0.510, 1.078] | 2,762; 0.977× [0.737, 1.292] |

### Reserved x86-64 WebP holdout

The 50 reserved originals were verified against the corpus manifest
and prepared as quality-75 method-4 VP8 inputs using the pinned
cwebp 1.6.0. Each prepared input was verified against the preparation
manifest. On master `a9a4bbd`, the same Fast and in-process reference
searches used the four frozen named floors without tuning. Fidelity
was measured against the decoded prepared WebP, not the original before
preparation. The reference winner matched external cwebp by SHA-256
in all 200 cells. All cells retained five alternating pairs, with both
gates passing and no build overlaps.

Speed generalizes on this VM: **50/50** at each of floors 78 and 86
met the ≤0.80× wall limit with no byte increase and both independent
scores passing. Compression does **not** generalize across the whole
split: **30/50** meet the ≤0.98× byte limit without a wall increase at
floor 75 and **12/50** at floor 80. The remaining misses are 20 and 38
size misses, respectively. There were no floor misses, failed runs,
or median wall misses; medians spanned 0.027–0.706×.

The independent verifier now restores the embedded ICC profile to each
dwebp PNG before scoring without changing its samples. The original
verifier dropped ICC and falsely reported two misses on
`texture-original-10.jpg`: restoring ICC raises img's scores from
74.691 to 75.063 and 79.827 to 80.270. The audit covered all 36 cells
on nine ICC-tagged holdout sources, reusing retained winners or
reproducing their hashes with the frozen settings. No new candidate
settings were evaluated. The byte counts, winner hashes and timing
pairs are unchanged.

At floors 75 and 80, respectively, 7 and 31 size misses retained the
input unchanged on both sides, and 6 and 2 selected byte-identical
encodes. Neither an identity tie nor a byte-identical encode can reach
0.98× against an equally capable reference unless a candidate small
enough to clear the byte limit also passes the fidelity floor. Img was
smaller by less than 2% in another 7 and 4 cells. The only reference
size win was `synthetic-08.png` at floor 80: lossy `-exact` produced
15,230 bytes versus 15,316 without it at the same quality and method.
Across cells the median peak process RSS ranged from 33.1 to 673.4 MiB
for img and 33.1 to 1,650.5 MiB for the reference; process RSS includes
the runner's inherited high-water floor. These results apply to
prepared VP8 on this guest, not all content, architectures, or bare metal.

Each cell lists bytes (img/reference and ratio), independent decoded
scores (img/reference), median paired wall ratio [range], and disposition.
The prepared input is the original stem followed by `-vp8.webp`.

| Original | Prepared source | 75 | 78 | 80 | 86 |
| --- | --- | --- | --- | --- | --- |
| photo-02.jpg | photo-02-vp8.webp | 2,335,860/2,672,676 (0.874×), 76.200/83.020, 0.683× wall [0.664, 0.757]; met | 2,494,910/2,672,676 (0.933×), 79.605/83.020, 0.692× wall [0.685, 0.747]; met | 2,529,370/2,672,676 (0.946×), 80.343/83.020, 0.706× wall [0.652, 0.735]; met | 2,724,610/2,724,610 (1.000×), 100.000/100.000, 0.649× wall [0.631, 0.739]; met |
| photo-05.jpg | photo-05-vp8.webp | 363,058/401,628 (0.904×), 76.157/100.000, 0.652× wall [0.604, 0.665]; met | 401,628/401,628 (1.000×), 100.000/100.000, 0.678× wall [0.636, 0.722]; met | 401,628/401,628 (1.000×), 100.000/100.000, 0.660× wall [0.625, 0.674]; size miss | 401,628/401,628 (1.000×), 100.000/100.000, 0.681× wall [0.655, 0.702]; met |
| photo-08.jpg | photo-08-vp8.webp | 995,084/1,037,782 (0.959×), 76.551/100.000, 0.422× wall [0.413, 0.444]; met | 1,037,782/1,037,782 (1.000×), 100.000/100.000, 0.423× wall [0.381, 0.444]; met | 1,037,782/1,037,782 (1.000×), 100.000/100.000, 0.434× wall [0.419, 0.441]; size miss | 1,037,782/1,037,782 (1.000×), 100.000/100.000, 0.425× wall [0.404, 0.466]; met |
| photo-11.jpg | photo-11-vp8.webp | 240,126/242,978 (0.988×), 76.831/76.646, 0.402× wall [0.365, 0.416]; size miss | 251,172/254,966 (0.985×), 79.294/100.000, 0.440× wall [0.424, 0.469]; met | 254,966/254,966 (1.000×), 100.000/100.000, 0.450× wall [0.324, 0.471]; size miss | 254,966/254,966 (1.000×), 100.000/100.000, 0.420× wall [0.370, 0.476]; met |
| photo-14.jpg | photo-14-vp8.webp | 423,654/451,260 (0.939×), 76.989/100.000, 0.632× wall [0.598, 0.660]; met | 446,020/451,260 (0.988×), 78.308/100.000, 0.643× wall [0.616, 0.658]; met | 451,260/451,260 (1.000×), 100.000/100.000, 0.624× wall [0.591, 0.640]; size miss | 451,260/451,260 (1.000×), 100.000/100.000, 0.639× wall [0.629, 0.656]; met |
| photo-17.jpg | photo-17-vp8.webp | 500,278/508,574 (0.984×), 76.651/77.772, 0.644× wall [0.565, 0.668]; size miss | 536,404/550,182 (0.975×), 78.036/100.000, 0.659× wall [0.639, 0.851]; met | 550,182/550,182 (1.000×), 100.000/100.000, 0.617× wall [0.574, 0.673]; size miss | 550,182/550,182 (1.000×), 100.000/100.000, 0.649× wall [0.612, 0.650]; met |
| photo-20.jpg | photo-20-vp8.webp | 29,686/29,686 (1.000×), 75.658/75.658, 0.349× wall [0.307, 0.368]; size miss | 32,170/32,170 (1.000×), 100.000/100.000, 0.383× wall [0.360, 0.402]; met | 32,170/32,170 (1.000×), 100.000/100.000, 0.364× wall [0.340, 0.410]; size miss | 32,170/32,170 (1.000×), 100.000/100.000, 0.353× wall [0.341, 0.411]; met |
| photo-23.jpg | photo-23-vp8.webp | 81,340/83,210 (0.978×), 76.713/79.676, 0.406× wall [0.398, 0.481]; met | 83,210/83,210 (1.000×), 79.676/79.676, 0.416× wall [0.390, 0.445]; met | 85,262/85,262 (1.000×), 100.000/100.000, 0.434× wall [0.408, 0.486]; size miss | 85,262/85,262 (1.000×), 100.000/100.000, 0.409× wall [0.380, 0.426]; met |
| photo-26.jpg | photo-26-vp8.webp | 187,130/192,258 (0.973×), 76.126/77.723, 0.362× wall [0.348, 0.381]; met | 198,928/198,928 (1.000×), 100.000/100.000, 0.352× wall [0.328, 0.368]; met | 198,928/198,928 (1.000×), 100.000/100.000, 0.358× wall [0.336, 0.362]; size miss | 198,928/198,928 (1.000×), 100.000/100.000, 0.365× wall [0.348, 0.368]; met |
| photo-29.jpg | photo-29-vp8.webp | 1,112,578/1,123,402 (0.990×), 75.468/76.748, 0.233× wall [0.220, 0.235]; size miss | 1,171,492/1,177,142 (0.995×), 79.221/100.000, 0.241× wall [0.234, 0.247]; met | 1,177,142/1,177,142 (1.000×), 100.000/100.000, 0.244× wall [0.227, 0.273]; size miss | 1,177,142/1,177,142 (1.000×), 100.000/100.000, 0.243× wall [0.198, 0.328]; met |
| grayscale-original-10.jpg | grayscale-original-10-vp8.webp | 351,508/360,892 (0.974×), 75.929/78.487, 0.239× wall [0.213, 0.256]; met | 360,892/360,892 (1.000×), 78.487/78.487, 0.247× wall [0.242, 0.256]; met | 378,432/378,432 (1.000×), 100.000/100.000, 0.263× wall [0.231, 0.270]; size miss | 378,432/378,432 (1.000×), 100.000/100.000, 0.265× wall [0.250, 0.300]; met |
| grayscale-original-11.jpg | grayscale-original-11-vp8.webp | 441,002/506,708 (0.870×), 75.480/82.979, 0.255× wall [0.250, 0.271]; met | 467,974/506,708 (0.924×), 79.138/82.979, 0.259× wall [0.246, 0.263]; met | 488,788/506,708 (0.965×), 80.936/82.979, 0.248× wall [0.240, 0.252]; met | 526,690/526,690 (1.000×), 100.000/100.000, 0.259× wall [0.222, 0.269]; met |
| grayscale-original-12.jpg | grayscale-original-12-vp8.webp | 89,124/97,500 (0.914×), 75.663/77.808, 0.364× wall [0.357, 0.380]; met | 105,620/121,326 (0.871×), 79.058/100.000, 0.364× wall [0.344, 0.368]; met | 114,176/121,326 (0.941×), 80.340/100.000, 0.346× wall [0.313, 0.356]; met | 121,326/121,326 (1.000×), 100.000/100.000, 0.364× wall [0.341, 0.429]; met |
| grayscale-original-13.jpg | grayscale-original-13-vp8.webp | 114,502/116,622 (0.982×), 75.625/76.635, 0.306× wall [0.278, 0.323]; size miss | 126,554/139,920 (0.904×), 78.157/100.000, 0.273× wall [0.213, 0.304]; met | 139,920/139,920 (1.000×), 100.000/100.000, 0.317× wall [0.301, 0.321]; size miss | 139,920/139,920 (1.000×), 100.000/100.000, 0.349× wall [0.306, 0.394]; met |
| grayscale-original-14.jpg | grayscale-original-14-vp8.webp | 169,962/179,616 (0.946×), 75.839/77.731, 0.320× wall [0.304, 0.358]; met | 192,600/212,732 (0.905×), 79.307/100.000, 0.318× wall [0.267, 0.326]; met | 205,998/212,732 (0.968×), 80.416/100.000, 0.324× wall [0.314, 0.346]; met | 212,732/212,732 (1.000×), 100.000/100.000, 0.321× wall [0.312, 0.327]; met |
| grayscale-original-15.jpg | grayscale-original-15-vp8.webp | 191,776/210,886 (0.909×), 75.586/78.516, 0.292× wall [0.271, 0.296]; met | 210,886/210,886 (1.000×), 78.516/78.516, 0.303× wall [0.276, 0.321]; met | 226,274/244,486 (0.926×), 80.322/100.000, 0.314× wall [0.292, 0.397]; met | 244,486/244,486 (1.000×), 100.000/100.000, 0.303× wall [0.264, 0.338]; met |
| grayscale-original-16.jpg | grayscale-original-16-vp8.webp | 464,770/477,478 (0.973×), 76.390/100.000, 0.269× wall [0.264, 0.292]; met | 477,478/477,478 (1.000×), 100.000/100.000, 0.242× wall [0.232, 0.305]; met | 477,478/477,478 (1.000×), 100.000/100.000, 0.266× wall [0.254, 0.275]; size miss | 477,478/477,478 (1.000×), 100.000/100.000, 0.259× wall [0.246, 0.269]; met |
| grayscale-original-17.jpg | grayscale-original-17-vp8.webp | 398,754/442,280 (0.902×), 75.968/82.061, 0.268× wall [0.256, 0.284]; met | 417,522/442,280 (0.944×), 78.455/82.061, 0.266× wall [0.242, 0.278]; met | 436,230/442,280 (0.986×), 80.936/82.061, 0.269× wall [0.236, 0.304]; size miss | 460,304/460,304 (1.000×), 100.000/100.000, 0.253× wall [0.223, 0.337]; met |
| grayscale-original-18.jpg | grayscale-original-18-vp8.webp | 183,350/207,674 (0.883×), 75.496/80.378, 0.343× wall [0.329, 0.358]; met | 201,946/207,674 (0.972×), 78.942/80.378, 0.345× wall [0.327, 0.373]; met | 207,674/207,674 (1.000×), 80.378/80.378, 0.337× wall [0.312, 0.383]; size miss | 233,806/233,806 (1.000×), 100.000/100.000, 0.358× wall [0.325, 0.380]; met |
| grayscale-original-19.jpg | grayscale-original-19-vp8.webp | 434,860/456,628 (0.952×), 76.163/78.035, 0.280× wall [0.266, 0.287]; met | 456,628/456,628 (1.000×), 78.035/78.035, 0.282× wall [0.241, 0.309]; met | 497,696/497,696 (1.000×), 100.000/100.000, 0.271× wall [0.238, 0.332]; size miss | 497,696/497,696 (1.000×), 100.000/100.000, 0.268× wall [0.254, 0.320]; met |
| texture-original-10.jpg | texture-original-10-vp8.webp | 573,752/649,638 (0.883×), 75.063/82.414, 0.354× wall [0.329, 0.381]; met | 614,596/649,638 (0.946×), 79.000/82.414, 0.350× wall [0.346, 0.379]; met | 624,402/649,638 (0.961×), 80.270/82.414, 0.357× wall [0.294, 0.447]; met | 661,278/661,278 (1.000×), 100.000/100.000, 0.359× wall [0.336, 0.415]; met |
| texture-original-11.jpg | texture-original-11-vp8.webp | 1,110,264/1,279,668 (0.868×), 75.460/83.005, 0.371× wall [0.345, 0.387]; met | 1,189,170/1,279,668 (0.929×), 79.253/83.005, 0.378× wall [0.359, 0.383]; met | 1,220,270/1,279,668 (0.954×), 80.704/83.005, 0.373× wall [0.354, 0.394]; met | 1,304,582/1,304,582 (1.000×), 100.000/100.000, 0.356× wall [0.331, 0.382]; met |
| texture-original-12.jpg | texture-original-12-vp8.webp | 59,588/62,808 (0.949×), 75.118/80.045, 0.377× wall [0.366, 0.385]; met | 61,484/62,808 (0.979×), 78.335/80.045, 0.378× wall [0.372, 0.386]; met | 62,808/62,808 (1.000×), 80.045/80.045, 0.374× wall [0.355, 0.382]; size miss | 64,030/64,030 (1.000×), 100.000/100.000, 0.382× wall [0.377, 0.393]; met |
| texture-original-13.jpg | texture-original-13-vp8.webp | 317,108/317,108 (1.000×), 77.022/77.022, 0.358× wall [0.333, 0.367]; size miss | 331,840/341,248 (0.972×), 78.352/100.000, 0.371× wall [0.357, 0.375]; met | 341,248/341,248 (1.000×), 100.000/100.000, 0.364× wall [0.355, 0.368]; size miss | 341,248/341,248 (1.000×), 100.000/100.000, 0.361× wall [0.313, 0.406]; met |
| texture-original-14.jpg | texture-original-14-vp8.webp | 284,440/284,440 (1.000×), 76.137/76.137, 0.366× wall [0.320, 0.388]; size miss | 310,050/310,050 (1.000×), 100.000/100.000, 0.372× wall [0.360, 0.412]; met | 310,050/310,050 (1.000×), 100.000/100.000, 0.379× wall [0.315, 0.389]; size miss | 310,050/310,050 (1.000×), 100.000/100.000, 0.382× wall [0.333, 0.403]; met |
| texture-original-15.jpg | texture-original-15-vp8.webp | 63,808/67,194 (0.950×), 75.612/79.504, 0.330× wall [0.313, 0.335]; met | 65,846/67,194 (0.980×), 78.184/79.504, 0.337× wall [0.209, 0.434]; met | 68,760/69,164 (0.994×), 80.654/100.000, 0.340× wall [0.326, 0.353]; size miss | 69,164/69,164 (1.000×), 100.000/100.000, 0.342× wall [0.336, 0.375]; met |
| texture-original-16.jpg | texture-original-16-vp8.webp | 3,689,400/4,159,668 (0.887×), 75.703/100.000, 0.296× wall [0.285, 0.304]; met | 3,986,708/4,159,668 (0.958×), 78.380/100.000, 0.297× wall [0.291, 0.301]; met | 4,159,668/4,159,668 (1.000×), 100.000/100.000, 0.305× wall [0.280, 0.317]; size miss | 4,159,668/4,159,668 (1.000×), 100.000/100.000, 0.303× wall [0.299, 0.308]; met |
| texture-original-17.png | texture-original-17-vp8.webp | 143,994/154,570 (0.932×), 75.051/100.000, 0.555× wall [0.518, 0.565]; met | 154,570/154,570 (1.000×), 100.000/100.000, 0.544× wall [0.514, 0.551]; met | 154,570/154,570 (1.000×), 100.000/100.000, 0.526× wall [0.487, 0.557]; size miss | 154,570/154,570 (1.000×), 100.000/100.000, 0.555× wall [0.432, 0.681]; met |
| texture-original-18.png | texture-original-18-vp8.webp | 315,476/315,476 (1.000×), 100.000/100.000, 0.544× wall [0.495, 0.598]; size miss | 315,476/315,476 (1.000×), 100.000/100.000, 0.524× wall [0.406, 0.583]; met | 315,476/315,476 (1.000×), 100.000/100.000, 0.542× wall [0.521, 0.593]; size miss | 315,476/315,476 (1.000×), 100.000/100.000, 0.574× wall [0.470, 0.750]; met |
| texture-original-19.png | texture-original-19-vp8.webp | 215,638/215,638 (1.000×), 100.000/100.000, 0.530× wall [0.496, 0.534]; size miss | 215,638/215,638 (1.000×), 100.000/100.000, 0.554× wall [0.540, 0.564]; met | 215,638/215,638 (1.000×), 100.000/100.000, 0.527× wall [0.506, 0.541]; size miss | 215,638/215,638 (1.000×), 100.000/100.000, 0.535× wall [0.516, 0.546]; met |
| ui-text-original-06.jpg | ui-text-original-06-vp8.webp | 522,320/584,446 (0.894×), 75.205/79.915, 0.304× wall [0.298, 0.311]; met | 571,310/584,446 (0.978×), 78.805/79.915, 0.289× wall [0.228, 0.310]; met | 596,916/679,424 (0.879×), 80.801/86.277, 0.305× wall [0.270, 0.330]; met | 679,424/679,424 (1.000×), 86.277/86.277, 0.302× wall [0.215, 0.315]; met |
| ui-text-progressive.jpg | ui-text-progressive-vp8.webp | 182,424/186,998 (0.976×), 75.240/77.101, 0.277× wall [0.268, 0.307]; met | 196,888/196,888 (1.000×), 100.000/100.000, 0.260× wall [0.231, 0.305]; met | 196,888/196,888 (1.000×), 100.000/100.000, 0.266× wall [0.259, 0.277]; size miss | 196,888/196,888 (1.000×), 100.000/100.000, 0.273× wall [0.229, 0.285]; met |
| ui-text-original-07.jpg | ui-text-original-07-vp8.webp | 213,914/219,724 (0.974×), 75.383/100.000, 0.364× wall [0.356, 0.379]; met | 219,724/219,724 (1.000×), 100.000/100.000, 0.384× wall [0.376, 0.429]; met | 219,724/219,724 (1.000×), 100.000/100.000, 0.360× wall [0.317, 0.411]; size miss | 219,724/219,724 (1.000×), 100.000/100.000, 0.381× wall [0.378, 0.387]; met |
| ui-text-original-08.jpg | ui-text-original-08-vp8.webp | 272,370/279,308 (0.975×), 75.082/77.388, 0.258× wall [0.245, 0.268]; met | 290,868/296,060 (0.982×), 78.372/100.000, 0.256× wall [0.236, 0.277]; met | 296,060/296,060 (1.000×), 100.000/100.000, 0.269× wall [0.258, 0.344]; size miss | 296,060/296,060 (1.000×), 100.000/100.000, 0.261× wall [0.248, 0.272]; met |
| ui-text-original-09.jpg | ui-text-original-09-vp8.webp | 120,764/138,538 (0.872×), 75.284/83.345, 0.313× wall [0.299, 0.353]; met | 129,550/138,538 (0.935×), 79.232/83.345, 0.310× wall [0.306, 0.321]; met | 131,692/138,538 (0.951×), 80.344/83.345, 0.328× wall [0.295, 0.430]; met | 141,728/141,728 (1.000×), 100.000/100.000, 0.306× wall [0.291, 0.337]; met |
| ui-text-17.png | ui-text-17-vp8.webp | 5,744/6,108 (0.940×), 79.827/81.299, 0.191× wall [0.166, 0.228]; met | 5,744/6,108 (0.940×), 79.827/81.299, 0.171× wall [0.162, 0.175]; met | 5,988/6,108 (0.980×), 80.438/81.299, 0.188× wall [0.173, 0.219]; size miss | 6,596/6,596 (1.000×), 100.000/100.000, 0.161× wall [0.146, 0.191]; met |
| ui-text-20.png | ui-text-20-vp8.webp | 890/890 (1.000×), 77.466/77.466, 0.191× wall [0.132, 0.203]; size miss | 894/894 (1.000×), 100.000/100.000, 0.207× wall [0.188, 0.212]; met | 894/894 (1.000×), 100.000/100.000, 0.196× wall [0.155, 0.539]; size miss | 894/894 (1.000×), 100.000/100.000, 0.215× wall [0.200, 0.244]; met |
| ui-text-23.png | ui-text-23-vp8.webp | 5,564/5,970 (0.932×), 76.233/80.883, 0.206× wall [0.199, 0.277]; met | 5,764/5,970 (0.965×), 80.654/80.883, 0.187× wall [0.180, 0.264]; met | 5,764/5,970 (0.965×), 80.654/80.883, 0.199× wall [0.185, 0.207]; met | 6,402/6,402 (1.000×), 100.000/100.000, 0.243× wall [0.184, 0.307]; met |
| ui-text-26.png | ui-text-26-vp8.webp | 3,820/5,688 (0.672×), 75.084/79.909, 0.220× wall [0.202, 0.265]; met | 5,390/5,688 (0.948×), 80.940/79.909, 0.237× wall [0.231, 0.354]; met | 5,718/5,914 (0.967×), 82.437/100.000, 0.234× wall [0.195, 0.300]; met | 5,914/5,914 (1.000×), 100.000/100.000, 0.239× wall [0.159, 0.242]; met |
| ui-text-29.png | ui-text-29-vp8.webp | 5,622/5,670 (0.992×), 78.976/79.429, 0.215× wall [0.200, 0.329]; size miss | 5,622/5,670 (0.992×), 78.976/79.429, 0.188× wall [0.175, 0.203]; met | 5,758/6,410 (0.898×), 80.500/100.000, 0.199× wall [0.185, 0.231]; met | 6,410/6,410 (1.000×), 100.000/100.000, 0.215× wall [0.200, 0.263]; met |
| synthetic-02.png | synthetic-02-vp8.webp | 28,500/28,500 (1.000×), 100.000/100.000, 0.037× wall [0.027, 0.040]; size miss | 28,500/28,500 (1.000×), 100.000/100.000, 0.036× wall [0.028, 0.038]; met | 28,500/28,500 (1.000×), 100.000/100.000, 0.036× wall [0.028, 0.047]; size miss | 28,500/28,500 (1.000×), 100.000/100.000, 0.037× wall [0.036, 0.044]; met |
| synthetic-05.png | synthetic-05-vp8.webp | 1,270/1,270 (1.000×), 100.000/100.000, 0.040× wall [0.036, 0.052]; size miss | 1,270/1,270 (1.000×), 100.000/100.000, 0.043× wall [0.041, 0.045]; met | 1,270/1,270 (1.000×), 100.000/100.000, 0.044× wall [0.043, 0.052]; size miss | 1,270/1,270 (1.000×), 100.000/100.000, 0.041× wall [0.038, 0.047]; met |
| synthetic-08.png | synthetic-08-vp8.webp | 15,170/15,230 (0.996×), 81.825/84.414, 0.047× wall [0.035, 0.062]; size miss | 15,170/15,230 (0.996×), 81.825/84.414, 0.047× wall [0.035, 0.092]; met | 15,316/15,230 (1.006×), 84.490/84.414, 0.044× wall [0.040, 0.053]; size miss | 15,342/15,342 (1.000×), 100.000/100.000, 0.045× wall [0.038, 0.058]; met |
| synthetic-11.png | synthetic-11-vp8.webp | 14,774/14,774 (1.000×), 100.000/100.000, 0.055× wall [0.052, 0.068]; size miss | 14,774/14,774 (1.000×), 100.000/100.000, 0.052× wall [0.050, 0.062]; met | 14,774/14,774 (1.000×), 100.000/100.000, 0.054× wall [0.052, 0.056]; size miss | 14,774/14,774 (1.000×), 100.000/100.000, 0.056× wall [0.052, 0.072]; met |
| synthetic-14.png | synthetic-14-vp8.webp | 14,196/14,296 (0.993×), 77.170/100.000, 0.033× wall [0.032, 0.088]; size miss | 14,296/14,296 (1.000×), 100.000/100.000, 0.027× wall [0.026, 0.037]; met | 14,296/14,296 (1.000×), 100.000/100.000, 0.040× wall [0.034, 0.048]; size miss | 14,296/14,296 (1.000×), 100.000/100.000, 0.033× wall [0.030, 0.034]; met |
| synthetic-17.png | synthetic-17-vp8.webp | 27,942/27,942 (1.000×), 100.000/100.000, 0.045× wall [0.038, 0.046]; size miss | 27,942/27,942 (1.000×), 100.000/100.000, 0.039× wall [0.039, 0.067]; met | 27,942/27,942 (1.000×), 100.000/100.000, 0.041× wall [0.035, 0.050]; size miss | 27,942/27,942 (1.000×), 100.000/100.000, 0.043× wall [0.037, 0.044]; met |
| synthetic-20.png | synthetic-20-vp8.webp | 710/736 (0.965×), 77.818/82.375, 0.183× wall [0.139, 0.248]; met | 730/736 (0.992×), 81.246/82.375, 0.245× wall [0.180, 0.287]; met | 732/736 (0.995×), 82.377/82.375, 0.164× wall [0.124, 0.370]; size miss | 742/742 (1.000×), 100.000/100.000, 0.186× wall [0.159, 0.358]; met |
| synthetic-23.png | synthetic-23-vp8.webp | 19,734/19,734 (1.000×), 75.129/75.129, 0.042× wall [0.039, 0.076]; size miss | 19,998/19,998 (1.000×), 100.000/100.000, 0.049× wall [0.041, 0.077]; met | 19,998/19,998 (1.000×), 100.000/100.000, 0.046× wall [0.038, 0.050]; size miss | 19,998/19,998 (1.000×), 100.000/100.000, 0.050× wall [0.044, 0.058]; met |
| synthetic-26.png | synthetic-26-vp8.webp | 15,432/15,432 (1.000×), 100.000/100.000, 0.036× wall [0.032, 0.045]; size miss | 15,432/15,432 (1.000×), 100.000/100.000, 0.034× wall [0.029, 0.042]; met | 15,432/15,432 (1.000×), 100.000/100.000, 0.037× wall [0.029, 0.042]; size miss | 15,432/15,432 (1.000×), 100.000/100.000, 0.034× wall [0.032, 0.036]; met |
| synthetic-29.png | synthetic-29-vp8.webp | 17,020/17,020 (1.000×), 75.829/75.829, 0.040× wall [0.036, 0.043]; size miss | 17,218/17,218 (1.000×), 100.000/100.000, 0.040× wall [0.038, 0.042]; met | 17,218/17,218 (1.000×), 100.000/100.000, 0.044× wall [0.040, 0.067]; size miss | 17,218/17,218 (1.000×), 100.000/100.000, 0.042× wall [0.037, 0.043]; met |

### Compression qualification at floors 70 and 75

The revised benchmark uses the published SSIMULACRA2 “high” anchor
of 70 and retains 75 as a stricter second cell. Both img and the
libwebp 1.6.0 reference search at the same floor. Neither search,
the CLI score contract, nor the speed workloads at 78 and 86 changed.
The earlier 75/80 evidence above is historical, not a result at 70.

Development ran first, on the same 13 originals in both prepared
VP8 and VP8L. Five alternating, load-gated whole-process pairs per
cell include input, search, scoring and publication. Every timed
output matched the respective untimed output by hash; every reference
winner also matched external cwebp. Independent verification used
ICC-preserving `dwebp` decoding and `ssimulacra2`.

Under the updated rule, a cell passes with at least 2% fewer bytes or
a tie. Both routes require no increase in median paired wall time and
both winners to meet the independent fidelity floor. A tie requires
img to be no larger than the reference and no retained independently
verified candidate for the same input to be smaller than the reference
at that floor. Identical output hashes identify ties only after this
check: it compares retained winners across floors and includes outputs
from the rejected midpoint trial. This is evidence about sampled
candidates, not a proof that an untested encode could not be smaller.
No benchmark was rerun.

| Development floor | Reduction passes | Tie passes | Total passes | Remaining misses |
| --- | ---: | ---: | ---: | ---: |
| 70 | 16 | 0 | 16/26 | 10 |
| 75 | 12 | 1 | 13/26 | 13 |

Named VP8 workloads both passed by reduction at both
floors: coffee's byte and wall ratios were 0.909× and 0.150× at 70,
and 0.953× and 0.157× at 75; grass's were 0.845× and 0.121× at 70,
and 0.949× and 0.122× at 75. The alpha logo in both prepared formats
accounted for both wall misses at each floor. The sole independent
fidelity miss was `photo-01-vp8l.webp` at 75: 74.99910 for img
versus 84.98579 for the reference. The earlier baseline in the
midpoint trial also measured 74.99910 on this cell. Disposition:
keep it as a fidelity miss under the exact-floor policy. It is
0.00090 below the gate; neither rounding the reported score to 75
nor passing img's internal score can turn it into a qualification pass.

| Development classification | Floor 70 | Floor 75 |
| --- | --- | --- |
| Byte-identical tie | — | `ui-text-10-vp8.webp` |
| Smaller and verified, but short of 2% | `ui-text-10-vp8.webp` | `photo-01-vp8.webp`, `texture-18-vp8.webp`, `synthetic-04-vp8.webp`, `synthetic-12-vp8.webp` |
| Larger than reference | `large-vp8l.webp`, `texture-18-vp8l.webp`, `ui-text-10-vp8l.webp`, `ui-text-21-vp8l.webp`, `synthetic-04-vp8l.webp`, `synthetic-12-vp8l.webp`, `synthetic-12-vp8.webp` | Same six VP8L fixtures as at 70 |
| Wall miss | `mm-logo-alpha-vp8.webp`, `mm-logo-alpha-vp8l.webp` | Same two fixtures as at 70 |
| Independent fidelity miss | — | `photo-01-vp8l.webp` |

The classifications are disjoint: the alpha-logo VP8L also exceeded
the reference byte count at both floors.

After development, the same protocol ran once over the frozen 50
holdout originals prepared as VP8. All 100 cells completed, retained
five gated pairs, and matched the external cwebp winner by hash.

| Holdout floor | Reduction passes | Tie passes | Total passes | Remaining misses |
| --- | ---: | ---: | ---: | ---: |
| 70 | 32 | 8 | 40/50 | 10 |
| 75 | 30 | 9 | 39/50 | 11 |

At floor 75, both winners matched the previous output hashes on all
50 inputs. The historical reduction-only counts at 75 and 80 were
30/50 and 12/50. At 70 and 75 the tie rule brings the total from
62/100 to 79/100. All independent winner scores met their floors, img was
larger than the reference in no cell, and median img/reference wall
ranged from 0.034× to 0.690×.

| Holdout classification | Floor 70 | Floor 75 |
| --- | --- | --- |
| Tie: both retained input | `texture-original-19.png`, `synthetic-05.png`, `synthetic-11.png`, `synthetic-26.png` | `texture-original-18.png`, `texture-original-19.png`, `synthetic-02.png`, `synthetic-05.png`, `synthetic-11.png`, `synthetic-17.png`, `synthetic-26.png` |
| Tie: byte-identical encode | `texture-original-15.jpg`, `texture-original-16.jpg`, `ui-text-20.png`, `ui-text-29.png` | `ui-text-20.png`, `synthetic-23.png` |
| Miss: img winner smaller and verified, but short of 2% | `grayscale-original-16.jpg`, `texture-original-12.jpg`, `texture-original-18.png`, `ui-text-original-07.jpg`, `synthetic-02.png`, `synthetic-08.png`, `synthetic-14.png`, `synthetic-17.png`, `synthetic-23.png`, `synthetic-29.png` | `photo-11.jpg`, `photo-17.jpg`, `photo-29.jpg`, `grayscale-original-13.jpg`, `ui-text-29.png`, `synthetic-08.png`, `synthetic-14.png` |
| Miss: equal winners, but a smaller verified candidate exists | — | `photo-20.jpg`, `texture-original-13.jpg`, `texture-original-14.jpg`, `synthetic-29.png` |

For those four equal-winner misses, the midpoint trial produced,
respectively, 29,504 vs 29,686 bytes (75.19761), 313,154 vs 317,108
(76.56550), 283,486 vs 284,440 (76.11295), and 16,910 vs 17,020
(75.25676). These independently verified outputs rule out a tie
without qualifying the rejected trial for production.

## Linux x86-64 encode and VP8 decode profiles

The test host was Ubuntu 22.04.5 in KVM with four visible Intel Xeon cores.
`perf stat -e instructions:u -- true` was denied at
`perf_event_paranoid=4`; the instruction measurements used Callgrind 3.18.1.
The vendored and standalone libwebp 1.6.0 CMake builds both used
`-O3 -DNDEBUG`, SIMD and threading, with SSE2, SSE4.1 and AVX2 enabled
in their generated configuration. The Rust dist profile uses fat LTO;
the native libwebp C objects were not built with LTO.

For coffee RGB at quality 75, production img, direct vendored libwebp
and direct upstream libwebp gave identical payloads at each method.
Subtracting the one-encode instruction count from the five-encode count
removes fixed input setup. The remaining img/upstream ratios were
1.00034×, 1.00029× and 1.00015× for methods 4, 5 and 6. That does not
explain the earlier 1.080× method-6 wall median; it rules out a comparable
instruction overhead on this input, not a wall-time regression. The
encoder is unchanged.

The follow-up kept 15 alternating process pairs per method and reference
with both gates passing. Each process timed nine encodes after input
preparation and before output-file I/O. Medians clear 1.05× for all
three methods; method 5 had one outlying pair against each reference.

| Method | Identical bytes | img/upstream wall [range] | Pairs ≤1.05× | img/vendored wall [range] |
| ---: | ---: | ---: | ---: | ---: |
| 4 | 31,288 | 1.021× [1.003, 1.034] | 15/15 | 1.021× [0.991, 1.052] |
| 5 | 30,018 | 1.015× [1.001, 1.753] | 14/15 | 1.022× [1.010, 1.622] |
| 6 | 29,372 | 1.013× [0.996, 1.024] | 15/15 | 1.009× [0.970, 1.067] |

The earlier method-6 1.080× median did not reproduce. These results
qualify median adoption on coffee, not the latency tail or other inputs.

For VP8, an in-process decode test wrote to caller-owned buffers, with
opaque RGB expanded to RGBA outside the codec on both sides of the
same-layout comparison. Subtracting one decode from three and dividing
by two gave the following instruction counts per image:

| Fixture | image-webp to RGBA8, M | libwebp same layout to RGBA8, M | libwebp direct RGBA8 with threads, M |
| --- | ---: | ---: | ---: |
| coffee VP8 | 68.13 | 20.59 | 18.88 |
| mm-logo-alpha VP8 | 863.23 | 177.31 | 175.73 |
| photo-01 VP8 | 1,960.65 | 438.05 | 378.17 |

All three buffer outputs matched exactly. The same-layout comparison
shows that omitting the expansion did not account for the instruction
gap. The libwebp profile used SSE2 transform, filtering and RGBA
upsampling; the image-webp path spent its instructions in Rust VP8
coefficient parsing, filtering and upsampling.

Nine alternating process pairs per comparison, with nine in-process
decodes per side, passed both load gates and the build-overlap check.
The timed boundary starts at container parsing and ends at the RGBA8
buffer; it excludes file I/O. Median paired wall ratios are libwebp
divided by image-webp; brackets give the min–max pair range.

| Fixture | Same layout, single thread | Direct RGBA8 with threads |
| --- | ---: | ---: |
| coffee VP8 | 0.403× [0.395, 0.407] | 0.320× [0.315, 0.326] |
| mm-logo-alpha VP8 | 0.290× [0.284, 0.301] | 0.286× [0.239, 0.433] |
| photo-01 VP8 | 0.318× [0.314, 0.351] | 0.206× [0.179, 0.228] |

On x86-64, img passes only the declared VP8 chunk payload to vendored
libwebp for stills without declared alpha. The decoder writes into the
existing packed RGB allocation. A native failure is returned without a
Rust retry.
Alpha-bearing frames stay on image-webp, preserving its handling of
late or missing alpha chunks. VP8L is unchanged. In the original native
decoder trial, the packed PAMs on all 26 prepared development inputs
matched the previous img decoder and `dwebp 1.6.0 -mt -pam` byte for byte.
The buffer timings isolate the decoder; they are not whole-command or
reserved holdout results.

### Initial development lossless coverage

On baseline `16def0fd6961` on the same VM, five gated pairs per
completed cell compared normalized PNG samples at `-z1`, `-z6`, and
`-z9` against cwebp 1.6.0 `-mt -exact`. All completed cells reproduced
exact RGBA under dwebp and matched cwebp's output bytes. These wall
ratios include file publication, not just encoder work.

| Original | Exact lossless img/cwebp wall (`z1 / z6 / z9`) |
| --- | --- |
| coffee.png | 1.179× / 1.051× / 1.060× |
| grass.png | 1.155× / 1.233× / 1.109× |
| camera.png | 1.153× / 1.067× / 1.099× |
| chelsea.png | 1.158× / 1.023× / 1.061× |
| mm-logo-alpha.png | 1.016× / 0.919× / 1.073× |
| photopea-ui.png | 0.997× / gate / gate |
| large.png | gate / gate / not timed |
| photo-01.jpg | not timed |
| texture-18.png | not timed |
| ui-text-10.png | not timed |
| ui-text-21.png | not timed |
| synthetic-04.png | not timed |
| synthetic-12.png | not timed |

`gate` means the untimed exactness check passed but fewer than five
pairs passed the load gate; it is not a lossless failure.

The scenario holdout preflight now builds both JPEG decode harnesses
and materializes 136 JPEG fixtures. The scenario workflow scores JPEG,
PNG and AVIF, not WebP. Completing that command does not, by itself,
qualify WebP on the reserved images.

## Opaque VP8 Fast midpoint trial

The trial adds one method-4 lossy midpoint using the existing refinement
rule for opaque VP8-to-WebP Fast scored optimization. It leaves alpha and
VP8L inputs unchanged and only lets the extra candidate replace an
incumbent if it is smaller and passes the same fidelity check.

The trial was not adopted. The criterion was relative to pre-change img:
cells already at or below 0.80× the libwebp 1.6.0 reference wall had
to stay within that limit, existing misses could not get slower beyond
paired timing noise, and output bytes could not increase. Of 106 named
and development cells, 98 met the wall limit before the change and 97
met it with the trial. The sole crossing was opaque Photopea UI VP8 at
floor 75: median wall rose from 0.734× to 0.812× reference. The trial
was slower than pre-change img in all six paired groups, with a median
ratio of 1.093× (1.012–1.596×). It reduced output from 15,482 to
15,326 bytes and still passed independent fidelity (76.571 before,
75.782 with the trial). No existing wall miss got slower in all six
groups.

The trial produced smaller winners in 9 of 106 cells (0.43–3.34%
smaller) and increased bytes in none. It introduced no independent
fidelity misses. One existing miss, `photo-01-vp8l.webp` at floor 75,
scored 74.9991 in both builds with byte-identical output; VP8L did not
exercise the probe.

On the x86-64 KVM guest, the dist builds timed the optimizer or reference
search inside the process, from the encoded input bytes to the selected
output bytes, excluding file I/O and publication. Each development group
ran pre-change img, the trial, and the pinned libwebp search; six groups
covered every run order. Timed outputs were hash-checked and scored
separately with `dwebp` and `ssimulacra2`, restoring any embedded ICC
profile before comparing decoded samples.

The midpoint build also completed one confirmation on the frozen
50-source holdout at floors 75 and 80, with five load-gated pairs
against the same reference per cell and no tuning. Under the
compression target (≤0.98× reference bytes, no wall increase versus
reference, and both independent scores at or above the floor), the
counts moved from **30/50 to 31/50** at floor 75 and **12/50 to 14/50**
at floor 80. The new passes were `photo-17.jpg` at 75 and
`grayscale-original-17.jpg` and `ui-text-17.png` at 80. No earlier
pass was lost. The trial reduced bytes in 27 of 100 holdout cells,
increased bytes in none, and all independent scores met their floors.
These counts describe the experimental build, not production.

## Reopened qualification set

Use the seven prior campaign fixtures plus six development originals from the
qualification manifest. Use `photo-01.jpg` for large photographic input,
`texture-18.png` for texture, `ui-text-10.png` and `ui-text-21.png` for
two UI sizes, and `synthetic-04.png` and `synthetic-12.png` for alpha.
Keep all 50 manifest holdouts separate from development. Verify the original
files against the manifest before preparing workload inputs. [Corpus manifest](../benchmarks/corpus/qualification/manifest.json)

For scored convert, use the opt-in `cwebp-search` reference. It adds
three exact lossless settings to the prior six-point method 4 grid. Preserve
the earlier captures under their original tool labels. For direct lossy
comparison, retain both method 4 and method 6 and the score floors 80, 90
and 95. Direct lossless compares levels 1, 6 and 9. [Benchmark entry point](../BENCHMARKS.md#running-benchmarks)

The untimed two-fixture check completed all 12 img and cwebp-search records.
On coffee at floors 90 and 95, the combined reference chose an exact
336,030-byte output. img produced an exact 343,298-byte output at both
floors. Independent dwebp decoding reproduced the source RGBA for the
score-95 winners on coffee and UI.

The scored optimize check uses the same search on an existing WebP and
retains the original if no smaller output qualifies. On Linux x86-64,
all six `compressed.webp` cases completed at score 100. Img wrote
66 bytes and the cwebp search wrote 68. Independent `dwebp -pam`
outputs matched the source. With the 66-byte winner as the next source,
all six cases preserved the original bytes. [Optimize capture command](../BENCHMARKS.md#running-benchmarks)

The prepared development corpus has 26 WebP sources from 13 originals.
The untimed Linux x86-64 check completed and replayed all 12 cells for
`ui-text-21-vp8.webp` and `coffee-vp8l.webp`. Img retained the 6,092-byte
UI source, while cwebp's search wrote 6,024 bytes at score 87.87 for the
80 floor. At the 90 and 95 floors the tools both retained the UI source.
On coffee, img retained 339,206 bytes at those two floors and the
reference found a 336,030-byte exact result. Whole-workflow timing,
memory and the other fixtures still need coverage.

An in-process reference trial used libwebp-sys 0.14.4, whose bundled
encoder reported 1.6.0. For prepared WebP input, decode into the
encoder picture's YUVA planes for lossy candidates and its ARGB
buffer for lossless candidates. On native Linux, all nine candidates
were byte-identical to the pinned cwebp executable on coffee VP8L
and the alpha-logo VP8L when sidecar metadata was omitted. Importing
an RGBA buffer instead changed the lossy results. The direct input
path can support same-process peak RSS measurement once the remaining
input, metadata and publication cases are covered. [libwebp WebP input path](https://github.com/webmproject/libwebp/blob/v1.6.0/imageio/webpdec.c#L132-L223)

The generated ICC-bearing input also reproduced all nine CLI outputs
after the in-process reference copied the sidecar with WebPMux. Run
the same score filter and identity fallback as the external reference
and publish its winner through `img::publication::Destination::New`.
This keeps the whole search and its output write in one process.

The native x86-64 pilot used one thread on CPUs 0–3. Five admitted
pairs per cell reproduced all 60 previous output hashes, with one
discard for an overlapping build. The ratios compare `b92e0d1` img
with the in-process reference. Peak RSS covers the full process.

| Fixture | Score floor | Wall | Full peak RSS | Output bytes |
| --- | ---: | ---: | ---: | ---: |
| ui-text-21 VP8 | 80 | 1.432× | 0.595× | 1.011× |
| ui-text-21 VP8 | 90 | 1.503× | 0.593× | 1.000× |
| ui-text-21 VP8 | 95 | 1.457× | 0.592× | 1.000× |
| coffee VP8L | 80 | 0.333× | 0.887× | 0.616× |
| coffee VP8L | 90 | 2.748× | 2.123× | 1.009× |
| coffee VP8L | 95 | 2.670× | 2.116× | 1.009× |

### Release scoring memory before the final lossless attempt

Fast WebP-only search drops the score reference before its deferred
lossless attempt. An exact candidate receives score 100 following
the existing decoded sample check. If samples differ, the optimizer
rebuilds the reference and measures the candidate's score.

At score 95, both builds published identical files on the prepared
lossless sources. Native Linux x86-64 used three alternating pairs
and four Rayon threads on CPUs 0–3. The M1 Max used five admitted
pairs per fixture with default threads and discarded ten attempts.
The ratios compare the released-reference build with its baseline.

| Fixture | Linux peak RSS | macOS peak RSS | macOS wall |
| --- | ---: | ---: | ---: |
| coffee VP8L | 0.906× | 0.959× | 1.003× |
| photopea-ui VP8L | 0.778× | 0.830× | 0.998× |
| mm-logo-alpha VP8L | 0.624× | 0.684× | 1.000× |

Each macOS wall range crossed 1.00. The Linux capture measured RSS
without wall timing. All 30 native optimizer and codec-boundary tests
passed.

### Fixed-budget scored optimize batch

The first two batch captures used native Linux x86-64 on a Ryzen 9950X,
pinned to CPUs 0–3 with default codec threading. Each capture retained
five paired rounds at one and two image workers, with no discarded
rounds. Both tools optimized the prepared `coffee-vp8l.webp` and
`ui-text-21-vp8.webp` sources at score 95. The verifier accepted all 80
timed outputs. Every img batch published 345,298 bytes and every
reference batch published 342,122 bytes. Both kept the UI source
byte for byte. Only the reference reduced the coffee source, from
339,206 to 336,030 bytes, with an exact decoded match.

| Admission cap | Image workers | Successful images/s, img / reference | Peak RSS, img / reference |
| --- | ---: | ---: | ---: |
| 400 MiB | 1 | 0.69 / 0.88 | 111 / 66 MiB |
| 400 MiB | 2 | 0.69 / 0.87 | 112 / 66 MiB |
| 768 MiB | 1 | 0.67 / 0.86 | 112 / 66 MiB |
| 768 MiB | 2 | 0.68 / 1.06 | 112 / 103 MiB |

Throughput is the median per-batch successful count divided by wall
time. Peak RSS is the maximum across the five processes per tool and
worker count. The 400 MiB cap admits either fixture individually.
The 768 MiB cap admits both together, and two workers improved the
reference's throughput in that capture. The two-fixture result covers
one score floor and one host.

To reproduce, prepare the two named sources with cwebp 1.6.0 and run the
`webp95` batch command at `4ea1194` with `taskset -c 0-3`. Use the
`dist` binaries, five kept rounds, and `IMG_MEMORY_BUDGET=419430400` or
`805306368`. On this host, the img `--verbose` preflight and reference
batch JSON confirmed the requested cap. Use the independent score
verifier built from `benchmarks/codecs/verify.rs`. [Batch command and preparation](../BENCHMARKS.md#running-benchmarks)

#### Development batch coverage

Both tools completed all 26 prepared sources at score 95 on native
Linux x86-64 with CPUs 0–3, two workers, and a 4 GiB admission cap.
The independent verifier accepted all 52 outputs. Img wrote
8,601,818 bytes and the reference wrote 8,618,810 bytes. Img was
smaller on four inputs and matched on 14, including every VP8
source. Eight VP8L sources still exceeded the reference's size.

| Prepared VP8L source | Img bytes | Reference bytes |
| --- | ---: | ---: |
| camera | 126,604 | 123,720 |
| chelsea | 159,906 | 159,700 |
| coffee | 339,206 | 336,030 |
| mm-logo-alpha | 24,722 | 23,696 |
| photopea-ui | 30,052 | 28,792 |
| synthetic-04 | 4,576 | 4,308 |
| synthetic-12 | 2,872 | 2,762 |
| texture-18 | 195,204 | 193,158 |

For this check, use the `4ea1194` dist binaries with
`IMG_MEMORY_BUDGET=4294967296` and the same commands as `webp95`.
Run each tool once on the full prepared directory with separate
output directories. Pass every published source and destination
pair to `verify` at 95. Four earlier full-matrix rounds overlapped
builds and were discarded. This separate coverage check provides
output and admission evidence. Full-matrix throughput remains open.

### Reference tooling across platforms

The official Linux ARM64 libwebp 1.6.0 tools ran in the Alpine ARM64
guest. The three `-z 1 -exact` reference encodes of coffee, large and
mm-logo-alpha produced matching sizes and decoded RGBA bytes on Linux
ARM64 and macOS ARM64. This check used the reference tools and did not
measure wall time. [Pinned reference downloads](https://developers.google.com/speed/webp/download)

The scored optimize smoke also ran on Linux ARM64. Use the pinned
Dockerfile on an ARM64 host and build the `dist` img and in-process
reference from `f6fde47` with four Cargo build jobs. The coffee and UI
batch at score 95 with two workers and a 400 MiB cap produced the same
winner hashes as x86-64. The pinned ARM64 dwebp confirmed the
reference's 336,030-byte coffee winner decoded exactly to the source.

The Linux ARM64 pilot kept five pairs in the Alpine guest on the
M1 Max, pinned to guest CPUs 0–3 with default codec threads. All 20
timed outputs matched the checked smoke hashes. At two image workers,
median successful throughput was 0.58 images/s for img and 0.62 for
the reference. Maximum whole-process RSS was 108 MiB and 66 MiB.
The paired wall ratios ranged from 1.053× to 1.168×.

Reproduce with the same binaries, sources, cap and commands as the
smoke. Put `perf-gate-ready` on the guest PATH with procps, expose the
guest process table for build-overlap checks, and alternate tool order
across five admitted pairs. Compare each completed output's SHA-256
to its separately verified smoke result.

### Scored convert with the combined reference

The first paired scored-convert capture used one thread on the Apple M1
Max. Five alternating rounds completed all 30 records on coffee. One
earlier capture overlapped a build and was discarded. All 30 timed outputs
matched the checked untimed outputs byte for byte.

| Score floor | Median img wall | Median cwebp-search wall | Paired wall ratio range | Median paired peak child RSS ratio |
| ---: | ---: | ---: | ---: | ---: |
| 80 | 1.021 s | 4.255 s | 0.239–0.241× | 1.144× |
| 90 | 8.398 s | 4.253 s | 1.966–2.034× | 3.340× |
| 95 | 8.392 s | 4.257 s | 1.964–1.980× | 3.325× |

Coffee exposes a high-score lossless workflow deficit even when both
outputs have the same score. This capture measures peak encoder-child RSS.
The optimize captures above measure whole-process RSS and batch admission.

An admitted Time Profiler capture of the selected encoder on
`mm-logo-alpha.png` at direct L1 and one Rayon thread reproduced the
24,722-byte output. Of 26,974 target-process samples, `find_candidates`
accounted for 41.8% of leaf weight and cross-color transform source frames
accounted for 17.8%. This profile covers one encode and ranks work on the
large alpha fixture. [Profile reproduction](#current-encoder-profiles)

### Cross-color buffer ownership trial

The trial moves cached cross-color buffers into the final search after
entropy and coverage scoring completes. The scoring stage retains its
existing cache reads. Final search takes the entry on a hit and skips
cache insertion on a miss. Apply the ownership change to both serial
and Rayon evaluation at `63648b4`.

At direct L1 with default threads on the M1 Max, five admitted pairs
per fixture reproduced the exact baseline bytes on all seven fixtures.
Seven attempts were discarded for host load. The candidate-to-baseline
geometric mean of paired medians was 0.918 [0.879, 0.954] for peak RSS
and 1.007 [1.002, 1.018] for wall, with 95% intervals over fixtures.
Peak RSS fell 13.3% on large and 12.9% on mm-logo-alpha. The largest
wall increase was 3.7% on photopea-ui. The trial remains unadopted
pending the wider effort and platform checks.

Native Linux passed the alloc-only build, 374 lossless tests with
4,096 property cases, and 932 Rayon and oracle tests. The deeper effort
replay covers fixtures that can allocate the cross-color cache. At L6
and L9, large and mm-logo-alpha exceed the cache's pixel budget and
therefore use the same uncached path in both builds.

The default-thread macOS replay held five admitted pairs in each of 16
cases across L1, L6 and L9. Every output matched the corresponding
baseline bytes. Photopea-ui L9 remains open after repeated post-run load
rejections. At L6, camera's paired median wall was 1.080× with a
0.939–1.094× range and 0.938× peak RSS. Photopea-ui's paired median wall
was 0.993× with a 0.892–1.171× range and 0.893× peak RSS. The mixed wall
results leave the ownership change unadopted.

### Borrow packed RGBA during encode

The trial uses `StillImage::sample_bytes` in the WebP encoder adapter.
It borrows packed RGBA and expands RGB or gray input into owned RGBA.
The candidate passed all seven native WebP integration tests.

Three fresh-process pairs on native Linux x86-64 pinned CPUs 0–3.
Fast quality 75 and Fast lossless produced byte-identical files
across all 36 encodes. The ratios compare candidate and baseline
median peak RSS. This capture contains no wall results.

| Fixture | Quality 75 peak RSS | Lossless peak RSS |
| --- | ---: | ---: |
| coffee | 1.023× | 0.994× |
| mm-logo-alpha | 0.905× | 0.998× |
| photopea-ui | 0.826× | 0.978× |

The macOS ARM64 comparison retained five alternating pairs for each
fixture and setting. Five attempts were discarded for host load. Every
encoded file matched its baseline SHA-256. These are medians of paired
ratios on the M1 Max, using Fast with default threads.

| Fixture | Quality 75 wall | Quality 75 peak RSS | Lossless wall | Lossless peak RSS |
| --- | ---: | ---: | ---: | ---: |
| coffee | 1.026× | 0.999× | 1.077× | 0.983× |
| mm-logo-alpha | 0.998× | 0.911× | 1.000× | 0.981× |
| photopea-ui | 1.005× | 0.829× | 0.998× | 0.984× |

The coffee wall results included a 3.461× quality pair. Its lossless
pairs ranged from 0.863× to 1.115×. The trial establishes memory savings
on the large RGBA cases. The encoder now uses the borrowed accessor.

### Shorter lossless match search at low effort

The trial changes `effective_chain_cap` at `0522839`. For streams of at
least `DEEP_CHAIN_MIN_PIXELS`, use the smaller of `MAX_CHAIN_OPTIMAL`
and twice the effort's `breadth_cap`. This takes the large-stream cap from
256 to 128 at levels 1 and 2. Deeper levels keep the 256-hop cap.

Native Linux x86-64 ran `img convert --lossless --effort fast` on CPUs
0–3 against `cwebp -z 1 -exact -mt` from libwebp 1.6.0. Compare
`large.png` from `benchmarks/corpus/generated` and `mm-logo-alpha.png`
and `photopea-ui.png` from `benchmarks/corpus/validation`. All three tools produced identical
RGBA8 PAM bytes for each input when independently decoded with `dwebp`.

| Fixture | Baseline bytes | Trial bytes | cwebp bytes |
| --- | ---: | ---: | ---: |
| large.png | 4,358 | 8,080 | 13,442 |
| mm-logo-alpha.png | 24,722 | 24,722 | 24,624 |
| photopea-ui.png | 31,508 | 31,508 | 35,856 |

The logo and UI encodes matched the img baseline byte for byte. The gradient
grew by 3,722 bytes and remained within the cwebp size bound. The logo
still exceeds that bound by 98 bytes. The native size capture was untimed.

On the Apple M1 Max, Fast lossless at default threads retained five
alternating pairs per fixture. Fifteen attempts failed the host load
gate. The output sizes matched the native capture and dwebp decoded
both outputs to the same RGBA. The ratios compare trial and baseline.

| Fixture | Median wall | Paired wall range | Median peak RSS |
| --- | ---: | ---: | ---: |
| large.png | 0.772× | 0.767–0.826× | 0.995× |
| mm-logo-alpha.png | 0.816× | 0.811–0.819× | 1.000× |
| photopea-ui.png | 0.771× | 0.647–0.793× | 1.002× |

The separate direct L1 check restored the 13 prepared development
originals to RGBA8. Compared with the baseline sizes, only large
changed. The 8-megapixel photograph stayed at 6,833,190 bytes against
cwebp's 7,113,156. Independent dwebp recovered the exact samples for
all 13 streams. The trial stays isolated while deeper effort checks
establish whether they need to retain the shorter-chain candidate.

Build Webpkit with `work-count`, decode the inputs to RGBA8 before
resetting the counters, then encode once with `Effort::level(1)`.
For large, `match_hop` fell from 2.812 billion to 1.460 billion and
`match_compare` from 9.278 billion to 5.457 billion. Match hops fell
37.3% on mm-logo-alpha and 41.2% on photopea-ui, with identical bytes.
Optimal parse counts stayed fixed and all three L6 controls reproduced
their counters and bytes.

A follow-up at `7bf2993` capped the large-stream walk at 128 hops
at every effort level. Native Linux x86-64 encoded the prepared VP8L
sources for the gradient, alpha logo, and Photopea UI at levels 1, 6,
and 9. The same `-z N -exact -mt` cwebp encodes served as references.
All 18 files independently decoded to the source RGBA. The candidate
sizes were nonincreasing by effort on all three fixtures.

| Fixture | L6 trial / cwebp bytes | L9 trial / cwebp bytes |
| --- | ---: | ---: |
| large | 8,080 / 6,124 | 7,784 / 4,668 |
| mm-logo-alpha | 24,722 / 25,886 | 24,572 / 23,696 |
| photopea-ui | 31,944 / 30,052 | 31,682 / 28,792 |

The fixed 128-hop cap missed the deeper-rate gates. The encoder
keeps the 256-hop cap for large streams.

### Reuse the lossless match chain

Large lossless streams re-key the greedy parser's previous-position
array in place for the four-pixel hash. The optimal parse and its
repricing passes share that chain. The candidate order remains the
same. A regression test checks every chain entry on either side of
the 1 Mi-pixel threshold.

Build the `dist` binaries at `606e7d8` and `f6fde47`. Run
`img convert INPUT --format webp --lossless --effort fast -o OUTPUT`
with default codec threads. Use the frozen generated gradient,
validation alpha logo, and qualification `photo-01.jpg`. On the M1
Max, five admitted pairs per fixture produced byte-identical WebP
files and independent `dwebp -pam` decoding matched within every
pair. One attempt overlapped a build and one failed the load gate.
Ratios compare the reused-chain build with the separate-chain baseline.

| Fixture | Median wall | Paired wall range | Median peak RSS | Output bytes |
| --- | ---: | ---: | ---: | ---: |
| large.png | 0.990× | 0.979–0.992× | 0.902× | 4,358 |
| mm-logo-alpha.png | 0.997× | 0.990–1.090× | 0.884× | 24,722 |
| photo-01.jpg | 0.986× | 0.984–1.025× | 0.971× | 6,851,884 |

The gradient and alpha logo both reduced peak RSS across every pair.
The photo's paired RSS ratios ranged from 0.942× to 1.012×.
The three workloads retain their existing bytes and still need
independent cwebp parity qualification.

In three interleaved memory-only pairs per fixture on native Linux
x86-64 CPUs 0–3, the median peak RSS ratios were 0.904× for large and
0.902× for the alpha logo. Both matched the baseline WebP bytes and
independently decoded RGBA. These runs supply no wall measurements.

### Skip failed guards in consecutive match runs

Two trials at `309f175` preserve the optimal match search's
candidate order, distances and logical hop budget. The first
packs the length of a consecutive chain run into spare index
bits. When the current guard fails, it scans up to 15 adjacent
guard samples and resumes at the nearest hit. The second also
stores counts of adjacent equal samples and jumps across a run
of failed guards without scanning its samples.

The short-scan trial kept five default-thread pairs per fixture
on macOS ARM64 and Linux x86-64 CPUs 0–3. macOS used Fast lossless
via the CLI. Linux used the prepared RGBA inputs and encoded at
explicit level 1. All 60 timed outputs matched their baselines
byte for byte. Independent dwebp decoding matched the source
RGBA. The wall ratios below are paired medians.

| Fixture | Short scan / baseline on macOS | Short scan / baseline on Linux x86-64 |
| --- | ---: | ---: |
| large | 1.069× | 1.070× |
| mm-logo-alpha | 0.853× | 0.925× |
| photopea-ui | 0.821× | 0.788× |

Peak RSS stayed within 1% of baseline in those cells. The
longer-jump trial reproduced the gradient's bytes across five
macOS pairs and took 1.137× the baseline wall time. The gradient
regressions keep both skip variants out of the encoder.

### Key repeated pixels by run length

At `309f175`, change the large-stream optimal hash chain to key
runs of four or more repeated pixels by color and forward run
length, capped at 4,096. Keep the four-pixel hash for other
positions. Check the immediately preceding pixel separately so
a flat run can still use a distance-one copy. All effort levels
use the same key policy for streams of at least 1 Mi pixels.

On native Linux x86-64 CPUs 0–3, decode the prepared VP8L inputs
to RGBA8 PAM, encode them with explicit Webpkit effort levels,
and encode the same inputs with `cwebp -z N -exact -mt`.
Independent dwebp decoding reproduced the source RGBA in all 22
outputs. This size check collected no timings.

| Fixture | Level | Trial bytes | cwebp bytes |
| --- | ---: | ---: | ---: |
| large | 1 | 3,790 | 13,442 |
| large | 6 | 3,790 | 6,124 |
| large | 9 | 3,742 | 4,668 |
| mm-logo-alpha | 1 | 24,344 | 24,624 |
| mm-logo-alpha | 6 | 24,344 | 25,886 |
| mm-logo-alpha | 9 | 23,848 | 23,696 |
| photopea-ui | 1 | 30,532 | 35,856 |
| photopea-ui | 6 | 30,532 | 30,052 |
| photopea-ui | 9 | 30,186 | 28,792 |
| photo-01 | 1 | 6,833,190 | 7,113,156 |
| coffee | 1 | 346,116 | 355,726 |

The trial met the level-1 size bound on all five fixtures. On
the three fixtures tested at all levels, size stayed flat or
fell with effort. The logo still missed the level-9 size bound,
and Photopea missed it at levels 6 and 9.

A fresh single-thread work-count comparison on the level-1
gradient reduced `match_compare` from 9,277,816,156 to
5,499,552,220. `match_hop` fell from 2,811,784,115 to
2,746,286,334. Both runs made 16,777,216 optimal DP steps.
The baseline wrote 4,358 bytes and the trial wrote 3,790.

Five admitted default-thread level-1 gradient pairs on each
host reproduced those sizes with exact decoded samples. Native
Linux x86-64 used the direct PAM harness on CPUs 0–3. macOS used
the Fast lossless CLI. Median trial-to-baseline wall ratios were
1.039× on Linux and 1.049× on macOS. The paired ranges were
0.995–1.048× and 1.042–1.054×, respectively. Peak RSS was
approximately unchanged. The macOS measurement used a fresh
Cargo target and the executable reported by Cargo. An earlier
run reused the jump trial's executable and was discarded.
The verified macOS build took 1.173× baseline wall and 1.099×
peak RSS on the alpha logo. Photopea crossed 1.00× within its
paired wall range. All 30 macOS outputs reproduced the source
RGBA. The run-keyed trial stays isolated.

### Apply match coverage to narrow large-image searches

At `309f175`, collect the existing match-coverage estimate for
every candidate family above the 1 Mi-pixel threshold, including
narrow effort bands. Apply the existing 15% coverage band to
each breadth's selected tasks, then union the surviving families
across effort levels as before. The raw floor and palette remain
eligible.

At explicit level 1 on native Linux x86-64, the four large
development inputs reproduced the baseline WebP files byte for
byte and matched the source RGBA under dwebp. The inputs are the
gradient, alpha logo, Photopea UI and `photo-01`. The existing
98-byte alpha-logo gap to `cwebp -z 1 -exact` remains open.

The single-thread gradient's `optimal_dp_step` count fell from
16,777,216 to 14,680,064, removing one full 2,097,152-pixel pass.
`match_hop` fell from 2,811,784,115 to 2,717,098,004. The extra
coverage estimate also costs work.

Each fixture had five admitted pairs per host with tool order alternating
across pairs and default Rayon threading. macOS ARM64 ran CLI Fast
lossless convert from PNG. Linux x86-64 ran direct level 1 encode from
prepared PAM on CPUs 0–3. All 60 timed files were byte-identical to their
preflight outputs, verified with dwebp. Ratios are trial over baseline at
`309f175`. The macOS run discarded three pairs for host load. The Linux
run discarded 18 for host load or overlapping builds.

| Host | Fixture | Median wall | Wall range | Median peak RSS | Peak RSS range |
| --- | --- | ---: | ---: | ---: | ---: |
| macOS ARM64 | Gradient | 0.996 | 0.898–1.002 | 0.860 | 0.858–0.865 |
| macOS ARM64 | Alpha logo | 0.994 | 0.954–1.001 | 0.660 | 0.659–0.662 |
| macOS ARM64 | Photopea UI | 1.012 | 0.937–1.072 | 0.996 | 0.994–1.006 |
| Linux x86-64 | Gradient | 1.012 | 0.959–1.053 | 0.936 | 0.929–0.999 |
| Linux x86-64 | Alpha logo | 0.839 | 0.831–0.893 | 0.877 | 0.852–0.877 |
| Linux x86-64 | Photopea UI | 1.027 | 0.941–1.189 | 1.000 | 0.999–1.001 |

Peak RSS fell for the gradient and alpha logo. The Linux alpha logo was
faster in every admitted pair. The single-thread alpha-logo run removed
three of eight full DP passes (37,779,152 to 23,611,970 steps). Photopea UI
had identical match-hop, match-comparison and DP-step counts, so the
coverage calculation did not remove any VP8L matching or parse work on
that fixture.

At levels 6 and 9, Linux x86-64 trial outputs for the gradient, alpha
logo and Photopea UI also matched the baseline bytes and decoded
pixels exactly. Sizes are whole WebP files.

| Fixture | Level 6 img | `cwebp -z 6 -exact` | Level 9 img | `cwebp -z 9 -exact` |
| --- | ---: | ---: | ---: | ---: |
| Gradient | 4,358 | 6,124 | 3,980 | 4,668 |
| Alpha logo | 24,722 | 25,886 | 24,572 | 23,696 |
| Photopea UI | 31,508 | 30,052 | 31,152 | 28,792 |

The threshold test passed in serial and Rayon builds. Keep the trial
isolated while Photopea's wall result remains unresolved. The deeper
rate comparisons retain the baseline's open alpha-logo and Photopea
size gaps.

### Borrow the literal-only candidate pixels

At `b1a676a`, pass the existing ARGB slice through the literal-only
histogram and output walks via an iterator. Keep parsed token slices for
the backreference candidates and apply the same literal path to the
nested transform grids. The focused VP8L suite passed 112 tests with
Rayon, including a comparison of histograms and emitted bytes against
explicit literal tokens at every cache size. The alloc-only check passed.

The gradient had five admitted alternating pairs on each of the same
host and tool boundaries as the transform-pruning trial. Every timed
file was 4,358 bytes and byte-identical to its pixel-exact dwebp
preflight output. Linux x86-64 median wall was 1.085× baseline
(1.027–1.118), with median peak RSS 0.999× (0.931–1.078). macOS
ARM64 median wall was 0.993× (0.989–1.008), with median peak RSS
1.005× (0.996–1.011). The Linux wall regression ended the trial
after the completed gradient pairs.

### Share the floor's optimal match walk

At `cb68b2b`, for images of at least 1 Mi pixels, run the raw and
subtract-green floor's first optimal parse in one backward walk.
Subtract-green preserves pixel equality. Both parses consume the
raw quad-hash chain and the same match lengths and distances, while
each retains its own greedy seed, entropy costs and chosen tokens.
Using the raw chain for subtract-green can change which hash
collisions consume its hop budget.

Linux x86-64 level 1 outputs for the gradient, alpha logo, Photopea
UI and `photo-01` matched baseline bytes and decoded source RGBA
exactly, including hidden RGB. The focused Rayon suite passed 112
tests. Its shared-walk property checked both token lists against
independent parses using the same chain. The alloc-only check passed.

Each row uses five admitted pairs with the same tool boundaries as
the transform-pruning trial and dwebp-verified output. Ratios are
trial over baseline.

| Host | Fixture | Median wall | Wall range | Median peak RSS |
| --- | --- | ---: | ---: | ---: |
| macOS ARM64 | Gradient | 1.001 | 0.997–1.002 | 1.006 |
| macOS ARM64 | Alpha logo | 0.995 | 0.992–0.999 | 0.999 |
| macOS ARM64 | Photopea UI | 1.050 | 0.943–1.077 | 1.004 |
| Linux x86-64 | Gradient | 0.986 | 0.965–1.011 | 1.000 |
| Linux x86-64 | Alpha logo | 0.929 | 0.907–1.081 | 1.001 |

Sharing the floor walk did not produce a material improvement on
the macOS development cases or the Linux gradient. The macOS
Photopea and Linux alpha-logo wall ranges crossed baseline. The
Linux Photopea run was stopped after repeated build-overlap and
host-load rejections so the host could screen the next candidate.

### Size single-group candidates before writing tokens

At `cb68b2b`, serialize the VP8L and Huffman headers and compute
the exact remaining bits from the symbol counts, emitted prefix
lengths and accumulated copy extras. Round up to whole bytes
before comparing candidates. Emit only the smallest of the initial
literal and greedy candidates, with the original order breaking
ties. Later single-group candidates skip token emission when
they cannot replace either winner. The meta-Huffman search
keeps its original candidate order.

The focused Rayon suite passed 112 tests, including a property
checking predicted lengths and bytes against direct emission.
The alloc-only check passed. macOS ARM64 CLI Fast lossless had
five admitted alternating pairs on each fixture. All 30 timed
streams were byte-identical to the baseline and to the independently
decoded preflights. Two attempted pairs failed the load gate.

| Fixture | Median wall | Wall range | Median peak RSS |
| --- | ---: | ---: | ---: |
| Gradient | 0.988 | 0.964–1.019 | 1.007 |
| Alpha logo | 0.983 | 0.969–0.989 | 1.000 |
| Photopea UI | 0.986 | 0.981–0.995 | 1.001 |

The alpha logo and Photopea were slightly faster in every admitted
pair. The gradient wall range crossed baseline and its peak RSS
rose by less than 1% at the paired median. On Linux x86-64 CPUs
0–3, five admitted direct level 1 gradient pairs produced the same
4,358-byte outputs. The trial's median wall ratio was 1.113
(1.061–1.135) and its median peak RSS ratio was 1.001. The Linux
wall regression ended the trial after those pairs.

### Keep the shallow and deep search in one match walk

At `8848816`, use 128 hops for images of at least 1 Mi pixels at
effort levels 0–2. Higher levels walk 256 hops and record where
the short prefix ends in each position's match list. Separate
cost rings keep the 128-hop and 256-hop token choices. Both use
the original greedy seed. The deeper effort still considers
the short candidate without repeating its hash-chain walk.

On macOS ARM64, encode the three prepared RGBA inputs with
`Effort::level(1|6|9)` and the same default Rayon settings. Compare
against pinned libwebp 1.6.0 with `cwebp -z N -exact -mt`. Independent
dwebp decoded all 18 files to the original RGBA. Each cell shows
whole-file bytes for the trial and cwebp respectively.

| Fixture | Level 1 | Level 6 | Level 9 |
| --- | ---: | ---: | ---: |
| Gradient | 8,080 / 13,442 | 4,358 / 6,124 | 3,980 / 4,668 |
| Alpha logo | 24,722 / 24,624 | 24,722 / 25,886 | 24,572 / 23,696 |
| Photopea UI | 31,944 / 35,856 | 31,508 / 30,052 | 31,152 / 28,792 |

All six level 6 and 9 trial files match the existing Linux
x86-64 baseline WebP SHA-256 digests. Sizes were nonincreasing
across the three tested efforts. The focused Rayon suite passed
112 tests, including a comparison against independent short and
long walks. The alloc-only build passed. On the macOS ARM64 CLI
Fast path, every fixture retained five alternating pairs against
the existing img build. Every timed file matched its dwebp-verified
preflight for the corresponding build. Ratios are trial over baseline.

| Fixture | Median wall | Wall range | Median peak RSS |
| --- | ---: | ---: | ---: |
| Gradient | 0.924 | 0.714–0.959 | 1.002 |
| Alpha logo | 0.827 | 0.725–0.856 | 0.999 |
| Photopea UI | 0.786 | 0.776–0.793 | 1.002 |

The Linux x86-64 gradient retained five direct level 1 pairs on
CPUs 0–3 with default codec threads. Its median wall ratio was
0.816 (0.779–0.832), and its median peak RSS ratio was 1.068
(0.936–1.076). Each trial output was 8,080 bytes and each baseline
output was 4,358 bytes. Both recovered the source RGBA.

The native alpha logo kept the baseline's 24,722-byte output
and exact RGBA. Five admitted pairs gave a median wall ratio of
0.842 (0.780–0.933) and a median peak RSS ratio of 1.000. Photopea
grew from 31,508 to 31,944 bytes and stayed within its cwebp size
bound. Its five admitted pairs gave a median wall ratio of 0.781
(0.704–0.842) and a median peak RSS ratio of 1.000. dwebp recovered
the source RGBA from both builds. All 15 native pairs reduced wall
time. The gradient's peak RSS and the deeper timing checks remain open.

On macOS ARM64, compare the short-walk CLI Fast candidate directly
with pinned `cwebp -z 1 -exact -mt` from the same input PNGs. Both
commands wrote WebP files inside the timed interval. All 30 timed
files matched their dwebp-verified preflights. Each fixture kept five
alternating pairs. Two attempted pairs failed the host-load gate.

| Fixture | Median wall ratio vs. cwebp | Wall range | Median peak RSS ratio | Trial / cwebp bytes |
| --- | ---: | ---: | ---: | ---: |
| Gradient | 10.17 | 9.93–10.23 | 9.75 | 8,080 / 13,442 |
| Alpha logo | 53.86 | 53.40–54.03 | 10.79 | 24,722 / 24,624 |
| Photopea UI | 58.85 | 58.34–59.72 | 10.44 | 31,944 / 35,856 |

### Combine the shorter walk with large-image transform pruning

At `7b7c7e8`, combine the shared shallow/deep walks with the
existing 15% match-coverage band on narrow large-image families.
Keep the lower-effort families through the existing union.

In five admitted Linux x86-64 direct level 1 gradient pairs on
CPUs 0–3, the combined trial's median wall ratio was 0.814
(0.787–0.820) and its median peak RSS ratio was 1.001
(0.936–1.002). The combined trial kept the shorter walk's
8,080-byte output and dwebp recovered the exact source RGBA.
The two trials were measured in separate runs against the same
img baseline. Broader timing and deeper byte checks are open.

The native alpha logo also kept the baseline's 24,722-byte output
and exact RGBA. Five admitted pairs gave median wall and peak RSS
ratios of 0.724 (0.717–0.769) and 0.876 (0.852–0.878). The logo's
98-byte level 1 gap to cwebp remains open.

The native Photopea median wall ratio was 0.842 (0.793–0.955)
and median peak RSS ratio was 1.001 (0.999–1.003). dwebp verified
the 31,944-byte trial files against the same source as the
31,508-byte baseline files. All 15 admitted native pairs
across the three fixtures improved wall time. Level 6 preserved
the existing bytes and exact RGBA on all three fixtures. Level 9
also preserved their existing bytes and exact RGBA.

### Compress nested lossless grids with short copies

At `7b7c7e8`, compare the literal stream with a distance-one and
previous-row RLE stream for nonconstant VP8L transform and entropy
grids. Compare the actual bit count before rounding to a file byte
boundary and keep literals on ties.

On macOS ARM64, direct levels 1, 6 and 9 recovered exact source RGBA
under dwebp. The gradient and alpha-logo sizes stayed the same at
all three efforts. Photopea fell from 31,508 to 31,504 bytes at levels
1 and 6, and from 31,152 to 31,118 bytes at level 9. The focused Rayon
suite passed 112 tests and the alloc-only build passed. The small
rate effect does not close the reference gaps.

The existing `dump_stream_structure` test, with `WEBPKIT_DUMP` set
to each VP8L file, locates the Photopea level 9 gap. The baseline
uses subtract-green, 19 Huffman groups and an 11-bit color cache.
Its headers through the end of the Huffman tables take 28,334 of
249,048 payload bits. The cwebp reference uses subtract-green,
13 groups and no cache. Its headers take 9,986 of 230,176 bits.
The remaining pixel payloads differ by 524 bits. For the alpha
logo at levels 1 and 9, cwebp uses a 256-entry palette and no cache,
while img's winner uses no transform and a 7-bit cache.

### Reduce cache and group overhead in meta-Huffman streams

On macOS ARM64, all trials below ran against the same prepared
Photopea UI RGBA and recovered it exactly with dwebp at direct
levels 1, 6 and 9. Whole-file sizes are in bytes.

| Trial | Level 1 | Level 6 | Level 9 |
| --- | ---: | ---: | ---: |
| Existing encoder | 31,508 | 31,508 | 31,152 |
| Extra cache-free greedy and initial DP shots | 31,508 | 31,508 | 31,152 |
| Merge a wide-cache group pair within 512 extra estimated bits | 31,374 | 31,374 | 31,086 |
| Cap floor and palette meta-Huffman caches at 8 bits | 31,038 | 31,038 | 30,728 |
| `cwebp -z N -exact -mt` | 35,856 | 30,052 | 28,792 |

For the cache-free shots, at `94d25cd` evaluate the existing
finest grid at cache size zero for the greedy and first DP streams
of the raw, subtract-green and palette families above 1 Mi pixels.
The alpha-logo sizes also stayed the same at all three efforts.
At `a41585d`, apply the 512-bit margin only when the green alphabet
includes more than 256 cache entries. The margin lowered the
level 9 group count from 19 to 9 and enlarged the pixel payload.
For the 8-bit cap, change only the meta-Huffman input cache size
in those same large floor and palette families. The level 9
header shrank by 10,548 bits while the pixel payload grew by
7,164 bits. Its 1,936-byte gap to cwebp remains open. These
are untimed rate screens.

With the 8-bit cap in place, add a 5-bit grid for the subtract-green
family at deep effort when the grid has at most 2,048 blocks and
is finer than the existing candidates. Photopea level 9 fell to
30,050 bytes, 1,102 below baseline and 1,258 above cwebp. dwebp
recovered exact RGBA. The chosen stream uses 20 groups and an
8-bit cache on the 1,800-block grid. Its pixel payload differs
from cwebp's by 616 bits. The trial did not measure wall or RSS
for the larger clustering job. Replacing the fine-grid shot's
cache with zero fell back to the 30,728-byte cap-eight winner.

In an untimed direct replay of the prepared Photopea PAM,
seed the 5-bit grid with eight entropy bins per channel.
Use subtract-green, greedy or optimal copies, cache bits 6
or 8 and merge allowances of 0, 128, 512 and 2,048 bits.
All 16 outputs recovered exact RGBA under dwebp. The
smallest file used optimal copies, an 8-bit cache and a
512-bit merge allowance. Its 31,454 bytes exceeded the
existing fine-grid result.

On the unbinned 5-bit grid with the 8-bit cache, rebuild
the prefixes for each candidate group merge and price
the serialized headers and symbol counts. Keep the
smallest actual file. The result changed from 30,050 to
29,968 bytes. Reassign blocks against those prefix
lengths before merging to reach 29,966 bytes. Reducing
the cache from eight to seven bits further reduced the
file to 29,872 bytes. Pinned dwebp recovered exact RGBA.
The cwebp size gap remains 1,080 bytes. These rate
screens do not measure wall time or RSS.

#### Reprice grouped copies and the entropy map

On the prepared Photopea PAM, price each token in the
Huffman group at its starting pixel. Price cache hits
from the preceding pixels and rebuild the group tables
after parsing. This reduced the best file to 29,764
bytes. Search every valid copy length for each retained
distance by taking the cheapest suffix within each
length prefix interval. The interval trial reached
29,210 bytes.

The 29,192-byte remapping trial spent 13,908 bits on
headers and tables against cwebp's 9,986. Its pixel
payload used 722 fewer bits. Encode the nested group map
with the smallest literal, run, greedy or optimal
stream. Reprice the code-length runs in the tables as
well. These changes brought the trial to 28,980 bytes.

With exact prefix prices, let a cache hit use an
ordinary literal when its four channels cost fewer
bits. The best trial used an unbinned 32-pixel group
grid, a seven-bit cache, three grouped reparses, a
74% literal weight, an eight-bit neighbor adjustment,
and reversed group IDs in the map. It wrote 28,814
bytes versus 28,792 for `cwebp -z 9 -exact -mt`.
Pinned dwebp recovered exact RGBA. Sharing suffix
interval costs across candidate distances reproduced
the 28,818-byte original-label stream byte for byte.

The reversed-label stream uses 16 groups, against
cwebp's 13. Its nested map and prelude save 310 bits
and its pixel payload saves 2,220 bits. The five prefix
tables per group cost 2,706 more bits in aggregate.
The remaining 22-byte gap is in table serialization.

Price merge candidates as the change in pixel-token bits plus
a multiplier on the change in serialized table bits. With the
previous merge eligibility rule, multipliers of 1.25, 1.50 and
2.00 reproduced the 28,814-byte result. A multiplier of 3.00
wrote 28,846 bytes. Apply the same weighting to the eligibility
test to allow more expensive intermediate merges. Multipliers
of 1.25 and 1.75 wrote 28,824 bytes, and 2.50 wrote 28,870.
All variants decoded to the exact source RGBA. The unweighted
merge still gives the smallest file in this screen.

#### Reuse match lists across grouped reparses

On the reversed-label Photopea configuration above, generate
ordered distance and length candidates once for the transformed
pixels. Store a packed list with per-position offsets and
reuse it in all three grouped passes. Limit the scratch lists
to 64 MiB and fall back to the existing match-chain walk when
they exceed that limit. The Photopea cache reserved about 23 MiB.

Measure the original grouped trial, the match-list version and
`cwebp -z 9 -exact -mt` on the same packed RGBA PAM on macOS
ARM64 at default threads. Rotate the order across five admitted
rounds. Two attempts failed the post-run load check. The img
variants produced identical WebPs, and dwebp recovered the
source PAM from every distinct output.

| Encoder | Median wall | Median peak RSS | Bytes |
| --- | ---: | ---: | ---: |
| Grouped reparse | 4.487 s | 71.9 MiB | 28,814 |
| Reused match lists | 3.153 s | 89.4 MiB | 28,814 |
| cwebp | 0.834 s | 159.9 MiB | 28,792 |

The cached trial's paired wall ratio to the original was 0.713
(range 0.653–0.716). Its paired peak RSS ratio was 1.244
(range 1.209–1.246). It still took 3.794× cwebp's wall time
(range 2.734–3.826) and produced a 22-byte larger file.

#### Share the match list with the seed parse

The Photopea seed and grouped parsers use the same prepared
four-pixel hash chain and candidate cap. Build the bounded match
list before the seed parse and keep it for the grouped passes.
If it exceeds the cap, keep the chain and walk it for each parse.

Repeat the three-pass comparison on macOS ARM64 with five
admitted rounds and one post-run load rejection. Every img
output matched the 28,814-byte stream and dwebp recovered exact
RGBA for both tools. Sharing the list reduced median wall from
3.189 s to 2.524 s and median peak RSS from 89.2 to 85.7 MiB.
The paired wall ratio against caching only the grouped passes
was 0.788 (range 0.733–0.799). Against cwebp, the paired
wall and peak RSS ratios were 3.022 and 0.538.

One grouped pass reproduced the three-pass file byte for byte.
With one pass, neighbor adjustments of six or seven bits gave
the smallest files in the 0–9 bit screen at 28,810 bytes.
They decoded to exact RGBA and were 18 bytes larger than the
cwebp file. Three passes at six bits produced the same file.

#### Keep unchanged merge costs between exact merges

At one grouped pass and a six-bit neighbor adjustment, store
the encoded delta for every pair of groups. After a merge,
discard the removed group's row and column and reprice only
pairs containing the surviving histogram. Keep the original
row order for ties.

All five admitted macOS ARM64 rounds produced the same 28,810
bytes with both builds, and dwebp recovered the source RGBA.
Median wall fell from 1.620 s to 1.355 s, a paired ratio of
0.837 (range 0.836–0.842). Median peak RSS was 85.8 and
86.0 MiB, respectively. The same cwebp runs took a median
0.830 s and used 160.0 MiB. Rotating the reversed group
labels, mapping them in reflected Gray order, or ordering
them by frequency and table costs did not improve the size.

#### Build the shared match list in parallel

Partition backward match discovery into power-of-two pixel
ranges. Start each range with its own empty distance memo and
keep the complete source and hash chain available to every
range. Divide the 64 MiB list budget among the ranges and
fall back to chain walks if a range exceeds its share.
The macOS trial used seven ranges. It reproduced the same
2,711,562 candidates, reserved 20.9 MiB for the lists, and
emitted the byte-identical 28,810-byte file.

Across five admitted default-thread rounds, the paired wall
ratio against the serial match list was 0.606 (range
0.602–0.613). Median peak RSS was 89.5 MiB with parallel
discovery, 85.0 MiB with serial discovery, and 159.6 MiB for
cwebp. The paired wall ratio against cwebp was 1.003 (range
0.983–1.014), leaving wall parity unresolved at this operating
point. The parallel output decoded to exact RGBA.

#### Try reverse symbol order for Huffman ties

Build both the ordinary tree and the tree with the input
alphabet reversed, then restore the reversed tree's code
lengths to the original symbol order. Try both orders for
the original and RLE-perturbed counts. Keep the assignment
with the lowest sum of symbol and serialized header bits,
using the existing assignment on ties. Use that selection
for prefix pricing and emission at one grouped pass.

This wrote 28,804 bytes with exact dwebp output. Using two
initial code-length tokenizations for header repricing, one
of them all literals, grew the final file to 28,844 bytes
when combined with reversed ties. The reversed-tie rate
screen was untimed.

#### Reprice alternate headers only during emission

Keep the existing costs for remapping and group merge decisions.
When writing the stream, compare the ordinary prefix tree with
the reversed-tie tree. Compare the usual code-length token plan
with one repriced from a seed of literal code lengths. Set the
unseen code-length symbol price to five bits in that second
seed. Use one grouped pass, six bits of neighbor adjustment,
parallel match discovery, and cached exact merge costs.

Five admitted macOS ARM64 rounds verified all outputs in dwebp.
The alternate headers wrote 28,794 bytes versus cwebp's 28,792.
Median wall was 0.942 s versus 0.835 s, with a paired ratio of
1.133 (range 1.129–1.139). Median peak RSS was 89.5 MiB versus
160.0 MiB, with a paired ratio of 0.560 (range 0.548–0.567).
The 28,810-byte img control took a median 0.826 s in the same
rounds. Trying additional trimmed zero tails did not reduce
the file further.

Read the packed matches directly while pricing copies instead
of expanding each list into a temporary distance-length vector.
Five more admitted rounds preserved the same 28,794 bytes.
The paired wall ratio against the expanded-list control was
0.978 (range 0.952–0.994). Against cwebp, the wall ratio was
1.127 (range 1.120–1.130) and the peak RSS ratio was 0.550
(range 0.546–0.555).

Skip costing alternate Huffman lengths that equal the current
best assignment. The packed parser with this change preserved
all 28,794 bytes in five admitted rounds. Its paired wall
ratios were 0.967 against the pre-packed header build (range
0.938–0.971) and 1.100 against cwebp (range 1.094–1.102).

Memoizing already-written headers by code lengths, capped at
512 entries per image, preserved the file in default-thread
and single-thread exact checks. In five admitted default-thread
rounds it took 1.177 s against 1.202 s for its same-build
control and 0.846 s for cwebp. The control itself was slower
than in the earlier header comparison. Keep this memo out of
the candidate and investigate the emitter's added work separately.

Replacing the sparse suffix minima table with a circular
segment tree passed the wraparound minima test and preserved
the 28,810-byte control in every timed run. It raised paired
wall time to 1.482× (range 1.480–1.486) across five admitted
rounds. Keep the sparse table for this search.

#### Re-emit only the winning grouped stream

Select the smallest grouped candidate with the original tables.
Retain its tokens and group plan, then try alternate Huffman
headers once and keep the smaller stream. On Photopea this
reproduced the 28,794-byte file byte for byte.

Five admitted default-thread macOS ARM64 rounds verified the
same output with dwebp. Median wall fell from 0.938 s when
every candidate tried alternate headers to 0.853 s with one
re-emission. The paired ratio was 0.909 (range 0.887–0.920).
Against cwebp the paired wall ratio was 1.005 (range
0.986–1.006) and the peak RSS ratio was 0.558 (range
0.553–0.569). The two-byte size gap and wall parity stay open.

Testing up to four finalists, pricing actual serialized
headers, rotating symbol order for Huffman ties, and seeding
code-length repricing with separate zero and nonzero run
plans did not improve the 28,794-byte result.

Run `img optimize --score 95 --effort fast -j 1` on
`photopea-ui-vp8l.webp` from the frozen batch inputs at a
4 GiB admission budget. The trial published the same
28,794-byte file from the 30,052-byte input at score 100.
Independent dwebp decoding reproduced exact RGBA.

#### Measure the published Photopea workflow

Run the same trial with the exact group merge cache enabled
on macOS ARM64 with the frozen in-process cwebp search, one
worker and a 4 GiB admission budget. Both
tools completed all five admitted pairs. The two retained
files passed the exact RGBA check and covered all ten timed
outputs. Use a regular copy of the input for this comparison.

| Tool | Median wall | Maximum peak RSS | Output bytes |
| --- | ---: | ---: | ---: |
| img Fast optimize | 1.676 s | 135 MiB | 28,794 |
| Frozen cwebp search | 1.521 s | 251 MiB | 28,792 |

The paired wall ratio was 1.104 (range 1.095–1.122) and the
paired peak RSS ratio was 0.537 (range 0.534–0.538).
The earlier cache-off run had the same file and a paired
wall ratio of 1.271 (range 1.267–1.293).

#### Repeat the direct trial on native x86-64

Use CPUs 0–3 on the native Linux host and the same prepared
RGBA PAM. Run the winner-only img configuration with the
exact group merge cache in both thread modes. Compare with
pinned cwebp 1.6.0 at `-z 9 -exact`. Add
`-mt` at default threads and set `RAYON_NUM_THREADS=1` for the
img single-thread comparison.

Five admitted pairs in each mode reproduced the macOS file
hashes and exact RGBA. The img and cwebp files were 28,794 and
28,792 bytes in both modes. The paired ratios are img / cwebp.

| Threads | Wall ratio and range | Peak RSS ratio and range |
| --- | ---: | ---: |
| Default | 1.675 (1.659–1.691) | 0.713 (0.702–0.718) |
| Single | 1.344 (1.339–1.355) | 1.191 (1.169–1.204) |

The earlier cache-off runs wrote the same files. Their paired
wall ratios were 2.350 at default threads and 1.699 at one
thread.

#### Rank merged candidates using their exact sizes

Reuse the summed Huffman group cost from each exact merge and
add the copy extra bits plus the written prelude, including
the entropy map. Round up to the payload byte length and keep
the original ordering on ties. Emit pixel tokens only when
the selected merged candidate is finalized. The size check
agreed with serialization for all 15 merged candidates on
macOS ARM64 and native Linux x86-64.

Five admitted pairs per row preserved the exact 28,794-byte
img file and the 28,792-byte cwebp file. Linux used CPUs 0–3.
One default-thread Linux attempt overlapped a build.

| Host and threads | Wall vs same-build control | Wall vs cwebp | Peak RSS vs cwebp |
| --- | ---: | ---: | ---: |
| macOS ARM64 default | 0.944 (0.942–0.947) | 0.945 (0.943–0.971) | 0.562 (0.558–0.572) |
| Linux x86-64 default | 0.947 (0.922–0.959) | 1.591 (1.575–1.678) | 0.713 (0.711–0.717) |
| Linux x86-64 single | 0.954 (0.951–0.989) | 1.308 (1.280–1.322) | 1.182 (1.178–1.202) |

The table shows medians and ranges of paired ratios. The
macOS default-thread median wall was 0.802 s versus 0.834 s
for cwebp. The earlier score-95 workflow measurements use
the winner-only build. Trying a different color-cache size
for the finalist or excluding individual code-length repeat
symbols did not close the size gap.

#### Compact the lossless parser's working storage

Store a two-byte match count per pixel and read each chunk's
packed candidates with a reverse-row cursor. The parser also
stores one 32-bit decision per pixel, using zero-distance
values for literals and keeping the length and distance of
every copy. All 34 back-reference tests passed. Both thread
modes reproduced the same Photopea stream on macOS ARM64
and native x86-64, with exact RGBA in dwebp.

Five admitted pairs per row compare the same compact build
with cwebp 1.6.0 `-z 9 -exact`. Each row verified the same
28,794-byte img and 28,792-byte cwebp files. Add `-mt` for the
default-thread cwebp runs. Both Linux hosts used CPUs 0–3.
The ARM64 guest ran in Alpine on the M1 Max. Its combined
capture failed the physical post-run check. Separate captures
for each thread mode passed both physical gates.

| Host and threads | Paired wall ratio | Paired peak RSS ratio |
| --- | ---: | ---: |
| macOS ARM64 default | 0.936 (0.931–0.956) | 0.454 (0.450–0.462) |
| macOS ARM64 single | 0.837 (0.832–0.861) | 0.854 (0.843–0.871) |
| Linux ARM64 default | 1.084 (1.072–1.086) | 0.483 (0.482–0.484) |
| Linux ARM64 single | 0.842 (0.824–0.851) | 0.899 (0.898–0.899) |
| Linux x86-64 default | 1.558 (1.529–1.565) | 0.542 (0.481–0.543) |
| Linux x86-64 single | 1.276 (1.218–1.283) | 0.906 (0.882–0.917) |

In the x86-64 captures, the preceding projected-merge control
used median peak RSS of 71.7 and 72.7 MiB at default and single
threads. The compact build used 54.6 and 55.8 MiB. Memory meets
the comparison on all six rows. The two-byte gap, both x86-64
wall gaps, and the ARM64 default-thread wall gap remain.

Rounding the bounded cost ring to a power of two and replacing
the remainder with a mask preserved the file. Five additional
x86-64 pairs had median wall ratios of 1.010 and 1.013
against the compact build at default and single threads.
Keep the existing ring.

A native x86-64 profile of the compact build on CPUs 0–3
sampled user-space cycles across five default-thread encodes
with `perf record -e cycles:u -F 199 --call-graph fp`.
`HashChain::find_candidates` accounted for 47.8% of leaf
samples, concentrated in match-list construction. The
profiled build reproduced the exact file.

#### Skip consecutive failed guards and screen the hop limit

At `0080eb7`, pack a four-bit run hint into each chain link.
When a match guard fails, inspect consecutive predecessors
in a slice. Bound the scan by the distance window and the
remaining hop budget to preserve the candidate list and
search order. All 35 back-reference tests passed on macOS
ARM64 and native x86-64. Five
admitted rotating comparisons on native x86-64 at the
original 256-hop limit preserved the 28,794-byte stream.
Paired wall ratios against the compact parser were 0.896
(0.893–0.898) at default threads and 0.768 (0.759–0.778) at
one thread. Paired peak RSS ratios were 0.997 (0.994–1.000)
and 0.986 (0.975–1.007).

At `48cd40c`, vary the hop limit in both the seed and
grouped parsers. Every tested limit below 256 increased
the file size. A limit of 257 gives 28,792 bytes, matching
cwebp. The smallest tested limit yielding 28,772 bytes was
279. A 512-hop trial reached 28,638 bytes. The rate screen
verified exact RGBA in dwebp.

For the direct replay, encode
`benchmarks/corpus/validation/photopea-ui.png` with cwebp
1.6.0 `-z 6 -exact -metadata all` and decode it with dwebp
`-pam`. Pass the RGBA8 samples to
`Encoder::lossless().effort(Effort::level(1)).encode_ref(input)`
from the dist build with the `rayon` feature. Set the
following configuration on the
trial encoder. Use cwebp 1.6.0 `-z 9 -exact`, adding
`-mt` for the default-thread reference. Set
`RAYON_NUM_THREADS=1` on the trial for the single-thread
comparison. Pin Linux to CPUs 0–3. [Trial source][hop-screen]

```sh
export WEBP_ENTROPY_MAP_LABELS=reverse WEBP_OPTIONAL_CACHE_SYMBOL=1
export WEBP_GROUPED_PREFIX_PRICE=1 WEBP_GROUPED_LITERAL_WEIGHT=74
export WEBP_PARSE_ENTROPY_MAP=1 WEBP_REPRICE_HEADERS=1 WEBP_PHOTO_COMPOSITION=0-0-sg
export WEBP_PHOTO_PARSE=optimal-quad WEBP_PHOTO_META_BITS=5 WEBP_PHOTO_CACHE=7
export WEBP_EXACT_GROUP_REMAP=1 WEBP_EXACT_GROUP_MERGE=256 WEBP_COPY_INTERVALS=both
export WEBP_REUSE_MATCHES=1 WEBP_REUSE_SEED_MATCHES=1 WEBP_REUSE_EXACT_GROUP_COSTS=1
export WEBP_PARALLEL_MATCH_LISTS=1 WEBP_GROUPED_REPARSE=1 WEBP_GROUP_NEIGHBOR=6
export WEBP_HEADER_EXTRA_SEED=1 WEBP_HUFFMAN_REVERSE_TIES_EMIT=1 WEBP_HEADER_EXTRA_PRICE=5
export WEBP_FINAL_HEADERS_ONLY=1 WEBP_GROUP_EMISSION_BOUND=1
export WEBP_PHOTO_CHAIN_CAP=257 WEBP_MATCH_CHUNK_MULTIPLIER=1
```

Five admitted pairs per row reproduced independently
verified exact streams. The ARM64 Linux guest ran in Alpine
on an M1 Max. Its first single-thread capture failed the
physical post-run check. The two-configuration retry passed
both physical gates. Ratios are img divided by cwebp.

| Host and threads | Paired wall ratio | Paired peak RSS ratio |
| --- | ---: | ---: |
| macOS ARM64 default | 0.873 (0.868–0.888) | 0.459 (0.453–0.469) |
| macOS ARM64 single | 0.631 (0.622–0.639) | 0.863 (0.846–0.870) |
| Linux ARM64 default | 0.952 (0.912–0.969) | 0.483 (0.482–0.483) |
| Linux ARM64 single | 0.638 (0.563–0.645) | 0.899 (0.899–0.899) |
| Linux x86-64 default | 1.353 (1.349–1.380) | 0.543 (0.537–0.544) |
| Linux x86-64 single | 0.965 (0.945–0.969) | 0.913 (0.898–0.922) |

The 279-hop trial also beats cwebp on wall time and peak
RSS in both macOS modes. Its native single-thread wall
range crosses 1.000 (0.989–1.003). Doubling or quadrupling
match-list chunks kept exactly the same 257-hop file.
Native default-thread wall medians remained within 0.003
of the original grain's ratio.

Five further admitted native rounds varied Rayon from one
to four threads while keeping cwebp at `-mt`. Every encode
reproduced the 28,792-byte exact file. The trial medians at
one, two, three and four threads were 780, 672, 666 and
615 ms. The reference median was 451 ms. The four-thread
paired ratio was 1.362 (1.337–1.382).

A separate native `perf record -e cycles:u -F 199 --call-graph fp`
capture of five default-thread encodes at 257 hops reproduced
the timed file hash. Of 678 leaf samples, 18.8% landed in
`parse_optimal_with_matches`, 18.6% in
`encode_at_with_existing_search`, 17.8% in
`HashChain::find_candidates` and 12.7% in the Huffman
code-length planner. The remaining wall gap spans multiple
stages.

Selecting the left suffix minimum whenever its cost tied
preserved the exact file. This trial replaced both tuple
comparisons in `SuffixMinima` with cost-only comparisons.
Five admitted rotating comparisons on native x86-64 at
default threads gave a paired wall ratio of 1.088
(1.003–1.109) and a peak RSS ratio of 1.003 (0.989–1.005)
against the unchanged 257-hop trial. Keep the tuple
comparisons.

#### Replay the scored workflow at 257 hops

Build img at `48cd40c` with `--profile dist --features build-binary`
and use the same trial configuration. Run `benchmarks/codecs/batch.py`
in `webp95` mode with the prepared 30,052-byte Photopea VP8L
as the only input, the frozen in-process cwebp search, one
worker and a 4 GiB admission budget. On macOS ARM64, five
admitted pairs published 28,792 bytes at score 100 for both
tools. Exact dwebp verification of the two distinct outputs
covered all ten timed files. The img output matched the
direct 257-hop stream byte for byte.

| Tool | Median wall | Maximum peak RSS |
| --- | ---: | ---: |
| img Fast optimize | 1.578 s | 134 MiB |
| Frozen cwebp search | 1.531 s | 253 MiB |

Paired peak RSS was 0.540 (0.531–0.546). Paired wall was
1.030 (1.015–1.038), which leaves workflow wall open under
the campaign's 1.00 limit. The trial still requires std.
Its alloc-only check failed on std references elsewhere
in the trial stack.

#### Read complete length-prefix intervals directly

At `19fab45`, use the extra-bit count as the suffix table
level for each complete length-prefix interval. That row
already stores the exact minimum over `2^extra_bits`
positions, including the earliest endpoint on ties.
Continue using the two-window query for partial intervals.
The focused suite passed 36 tests. A new test checks both
queries against a scan, including ties and two ring wraps.

Each row compares five admitted rotating runs at 257 hops
with the previous direct trial and cwebp 1.6.0
`-z 9 -exact`. Both Rust versions produced the same exact
28,792-byte stream. The cwebp stream was also 28,792 bytes
and independently verified as pixel-exact.

| Host and threads | Paired wall vs previous trial | Paired wall vs cwebp | Paired peak RSS vs cwebp |
| --- | ---: | ---: | ---: |
| macOS ARM64 default | 0.908 (0.900–0.910) | 0.794 (0.791–0.796) | 0.457 (0.454–0.459) |
| macOS ARM64 single | 0.934 (0.927–0.937) | 0.586 (0.486–0.592) | 0.853 (0.828–0.859) |
| Linux ARM64 default | 0.921 (0.903–0.956) | 0.881 (0.872–0.896) | 0.483 (0.482–0.484) |
| Linux ARM64 single | 0.933 (0.917–0.939) | 0.596 (0.501–0.613) | 0.899 (0.898–0.900) |
| Linux x86-64 default | 0.835 (0.820–0.836) | 1.147 (1.137–1.156) | 0.541 (0.540–0.546) |
| Linux x86-64 single | 0.871 (0.860–0.882) | 0.835 (0.822–0.850) | 0.912 (0.901–0.926) |

Two alternatives preserved the exact file and slowed
native default-thread encoding in five admitted pairs.
An aligned binary range tree used 0.976× peak RSS
(0.973–0.985) with wall at 1.396× (1.382–1.426).
Packing each sparse row's cost and relative endpoint into
one 64-bit word used 0.990× peak RSS (0.984–0.991) with wall
at 1.038× (1.025–1.058). Keep the sparse table's entries.

#### Replay scored Photopea with the direct interval lookup

Build img at `19fab45` and repeat the macOS score-95 Fast
optimize comparison above with one worker and a 4 GiB
admission budget. Five admitted pairs published 28,792
bytes at score 100 on both sides. The two distinct outputs
passed exact dwebp verification and covered all ten timed
files.

| Tool | Median wall | Maximum peak RSS |
| --- | ---: | ---: |
| img Fast optimize | 1.494 s | 134 MiB |
| Frozen cwebp search | 1.517 s | 252 MiB |

Paired wall was 0.983 (0.968–0.986) and paired peak RSS
was 0.536 (0.533–0.547). This Photopea workflow meets the
wall, peak RSS and output size targets on macOS.

#### Parallelize merge pricing and cache nearby distance prefixes

At `269c673`, price the initial exact merge deltas and the
deltas affected by each merge in parallel when at least
six groups remain. Select and apply merges in the original
order. At `325fde4`, cache the nearby distance-prefix
symbol once per interval parse and derive its extra-bit
count from that symbol. Use the existing plane lookup for
distances outside the cache.

Five admitted rotating runs per step on native x86-64
default threads reproduced the same exact 28,792-byte
file. Parallel merge pricing had 0.973× wall
(0.963–0.983) versus the direct interval lookup. Cached
distance prefixes had 0.951× wall (0.941–0.957) versus the
parallel merge build. The combined build has 1.052× wall
(1.037–1.064) and 0.546× peak RSS (0.538–0.547) versus
cwebp. All 14 LZ77 and 36 back-reference tests passed with
Rayon. [Combined trial source][distance-prefix-trial]

A further trial traversed group cost models by reverse tile
rows and used the literal distance prefix directly on a
cache miss. Five admitted native pairs preserved the file
with wall at 1.000× (0.988–1.010) versus the combined build.
Keep the existing group traversal and cache-miss lookup.

A separate native profile of the combined build used
`perf record -e cycles:u -F 199 --call-graph fp` on CPUs 0–3
over five default-thread encodes. It reproduced the
timed output hash. The match finder had 29.5% of 809 leaf
samples, the contextual encoder had 14.0%, and the seed
parser had 13.2%.

#### Skip longer runs of failed match guards

At `ddb306d`, encode a consecutive predecessor implicitly.
Store the capped chain run and equal-sample run in that link
word. A failed guard proves that the same sample value at
earlier positions also fails. Skip those positions within
the chain run, history window and remaining hop budget.
Keep the short scan when those run lengths cannot prove
the skip. The candidate-list oracle passed at hop limits
up to 512, and all 36 focused back-reference tests passed.

Five admitted pairs per row use the same 257-hop trial
configuration and cwebp 1.6.0 `-z 9 -exact`. The two
28,792-byte files decoded to exact RGBA in dwebp. One ARM64
Linux default-thread capture failed the physical Mac's
post-run load check. The two-configuration retry passed.

| Host and threads | Paired wall vs cwebp | Paired peak RSS vs cwebp |
| --- | ---: | ---: |
| macOS ARM64 default | 0.594 (0.587–0.598) | 0.460 (0.458–0.469) |
| macOS ARM64 single | 0.424 (0.421–0.424) | 0.854 (0.837–0.862) |
| Linux ARM64 default | 0.763 (0.743–0.799) | 0.485 (0.485–0.487) |
| Linux ARM64 single | 0.445 (0.442–0.447) | 0.902 (0.901–0.902) |
| Linux x86-64 default | 0.979 (0.975–0.986) | 0.544 (0.544–0.547) |
| Linux x86-64 single | 0.665 (0.660–0.669) | 0.917 (0.908–0.929) |

The native default-thread wall ratio against the combined
distance-prefix trial was 0.928 (0.909–0.934). A separate
four-pixel guard scan preserved the file and landed at
0.977 (0.975–0.997) against that trial. Its 1.032× wall
against cwebp left the native default-thread gate open.
[Long guard trial source][long-guard-trial]

An eleven-pair native default-thread confirmation used
only the trial and `cwebp -z 9 -exact -mt`. Paired wall was
0.988 (0.968–1.013) and paired peak RSS was 0.546
(0.542–0.553). The native wall median stayed below 1.00,
with individual pairs on either side of it.

A separate native effort screen kept the img configuration
fixed. Its 28,792 bytes are smaller than cwebp's 35,856 at
`-z 1` and 30,052 at `-z 6`. Across five admitted runs per
mode, its wall ratios at those two reference settings were
38.11 and 15.90 at default threads, and 47.77 and 19.61 at
one thread. Peak RSS also exceeded the two lower-effort
references. This search serves the high-compression point.

#### Replay the long guard trial in Fast optimize

Run the same 257-hop build through the full score-95 Fast
optimize workflow, with the prepared Photopea VP8L, one
worker and a 4 GiB memory budget. Freeze the in-process
cwebp search. Both tools wrote 28,792 bytes at score 100
on all three hosts. Pin Linux to CPUs 0–3. The two
distinct dwebp-verified outputs covered all ten timed
files on each host.

| Host | Paired wall vs cwebp | Paired peak RSS vs cwebp |
| --- | ---: | ---: |
| macOS ARM64 | 0.870 (0.862–0.880) | 0.539 (0.532–0.543) |
| Linux ARM64 | 1.044 (1.031–1.059) | 0.678 (0.677–0.679) |
| Linux x86-64 | 0.951 (0.941–0.989) | 0.735 (0.731–0.737) |

One ungated macOS capture and a later build-overlap round
were excluded. Each row has five admitted pairs. On Linux
ARM64, a separate verbose run spent 670 ms encoding the
exact winner and 427 ms encoding nine lossy candidates.
Their highest decoded score was 85.24. The complete job
took 1.645 s in that diagnostic run.

Selecting the compact score reference at the same 4 GiB
budget preserved both winner hashes and score 100. Five
admitted Linux ARM64 pairs gave 1.098× wall (1.092–1.104)
and 0.392× peak RSS (0.391–0.393) versus cwebp. Keep the
fast score reference for this wall-time target.

Enabling the existing fast-ssim2 `rayon` feature preserved
both winner hashes and their exact scores. In six rotating
Linux ARM64 comparisons, it used 1.297× wall (1.235–1.335)
against the serial scorer. Its paired peak RSS was 1.330×
(1.328–1.332) versus the frozen reference. Keep the metric
feature disabled.

Reading packed RGB rows directly into the score planes for
identity orientation preserved every score, size and verdict
in the ten Photopea evaluations. Six admitted Linux ARM64
comparisons gave 0.988× wall (0.973–1.026) and 1.000× peak
RSS (1.000–1.001) versus the existing preparation. Its wall
ratio against the frozen reference was 1.030 (0.916–1.070).
Retain the existing preparation.

#### Reuse the selected Huffman price

At `1b75146`, retain the bit cost already calculated when
choosing code lengths. Group merge pricing reuses it for
multi-symbol channels. Empty and single-symbol channels
still pay only the serialized header. The focused 33-test
encoder suite passed, including the separate header and
payload calculation for empty, singleton and cached prices.
The release library suite passed all 947 tests with Rayon
and the libwebp oracle enabled.

Five admitted native default-thread pairs at 257 hops
preserved the pixel-exact 28,792-byte stream. Paired wall
was 0.958 (0.950–0.967) versus the long guard build and
0.935 (0.905–0.955) versus `cwebp -z 9 -exact -mt`.
Peak RSS was 0.547 (0.544–0.548) versus cwebp.

Six admitted Linux ARM64 Fast optimize comparisons at
score 95 and 4 GiB preserved both winner hashes and all
ten img candidate scores, sizes and verdicts. The trial
had 0.987× wall (0.959–1.122) against the long guard build
and 1.040× wall (1.001–1.181) against the frozen reference.
Peak RSS was 0.678 (0.678–0.679) versus the reference.
[Huffman price trial][huffman-price-trial]

#### Overlap the deferred exact encode

At `18c55e8`, opt in with `IMG_TRIAL_OVERLAP_LOSSLESS=1`.
For Fast scored WebP with an identity incumbent and
sampled entropy below the existing lossless probe's
threshold, start the exact encode before the lossy
search. Join it at the existing deferred position.
The ten scored evaluations retain the same settings,
scores, sizes and verdicts, and both winners are
28,792 bytes at score 100 with exact RGBA.

Run the same binary with overlap enabled and disabled,
alongside the frozen in-process cwebp search. Rotate all
six tool orders with one image worker and a 4 GiB
admission budget. Pin Linux to CPUs 0–3. On Linux ARM64,
six admitted rounds gave 0.691× wall (0.677–0.763)
against the serial build and 0.724× (0.696–0.779)
against the frozen reference. Paired peak RSS was
0.921× (0.917–0.930) versus the reference.

At `77f0015`, the CLI charges a second WebP working
reservation before starting either encoder. If the
worker cannot start, the exact encode runs at its
original position. At an 800 MiB cap, the serial run
published the winner and the overlap run rejected the
1,461,489,864-byte reservation before encoding. At a
1,700,000,000-byte cap with two workers and two copies of
the input, the trial published both exact winners. That
cap fits one combined reservation at a time.

Using the fast score reference with overlap reached
178 MiB peak RSS on native x86-64, versus 174 MiB for
cwebp. At `380f1a0`, select the existing compact scorer
when overlap is requested. Both builds kept the same
ten scores, sizes, settings and verdicts. Each row
below uses six admitted rounds at the same 4 GiB cap.

| Host | Paired wall vs serial | Paired wall vs cwebp | Paired peak RSS vs cwebp |
| --- | ---: | ---: | ---: |
| macOS ARM64 | 0.702 (0.595–0.709) | 0.609 (0.603–0.617) | 0.547 (0.542–0.560) |
| Linux ARM64 | 0.762 (0.744–0.804) | 0.794 (0.775–0.802) | 0.637 (0.632–0.647) |
| Linux x86-64 | 0.792 (0.720–0.813) | 0.716 (0.661–0.752) | 0.716 (0.704–0.724) |

An untimed macOS two-worker check on the gradient and
alpha logo preserved all 20 candidate scores, sizes,
settings and verdicts. Both modes kept the original
WebPs at score 100. On native x86-64, all 40 tests in
`benchmark_verify`, `codec_boundary`, `optimizer` and
`webp_codec` passed with all features and the default
serial setting.

[Workflow trial source][overlap-trial]

At `b62722f`, opt-in CLI jobs take the second reservation
only when it fits immediately under the admission lock.
With room for one encoder, the CLI uses the original
reservation and scorer and runs the exact encode serially.
Library calls use the serial path. At 800 MiB, all three
hosts wrote the same exact 28,792-byte img winner with
the opt-in setting enabled.

Repeat the six-order Photopea comparison at 4 GiB with
the same encoder settings above. All 18 timed outputs
per host verified, and pinned dwebp recovered exact RGBA
from both distinct streams. The table shows paired medians
and ranges.

| Host | Wall vs serial | Wall vs cwebp | Peak RSS vs cwebp |
| --- | ---: | ---: | ---: |
| macOS ARM64 | 0.704 (0.594–0.708) | 0.610 (0.592–0.612) | 0.545 (0.537–0.562) |
| Linux ARM64 | 0.769 (0.744–0.784) | 0.791 (0.771–0.804) | 0.646 (0.628–0.647) |
| Linux x86-64 | 0.780 (0.767–0.805) | 0.731 (0.713–0.758) | 0.713 (0.706–0.720) |

On native x86-64, run the 26 prepared development WebPs
with the ordinary codec settings at score 95, Fast,
two image workers and 4 GiB. Serial and opt-in runs
produced byte-identical files and identical settings,
scores, sizes and verdicts across 260 candidate evaluations.
The independent verifier accepted all 26 outputs. The
tight-budget CLI regression and all 37 tests in
`optimizer`, `codec_boundary` and `webp_codec` passed.

Compare those ordinary-setting winners against the frozen
cwebp search from the native 26-input batch. The input
SHA-256 hashes match, and cwebp's per-input sizes were
identical across its admitted rounds. Img matched 14
sizes, improved three, and exceeded nine, all on VP8L
inputs. The larger winners are camera, Chelsea, coffee,
large, the alpha logo, Photopea, synthetic 04, synthetic
12 and texture 18. Combine the earlier content-selected
routes with the Photopea trial before repeating the
full batch under a single configuration.
[Admission fallback source][overlap-fallback-trial]

#### Combine the content-selected routes

To regenerate baselines on each host, follow the prepared WebP and
in-process reference steps in [Running benchmarks](../BENCHMARKS.md#running-benchmarks).
Use all 26 prepared development WebPs and check their hashes against the
preparation manifest. Confirm the in-process winners against the external
cwebp search before timing. Use `batch.py` in `webp95` mode with the
4 GiB budget below, two image workers and five admitted pairs per thread
mode. Keep the holdout separate. Recheck physical-host load before and
after each capture, including guest runs.

At [`066da68`][combined-route-trial], bring the earlier
photo, contextual, gradient and alpha routes into the
overlap trial. Use the [257-hop settings](#skip-consecutive-failed-guards-and-screen-the-hop-limit)
and enable the following options.

```sh
export WEBP_EXPERIMENTAL_PHOTO_ROUTE=1 WEBP_EXPERIMENTAL_CONTEXT_ROUTE=1
export WEBP_EXPERIMENTAL_GRADIENT_ROUTE=1 WEBP_EXPERIMENTAL_ALPHA_PALETTE_ROUTE=1
export WEBP_EXPERIMENTAL_ALPHA_VERTICAL_ROUTE=1 WEBP_PHOTO_CONTENT_GATE=1
export IMG_TRIAL_OVERLAP_LOSSLESS=1 IMG_MEMORY_BUDGET=4294967296
```

The grouped level-1 search samples horizontal and vertical
pixel equality on large images. It applies when at least
seven eighths of the horizontal comparisons match and
that fraction exceeds the vertical fraction by at least
one eighth. The encoder also checks that all pixels are
opaque. The selector test covers horizontal runs, vertical
runs, flat fields and transparent pixels. The alloc-only
build passed.

In the untimed macOS ARM64 screen, run Fast optimize at
score 95 with two workers. All 26 source hashes matched
the frozen reference capture, and all 26 outputs passed
the independent verifier. Img matched 14 winner sizes and
improved 12, totaling 8,548,970 bytes versus 8,618,810.
Photopea was exact at 28,792 bytes. Grass VP8L passed
at score 95.217, and the other 25 winners scored 100.

Repeat on macOS ARM64 with `benchmarks/codecs/batch.py`
in `webp95` mode, default codec threading, and two image
workers. Both physical-host load checks passed. Five
alternating pairs verified all 260 timed outputs, with
39 distinct artifacts. Every round reproduced the screen's
winner sizes. Img completed 0.688 images/s versus
0.341 images/s. The paired wall ratio was 0.496
(0.466–0.518), and the paired peak RSS ratio was
0.704 (0.684–0.718). The highest peaks were
1,379 MiB and 1,963 MiB respectively.
The Linux ARM64 and native x86-64 artifact stores
reproduced the same set of 39 SHA-256 hashes.

The Linux ARM64 guest kept five default-thread pairs
at the same 4 GiB budget and verified all 260 timed
outputs. The physical host's final load check failed,
so the wall and throughput gate remains open. Peak
RSS was 1,212 MiB for img and 1,188 MiB for cwebp.
The paired peak RSS ratio was 1.020 (0.971–1.021).
Every winner size reproduced the macOS capture.

An untimed Linux ARM64 diagnostic retained the 4 GiB
budget, two workers and the same 26 inputs. The original
binary peaked at 1,210 MiB with serial encoders and
1,209 MiB with overlap. Both runs produced identical
winners. The trial branch predated the large-input
compact scoring rule on `master`. At [`c344c5e`][combined-compact-trial],
bring that rule into the branch while retaining the existing
overlap reservation. The overlap diagnostic with the revised
binary peaked at 640 MiB. All 26 winners were byte-identical
to both runs with the original binary and passed verification.
Each diagnostic mode ran once.

The revised Linux ARM64 default-thread batch retained
five pairs with two image workers, guest CPUs 0–3 and
the 4 GiB budget. Both physical-host load checks passed.
The guest deferred three starts and discarded five pairs
after its load check. All 260 timed outputs verified and
reproduced the same 39 artifact hashes as the earlier macOS
capture. Img matched or improved every winner size and
completed 0.466 images/s versus 0.331. The paired median
wall ratio was 0.725 (0.677–0.727) and the peak RSS ratio
was 0.539 (0.493–0.539). Maximum peak RSS was 641 MiB
versus 1,189 MiB. This row meets the batch targets.

#### Refresh the native low-effort Photopea baseline

Run `ddb306d` at ordinary lossless level 1 with the
experimental composition settings unset. Five admitted
pairs per mode compare with cwebp 1.6.0 `-z 1 -exact`, with
`-mt` in the default-thread runs. The streams were 35,626
and 35,856 bytes respectively and decoded to exact RGBA.
Native default-thread wall was 0.946 (0.923–0.990) and its
peak RSS was 0.881 (0.873–0.891). Single-thread wall was
1.114 (0.916–1.253) and its peak RSS was 0.882 (0.870–0.898).

A separate single-thread profile of 40 encodes with
`perf record -e cycles:u -F 997 --call-graph fp` reproduced
the ordinary trial's file. Grouped token emission had 36.9%
of 385 leaf samples in its largest specialization. The
pair heap had 14.8%.

Reuse the same Huffman group until the next horizontal
tile or row boundary. Five native pairs per mode
reproduced the exact ordinary stream. The paired wall
ratios versus the original lookup were 0.988 (0.976–1.063)
at default threads and 0.993 (0.964–1.033) at one thread.
Keep the original lookup.

Combining the three color-channel codes into one bit
write also preserved the ordinary stream. Five native
pairs per mode gave 1.012× wall against the original
emitter in both modes. The ranges were 0.914–1.022 at
default threads and 0.956–1.061 at one thread.

#### Establish the native medium-effort Photopea gap

Repeat the ordinary `ddb306d` direct run at lossless level
6 against cwebp 1.6.0 `-z 6 -exact`. Five admitted pairs
per mode recovered exact RGBA. Img produced 31,508 bytes
and cwebp produced 30,052. On native x86-64 with default
threads the median walls were 9.346 s and 27.9 ms, with
median peak RSS of 405 MiB and 42 MiB. At one thread they
were 27.428 s and 27.3 ms, with 304 MiB and 42 MiB peak
RSS. This point needs a substantially cheaper search.

Inspect the two timed streams with `dump_stream_structure`.
Both use subtract-green. Img uses an 11-bit cache and 15
Huffman groups on a 128-pixel grid. The reference uses an
8-bit cache and five groups on a 32-pixel grid. Img spends
25,496 bits through the Huffman tables versus 7,499 for
cwebp. Its remaining payload is 6,341 bits shorter. Screen
smaller caches and fewer groups on a single parse before
expanding the medium-effort transform search.

On the same native x86-64 PAM, a rate screen tried
subtract-green with greedy, RLE and short-chain optimal
parsing. The best greedy and RLE candidates were 33,626
and 36,204 bytes. With the interval search, caps of
2, 3, 4 and 8 yielded 30,134, 29,978, 29,742 and 29,594
bytes. Pinned dwebp recovered exact RGBA for each output.

For the 29,594-byte trial at `ddb306d`, use the direct
level-1 composition entry point with these settings.

```sh
export WEBP_PHOTO_COMPOSITION=0-0-sg WEBP_PHOTO_PARSE=optimal-quad
export WEBP_PHOTO_META_BITS=5 WEBP_PHOTO_CACHE=7 WEBP_PHOTO_CHAIN_CAP=8
export WEBP_ENTROPY_MAP_LABELS=reverse WEBP_PARSE_ENTROPY_MAP=1 WEBP_COPY_INTERVALS=both
```

Six admitted rotating comparisons per thread mode timed
encoder launches on CPUs 0–3, including input and output.
The reference was cwebp 1.6.0 `-z 6 -exact`, with `-mt`
for default threading. Both modes reproduced the verified
streams. The trial's paired wall ratio was 4.227
(4.044–4.242) at default threads and 4.094 (3.968–4.195)
at one thread. Paired peak RSS ratios were 0.873 and
0.866. Repricing the headers saved 18 bytes in the same
runs. No trial here reaches the wall target.

A separate 20-encode native profile of the eight-hop
trial reproduced its bytes. Of 2,234 user-space cycle
samples, the optimal parse accounted for 47.2% of leaf
samples, match search 16.1%, and suffix minimum insertion
14.8%. The length-prefix loop is the next target for
this smaller search.

At [`0621d42`][copy-prefix-trial], precompute the last
length and extra-bit count for each copy prefix. Six
admitted native pairs per thread mode preserved the
29,594-byte stream. The paired wall ratio against the
preceding interval parser was 0.956 (0.938–0.970) at
default threads and 0.952 (0.948–0.959) at one thread.
Peak RSS ratios were 1.003 and 1.000. The trial still
took 3.963× and 3.949× the cwebp reference wall time.
The 257-hop grouped configuration also reproduced
its exact 28,792-byte stream in both modes. The 36
back-reference tests and the alloc-only check passed.

At [`3f7d1c7`][suffix-offset-trial], separate the suffix
costs from the positions and store positions as block-local
16-bit offsets. The table payload falls from 1.375 to
0.859 MiB on 64-bit hosts. Six admitted native pairs
per mode gave paired peak RSS ratios of 0.979
(0.974–0.988) at default threads and 0.984
(0.982–0.991) at one thread against `0621d42`.
Paired wall ratios were 0.985 (0.969–1.013) and
0.982 (0.975–0.991). Both the 29,594-byte eight-hop
stream and the 28,792-byte 257-hop stream remained
byte-identical and decoded to exact RGBA. All 36
back-reference tests and the alloc-only check passed.

At [`9d0d346`][flat-run-trial], set
`WEBP_TRIAL_FLAT_RUN_STRIDE` on the short interval search.
Between stride positions in a flat run, price a literal
and one exact distance-one copy. Keep the full lookup at
stride positions and at changes. Run the size screen on
the same Photopea PAM with hop caps 3, 4 and 8 and strides
1, 2, 4, 8, 16, 32 and 64. Pinned dwebp recovered exact RGBA
for all 21 streams. Four hops with stride 4 gave 29,948
bytes. Eight hops with stride 32 gave 29,970 bytes and
used the shorter search at 92.7% of positions.

On native x86-64 CPUs 0–3, six alternating single-thread
runs with `perf stat -e instructions:u` reproduced the
verified streams. The eight-hop trial retired 1.408 billion
instructions at stride 32, versus 3.076 billion with the
full interval search and 0.561 billion for cwebp
`-z 6 -exact`. Host load prevented admitted wall pairs. All 37
back-reference tests and the alloc-only check passed.

In a separate 32-encode profile, the stride-32 trial
reproduced the same bytes. Among 2,494 user-space
instruction samples, the optimal parse accounted for
32.6% of leaf samples, suffix minimum insertion 16.3%,
match search 15.1%, and chain rebuild 10.2%.

Computing larger suffix ranges on demand preserved the
29,970-byte stream. Six alternating instruction counts
rose from 1.408 to 1.762 billion. Keep the eager table.

Reuse the greedy pair chain with `WEBP_PHOTO_PARSE=optimal`
to skip the separate four-pixel hash rebuild. Screen hop
caps 3, 4, 8, 12, 16, 32 and 64 with strides 1, 4, 16 and
32. All 28 streams decoded to exact RGBA. Of the three
pair-chain settings compared under the cwebp size ceiling,
32 hops with stride 16 used the fewest instructions.
It wrote 30,032 bytes and retired 1.596 billion instructions
in six alternating single-thread runs, versus 1.408 billion
for the eight-hop four-pixel chain with stride 32. Keep
the four-pixel chain for this trial.

At [`617cbf3`][shared-suffix-trial], the interval search
reads individual suffix costs from its range table.
This removes a 32 KiB cost ring for the Photopea input.
Six alternating single-thread native runs retired
1.397 billion instructions, from 1.408 billion before
the change. The short, grouped and non-interval streams
each reproduced their control bytes and exact RGBA.
All 37 back-reference tests and the alloc-only check passed.

Reusing the preceding hash for identical flat four-pixel
windows preserved every tested stream. It reduced the
Photopea count from 1.397 to 1.370 billion instructions.
On the prepared 8-megapixel photo, use the same parse and
stride with `WEBP_PHOTO_META_BITS=0`. Its count rose from
11.227 to 11.317 billion instructions across six alternating
single-thread runs. Both outputs decoded to exact RGBA.
Keep direct hashing for the shared path.

At local revision `8958413` on `campaign/webp-row-seed`, set
`WEBP_TRIAL_ROW_SEED=extended` on the short interval
trial with 16 hops and stride 32. Use extended row copies
to seed the symbol costs, then build the optimal chain
directly. The screen compared RLE, lookahead and extended
row seeds across four hop caps and three strides. All 36
files decoded to exact RGBA. The retained setting wrote
30,018 bytes against the 30,052-byte reference.

Six alternating native single-thread runs reproduced the
verified files. The extended-row setting retired 1.366
billion instructions versus 1.397 billion for the eight-hop,
stride-32 control. The lower-hop row seeds needed a smaller
stride to fit the reference size and used more instructions.
The retained setting passed the Rust code review. It still needs
admitted wall measurements and the final narrow test run.

#### Restore alloc-only compilation

At `b1eacb8`, guard process environment and experimental
routes with `std`. Use the existing environment-off defaults
for predictor modes, grouping and entropy-map encoding
under alloc-only. Native x86-64 passed both the alloc-only
library check and the Rayon check. Release-profile alloc-only
and `std` encoders produced identical ordinary streams for
Photopea and the gradient, with exact independent dwebp
decodes. The configured `std` encoder reproduced the
28,792-byte trial stream. [Alloc-only trial source][alloc-trial]

[hop-screen]: https://github.com/joshuarli/img/tree/48cd40ca9dbd6f614a45507a3acaf9af36733009
[distance-prefix-trial]: https://github.com/joshuarli/img/tree/campaign/webp-photopea-distance-prefixes
[long-guard-trial]: https://github.com/joshuarli/img/tree/ddb306d25ce4af2207c0434a845d56743b4ff546
[alloc-trial]: https://github.com/joshuarli/img/tree/b1eacb891d998b50123da460f874109a3d10ca17
[huffman-price-trial]: https://github.com/joshuarli/img/tree/1b751467d972bea10b0b65364a77a4bfc5b3df4d
[overlap-trial]: https://github.com/joshuarli/img/tree/380f1a07ba9ab6cfedceeecb4dbe07ed6e93e330
[overlap-fallback-trial]: https://github.com/joshuarli/img/tree/b62722f851801b61afba929cc100e6e3ed40869a
[combined-route-trial]: https://github.com/joshuarli/img/tree/066da68385d517e2bc276f450671c449db0a94cf
[combined-compact-trial]: https://github.com/joshuarli/img/tree/c344c5e8f7602e02ff94e4bb28e99650c9b181e6
[copy-prefix-trial]: https://github.com/joshuarli/img/tree/0621d42ed1349e58b38e7392fc3355e49349868c
[suffix-offset-trial]: https://github.com/joshuarli/img/tree/3f7d1c74c1e98174a1d6bacaf15c9d7fce424b3a
[flat-run-trial]: https://github.com/joshuarli/img/tree/9d0d346a82dcdb8d6f619d92acb05a0cf5d5bed6
[shared-suffix-trial]: https://github.com/joshuarli/img/tree/617cbf395cfe477da6a9ddb4e4ef458b241986ac

### Bound the palette eligibility scan

At `a41585d`, use a sorted set that stops at the 257th distinct
ARGB value and skips consecutive duplicates. The emitted palette
retains the same sorted order. The candidate no longer needs an
image-sized sort buffer to reject an ineligible image.

The focused Rayon lossless suite passed 376 tests, and alloc-only
compiled. Five macOS ARM64 CLI Fast pairs per fixture preserved
baseline bytes and independently decoded RGBA. The 8-megapixel
`photo-01` wall ratio was 0.996 (0.973–1.009) and its peak RSS
ratio was 1.003 (0.935–1.097). The alpha-logo medians for both
metrics rounded to 1.000, with each range crossing baseline.
The smaller palette scratch did not produce a measured
whole-process improvement on these two inputs.

### Screen a single transform without optimal parsing

At `323e8b8`, bypass the transform sweep. Run the existing literal,
greedy LZ77, short-copy and meta-Huffman searches once on raw pixels,
on the sorted palette when eligible, on subtract-green, or on the
predictor residual at tile bits 4. This is a diagnostic with the
representation picked per fixture after the rate screen.

On macOS ARM64, run the direct prepared RGBA PAM encoder and
`cwebp -z 1 -exact -mt` on the same PAMs, writing the WebP inside
the timed interval. Five alternating pairs per fixture passed the
load gate. All outputs matched their preflight hashes, and dwebp
independently reproduced the source PAM.

| Fixture | Representation | Trial / cwebp bytes | Median wall ratio | Wall range | Median peak RSS ratio |
| --- | --- | ---: | ---: | ---: | ---: |
| Gradient | Predictor, bits 4 | 12,998 / 13,442 | 1.139 | 1.125–1.147 | 1.660 |
| Alpha logo | Raw | 24,722 / 24,624 | 7.309 | 7.279–7.348 | 1.564 |
| Photopea UI | Subtract-green | 34,046 / 35,856 | 6.416 | 6.277–6.715 | 1.675 |

The alpha logo retained the same size as the full search.
This establishes a cheaper search with competitive sizes on the
gradient and Photopea. It still needs an automatic representation
choice, reductions in the single-family costs, and broader parity
qualification. The PAM measurements exclude PNG decoding and do
not share the earlier CLI timing boundary.

On Linux x86-64 CPUs 0–3, all three selected files matched the
macOS bytes. Five admitted direct PAM pairs per fixture gave
median wall/RSS ratios of 2.574/1.369 for the gradient,
7.363/1.649 for the alpha logo and 8.447/1.619 for Photopea.

### Skip repeated cache writes in an overlapping copy

At `10ce252`, encoder histogram and emission walks insert only the
final copy period into the color cache. Each earlier color recurs in
that period and only the last write to a slot can affect the next
lookup. Non-overlapping copies still insert their entire span.
A regression test compares the resulting cache against a full replay
for all cache sizes, including distances with collisions.

Five admitted macOS ARM64 CLI Fast pairs per fixture preserved
the baseline files byte for byte and decoded exactly with dwebp.
Two attempted pairs failed the load gate.

| Fixture | Median wall ratio | Wall range | Median peak RSS ratio |
| --- | ---: | ---: | ---: |
| Gradient | 0.990 | 0.895–0.995 | 1.003 |
| Alpha logo | 0.990 | 0.875–0.994 | 1.001 |
| Photopea UI | 0.980 | 0.870–1.044 | 1.001 |

The separate direct PAM single-family screen with the same cache
change recorded paired wall medians of 0.957, 0.928 and 0.901,
with identical output bytes on the three fixtures. The focused
lossless suite passed 377 tests with Rayon on macOS, and 380 with
Rayon and oracle on Linux x86-64. The alloc-only check passed.

### Omit the all-literal contender in the single-family trial

Starting with the preceding single-family diagnostic and copy
optimization, start from the greedy candidate and retain the
short-copy and meta-Huffman contenders. There is no independent
all-literal search in this trial. Keep the per-fixture choices
from the single-family screen. All 30 timed macOS ARM64 files
matched their preflights and decoded to the original PAM.

| Fixture | Trial / cwebp bytes | Median wall ratio vs. cwebp | Wall range | Median peak RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| Gradient | 12,998 / 13,442 | 0.752 | 0.750–0.757 | 1.092 |
| Alpha logo | 24,722 / 24,624 | 1.910 | 1.874–1.949 | 0.791 |
| Photopea UI | 34,046 / 35,856 | 2.412 | 2.339–2.483 | 1.055 |

An untimed Linux x86-64 split retained only the greedy or only
the distance-one/previous-row parser for each selected representation.
All six files decoded exactly.

| Fixture | Greedy only | Short copies only | cwebp |
| --- | ---: | ---: | ---: |
| Gradient | 12,998 | 249,568 | 13,442 |
| Alpha logo | 37,014 | 24,722 | 24,624 |
| Photopea UI | 34,046 | 35,964 | 35,856 |

Select the smaller one-parser result for each fixture and repeat
the same macOS PAM comparison with pinned cwebp. Each row is from
five admitted pairs with exact RGBA and the same bytes as the
untimed Linux split.

| Fixture | Parser | Wall ratio | Wall range | Peak RSS ratio |
| --- | --- | ---: | ---: | ---: |
| Gradient | Greedy | 0.526 | 0.523–0.533 | 0.830 |
| Alpha logo | Short copies | 0.868 | 0.857–0.879 | 0.531 |
| Photopea UI | Greedy | 1.662 | 1.647–1.689 | 1.020 |

For the alpha-logo short-copy stream, trying every cache size at
the existing entropy precision kept cache 7 and the 24,722-byte
whole-file winner. A separate 256-bit margin on the group-merge
stop increased the file to 24,832 bytes. Both recovered exact pixels.

### Select a family from small image samples

At `26e65da`, for level 1 images at or above 1 Mi pixels, rank raw,
subtract-green, predictor and palette streams on a preview made
from nine evenly spaced 96 by 16 tiles. Encode only the best
eligible family from the full input, using the fast trial above.
On Linux x86-64 the screen decoded all 39 files across img,
trial and cwebp to their exact input PAMs. Nine small cases kept
identical img bytes. The four larger trial outputs were 12,998
for the gradient, 24,842 for the alpha logo, 34,046 for Photopea
and 8,059,552 for the 8-megapixel photograph. The latter exceeds
cwebp's 7,113,156.

A follow-up declined the fast route when the preview exceeded
one bit per pixel. The photograph fell back to its existing
6,833,190-byte file, byte for byte. The other three sizes stayed
as measured above. The logo's preview preferred subtract-green
by 10 bytes even though the complete raw stream is smaller.

Prefer raw if it trails by at most the larger of 16 bytes and
one thirty-second of the best preview size. The logo then uses
its 24,722-byte raw stream, and the photo still falls back to the
old exact bytes. Splitting greedy and short-copy parsing in the
preview retains both decisions. In five admitted native Linux
x86-64 pairs per fixture, the one-parser selector gave median
wall/RSS ratios of 1.969/0.938 for the gradient and 1.290/0.666
for the alpha logo against cwebp. Photopea chose short copies
and used 4.256× wall and 0.908× peak RSS, but grew to 35,964
bytes against cwebp's 35,856.

In the same native selector, compare eight-pixel slice blocks
before the scalar tail on x86-64. Its first-mismatch test and
all 30 independent dwebp checks passed. The wall medians versus
the scalar selector were 0.997, 1.001 and 1.012 respectively.
Photopea slowed in all five pairs. Keep the scalar kernel.

When the preview has more than 256 distinct colors, consider
only the greedy parser. Leave both parsers available for
palette-eligible previews. This selects the greedy
subtract-green stream for Photopea and keeps the raw short-copy
alpha-logo winner. On macOS ARM64, the automatic selector at
explicit level 1 kept five direct PAM pairs per fixture against
`cwebp -z 1 -exact -mt`. Each tool read the same PAM. dwebp
recovered exact source pixels, and the timed files matched their
preflights. Two attempts failed the host-load gate.

| Fixture | Trial / cwebp bytes | Median wall ratio | Wall range | Median peak RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| Gradient | 12,998 / 13,442 | 0.648 | 0.640–0.651 | 0.917 |
| Alpha logo | 24,722 / 24,624 | 0.926 | 0.900–0.938 | 0.548 |
| Photopea UI | 34,046 / 35,856 | 2.383 | 2.319–2.422 | 1.086 |

The gradient meets all three direct level 1 targets for this
macOS configuration. The logo misses the rate gate and Photopea
misses both resource gates. The selector remains experimental.

The same selector preserved the 8-megapixel photograph's
baseline file byte for byte on Linux x86-64. On CPUs 0–3,
five admitted direct PAM pairs per fixture gave median
wall/RSS ratios against cwebp of 1.726/0.934 for the gradient,
1.330/0.670 for the alpha logo and 3.819/1.109 for Photopea.
All three reproduced the macOS WebP sizes and exact pixels.

### Extend the short-copy parser for the UI workloads

At `3f92804`, screen short-copy variations on raw alpha-logo
pixels and subtract-green Photopea pixels. Each starts from
distance one and the previous row. Encode the resulting
tokens with the existing cache and meta-Huffman machinery.
Every stream decoded to the exact source RGBA.

| Short-copy variation | Alpha logo bytes | Photopea UI bytes |
| --- | ---: | ---: |
| Prefer the previous row on ties | 24,630 | 35,964 |
| Try diagonals only after both main distances miss | 26,106 | 36,092 |
| Always consider diagonals | 26,016 | 36,056 |
| Consider the previous two and three rows | 24,824 | 35,626 |
| Consider distances two through four | 24,722 | 36,016 |
| Defer when one pixel ahead gains more than one pixel of copy length | 24,348 | 35,906 |
| `cwebp -z 1 -exact -mt` | 24,624 | 35,856 |

Time the per-fixture row winners from the same PAM as cwebp.
Each row summarizes five admitted alternating pairs, with
the WebP write inside the timed interval. The two native
outputs match the corresponding macOS sizes and all preflight
outputs match the source through dwebp.

| Host | Fixture | Median wall ratio | Wall range | Median peak RSS ratio |
| --- | --- | ---: | ---: | ---: |
| macOS ARM64 | Alpha logo | 0.900 | 0.891–0.916 | 0.535 |
| macOS ARM64 | Photopea UI | 1.254 | 1.216–1.310 | 0.812 |
| Linux x86-64 | Alpha logo | 1.263 | 1.082–1.292 | 0.668 |
| Linux x86-64 | Photopea UI | 1.717 | 1.682–1.814 | 0.912 |

These targeted parsers close both level 1 UI size and RSS gaps
in this screen. Photopea wall and Linux logo wall remain open.
The selection is fixed per fixture in this diagnostic.

### Cut short-copy lookahead and cache scans

At `3f92804`, skip a candidate distance once the current match
reaches the copy cap. Test the pixel at the current best length
before rescanning a weaker candidate. For the alpha-logo lazy
parse, a match already starting at the current pixel cannot
improve when shifted one pixel ahead. Only examine distances
that lacked a match at the current pixel and can beat the
defer threshold. These checks preserved all twelve rate-screen
files byte for byte on macOS ARM64.

The native x86-64 cap and guard trial retained five direct PAM
pairs per case on CPUs 0–3, with dwebp-exact source pixels. It
preserved the chosen output at each stage of reducing cache
choices. Cache size zero remains in each trial.

| Variant | Alpha logo median wall / RSS | Photopea UI median wall / RSS |
| --- | ---: | ---: |
| Cap and guard | 1.222 / 0.663 | 1.762 / 0.903 |
| Cap and guard, odd cache sizes | 0.934 / 0.669 | 1.519 / 0.904 |
| Cap and guard, cache sizes 7 and 11 | 0.718 / 0.668 | 1.302 / 0.902 |

Ratios compare to `cwebp -z 1 -exact -mt`. The two-cache trial's
wall ranges were 0.698–0.729 for the logo and 1.267–1.329 for
Photopea. The logo met the native level 1 targets on this
fixed parser choice. Photopea wall remains above the reference.

At `bfd666a`, use one cache size per fixed short-copy parser
and include the histogram-overlap change. The alpha-logo
parser uses cache 7 and the extended-row Photopea parser uses
cache 11. Both files matched the preceding trial byte for
byte. In five direct PAM pairs per fixture, the result was
as follows.

| Host | Fixture | Median wall vs. cwebp | Wall range | Median peak RSS vs. cwebp |
| --- | --- | ---: | ---: | ---: |
| macOS ARM64 | Alpha logo | 0.494 | 0.475–0.503 | 0.532 |
| macOS ARM64 | Photopea UI | 0.861 | 0.856–0.865 | 0.825 |
| Linux x86-64 | Alpha logo | 0.646 | 0.634–0.669 | 0.667 |
| Linux x86-64 | Photopea UI | 1.167 | 0.987–1.194 | 0.917 |

Keeping only the second-prior row as the extra Photopea
distance produced 35,758 bytes, with a Linux x86-64 wall
ratio of 1.112 (1.056–1.164) and peak RSS of 0.910 in five
admitted pairs. Keeping only the third-prior row produced
35,814 bytes at 1.123× wall and 0.906× peak RSS. Both
decoded exactly and remain smaller than cwebp's 35,856 bytes.

Profile the odd-cache build on Linux x86-64 with line tables,
frame pointers and no stripping. Record user-space samples
with `perf record -e cpu-clock:u -F 997 --call-graph fp` across
40 direct encodes per fixture on CPUs 0–3. On admitted profiles
matching the same output bytes, `RefModel::accumulate_into`
accounted for 25.2% of 536 Photopea samples and 42.7% of 846
alpha-logo samples. Photopea's `merge_delta` accounted for 9.7%.
These are samples for attribution. The wall comparison above
uses the uninstrumented builds.

### Lower the cost of selecting a short-copy parser

A preview with zero cache and one Huffman group retained the
gradient and logo choices, but the earlier one-bit-per-pixel
cutoff sent Photopea back to the broad search. Trying the
lookahead and extended-row candidates in that cheap preview
still left Photopea outside the cutoff. The one-bit version's
macOS median wall exceeded the cwebp reference by over 120×
on that input.

At two bits per preview pixel, the 8-megapixel photograph's
17,264-byte preview still exceeds the 3,456-byte limit. Its
6,833,190-byte production output was preserved byte for byte on
Linux x86-64. The three smaller-preview cases kept five direct
PAM pairs each.

| Fixture | Trial / cwebp bytes | Median wall ratio | Median peak RSS ratio |
| --- | ---: | ---: | ---: |
| Gradient | 12,998 / 13,442 | 1.498 | 0.940 |
| Alpha logo | 24,348 / 24,624 | 0.998 | 0.667 |
| Photopea UI | 34,046 / 35,856 | 2.860 | 1.104 |

The native logo wall range, 0.981–1.026, crosses parity.
Photopea still selects greedy parsing in this preview,
leaving the faster fixed extended-row path unused.

After the cheap density gate, rerank the parser on only the
chosen family using a small cache and meta-Huffman preview.
This restored Photopea's 35,626-byte extended-row choice and
preserved the photo's existing fallback. Five native direct
pairs per case yielded median wall/RSS ratios of 1.615/0.930
for the gradient, 0.808/0.664 for the alpha logo and
2.142/0.909 for Photopea. The preview still costs enough to
leave Photopea well above the fixed-path time.

At `bfd666a`, replace the parser reranking with a scan of
equal left or upper neighbors inside the same nine sample
tiles. The gradient, alpha logo, Photopea and large photo
had equal-neighbor fractions of 88.9%, 99.8%, 94.3% and 21.6%
respectively. Above the 92% trial cutoff, pick raw with
one-step lookahead for a palette-eligible preview and
subtract-green with extended rows otherwise. Below the
cutoff, try one predictor preview and retain the two-bit
density guard. Use the one-cache short-copy settings and
histogram-overlap changes above.

One automatic level 1 configuration kept five direct PAM
pairs on each macOS ARM64 fixture. All 30 timed outputs
matched their preflights and dwebp recovered exact pixels.
The baseline was pinned `cwebp -z 1 -exact -mt` on the same
PAMs. Two attempted pairs failed the host-load gate.

| Fixture | Trial / cwebp bytes | Median wall ratio | Wall range | Median peak RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| Gradient | 12,998 / 13,442 | 0.534 | 0.523–0.554 | 0.835 |
| Alpha logo | 24,348 / 24,624 | 0.495 | 0.479–0.509 | 0.538 |
| Photopea UI | 35,626 / 35,856 | 0.880 | 0.855–0.902 | 0.823 |

This meets the three direct level 1 targets on these macOS
fixtures. Other inputs, operating points, workflows and
platforms still require qualification.

The same selector preserved the 8-megapixel photograph's
existing WebP bytes on Linux x86-64. Five direct PAM pairs
per fixture on CPUs 0–3 reproduced the macOS sizes and exact
RGBA. The alpha logo meets the three native targets. The
gradient and Photopea still miss the native wall target.

| Fixture | Native median wall ratio | Wall range | Native median peak RSS ratio |
| --- | ---: | ---: | ---: |
| Gradient | 1.482 | 1.469–1.533 | 0.933 |
| Alpha logo | 0.618 | 0.611–0.626 | 0.665 |
| Photopea UI | 1.061 | 1.039–1.111 | 0.910 |

Within the automatic selector, compare one extra row with two
in the same five native Photopea rounds using a rotating tool
order. The one-extra-row file grew to 35,758 bytes from 35,626
and both decoded exactly. Its paired wall ratio against the
two-extra-row version was 1.008 (0.962–1.040). The direct
cwebp wall gap remains open.

On the normal macOS CLI, repeat from PNG with
`img convert --format webp --lossless --effort fast` and
`cwebp -z 1 -exact -mt`. All five admitted pairs per case
preserved the direct trial's sizes and exact decoded pixels.
Including PNG read and decode leaves different resource gaps
from the prepared PAM screen.

| Fixture | Median CLI wall ratio | Wall range | Median CLI peak RSS ratio |
| --- | ---: | ---: | ---: |
| Gradient | 0.689 | 0.688–0.702 | 1.076 |
| Alpha logo | 0.588 | 0.582–0.666 | 0.599 |
| Photopea UI | 1.320 | 1.282–1.441 | 0.955 |

The same revision also met the direct level 1 targets on
Linux ARM64 under OrbStack. Build for
`aarch64-unknown-linux-musl` and run both tools in the same
guest on CPUs 0–3, with default threads and BusyBox time's
peak RSS measurement. Each fixture retained five alternating
pairs. Independent Linux ARM64 dwebp recovered the source,
and each candidate file matched its macOS trial byte for byte.

| Fixture | Median wall ratio | Wall range | Median peak RSS ratio |
| --- | ---: | ---: | ---: |
| Gradient | 0.493 | 0.488–0.494 | 0.958 |
| Alpha logo | 0.380 | 0.376–0.458 | 0.670 |
| Photopea UI | 0.787 | 0.776–0.894 | 0.916 |

### Check neighboring effort levels in the fast selector

Apply the equal-neighbor selector to `1c204d9` and replay
the 13 prepared development PAMs on macOS ARM64. For each
source, compare current L1, trial L0/L1/L2, and pinned
`cwebp -z 1 -exact -mt`. Independent dwebp reproduced the
source samples in all 65 output files, including hidden RGB.
The shortcut changed L1 on the gradient, alpha logo and
Photopea. Its logo file was 24,348 bytes while L2 wrote
24,722 bytes. The shortcut left ten L1 files unchanged.
Texture-18 and both unscaled development alpha synthetics
still exceeded cwebp's size.

For the three changed fixtures, compare the shortcut
with the ordinary L0 search at L1 and retain it as a
candidate from L2 upward. The observed L0/L1/L2 sizes were
14,294/12,998/4,358 for the gradient, 28,440/24,348/24,348
for the logo, and 32,782/32,782/31,508 for Photopea. All
nine outputs decoded exactly with dwebp. Keeping the
ordinary L0 work at L1 restores monotonicity in these
cases and adds a full encode search to the shortcut. In
five admitted macOS pairs per fixture and thread mode,
the default-thread wall ratios against cwebp were 1.969
for the gradient, 48.667 for the logo and 37.290 for
Photopea. This version leaves the L1 wall gap open.

Share the fast stream at L0 and L1 for images admitted by
the selector and retain it in the deeper search. On native
Linux x86-64, L0 and L1 were byte-identical in the three
affected fixtures. L2 produced 4,358 bytes on the gradient,
24,348 on the logo and 31,508 on Photopea. The timed files
matched their preflights and independent dwebp recovered
the original RGBA. Five alternating L1 pairs per fixture
and thread mode used CPUs 0–3.

| Fixture | L1 trial / cwebp bytes | One-thread wall | Default-thread wall | Default-thread peak RSS |
| --- | ---: | ---: | ---: | ---: |
| Gradient | 12,998 / 13,442 | 1.497 | 1.466 | 0.934 |
| Alpha logo | 24,348 / 24,624 | 0.604 | 0.594 | 0.667 |
| Photopea UI | 35,626 / 35,856 | 1.143 | 1.112 | 0.905 |

The shared floor restores the logo's effort ordering and
meets its L1 targets with either thread setting. It raises
Photopea's L0 size from 32,782 to 35,626 bytes. Gradient
and Photopea still trail cwebp in native wall time. The
trial is preserved locally at `ac5e003` on
`campaign/webp-l1-shared-floor`.

Lower the fast selector's minimum from 1,048,576 to 65,536
pixels and compare the seven medium development inputs
on native Linux. All output samples matched under dwebp.
The synthetic-04 and synthetic-12 L1 streams grew from
4,802 to 5,052 bytes and from 3,074 to 3,276 bytes. The
other five streams stayed byte-identical, including
texture-18. The threshold remains unchanged in the
shared-floor trial.

### Replay the shared floor with parallel predictor work

Combine the shared effort floor with the mode-specific
predictor loop, residual runs, parallel tile rows and
fixed-cache stream overlap described below. At levels
0, 1 and 2 the three native test images reproduced
the shared-floor hashes. All timed L1 files matched
their preflights and exact RGBA under dwebp. Five pairs
per fixture and thread mode used CPUs 0–3.

| Fixture | One-thread wall ratio | Default-thread wall ratio | Default-thread wall range | Default-thread peak RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| Gradient | 1.010 | 0.571 | 0.567–0.586 | 0.939 |
| Alpha logo | 0.662 | 0.535 | 0.531–0.547 | 0.666 |
| Photopea UI | 1.132 | 0.994 | 0.939–1.125 | 0.902 |

The gradient meets the default-thread L1 targets.
Its one-thread wall range was 1.006–1.014. Photopea
still has a one-thread wall gap and its default-thread
wall range crosses 1.00. The code is preserved locally
at `3a97ea8` on `campaign/webp-l1-parallel-floor`.

### Reduce the cost of scoring predictor tiles

Profile the automatic selector in an isolated Linux x86-64
build with line tables and frame pointers. Pin CPUs 0–3 and
record user-space `cpu-clock` at 997 Hz while encoding each
prepared PAM 40 times at level 1. The gradient's predictor
forward and mode dispatch functions accounted for 84.5% of
sampled self weight. Photopea used the subtract-green path,
with samples spread across matching, histogram clustering
and bitstream emission.

Keep the tile's mode order, residual histograms and fixed-point
cost. Stop at the first zero-cost mode. Then try dispatching to
a mode-specific loop once per tile, counting equal residuals
as runs, and distributing tile rows across the existing Rayon
pool on inputs of at least 1,048,576 pixels. Each variant adds
one of these changes to the preceding variant.

On the native 9950X, rotate the unmodified selector, variant
and `cwebp -z 1 -exact -mt` through all six tool orders on
CPUs 0–3 with default threads. Every trial preserved the
selector's output bytes and every tool decoded to the
source PAM with pinned dwebp. The table shows the gradient's
paired wall ratios.

| Variant | Trial / original selector | Trial / cwebp | Trial / cwebp range |
| --- | ---: | ---: | ---: |
| Zero-cost stop | 0.980 | 1.477 | 1.438–1.536 |
| Mode-specific loop | 0.774 | 1.175 | 1.130–1.205 |
| Residual runs | 0.689 | 1.031 | 1.019–1.053 |
| Parallel tile rows | 0.371 | 0.554 | 0.548–0.563 |

In the parallel trial, the gradient and logo retained
12,998 and 24,348 bytes with cwebp peak RSS ratios of 0.934
and 0.667. The logo's cwebp wall ratio was 0.514
(0.490–0.533). Photopea retained 35,626 bytes with a peak
RSS ratio of 0.901. Its wall ratio was 1.052 (0.978–1.132),
leaving the native Photopea wall gate open.

Fusing the subtract-green copy with the transform preserved
the files but left Photopea at 1.064× cwebp wall in a separate
six-round capture. The zero-cost stop alone also preserved
the normal macOS CLI Fast outputs from PNG across five
admitted pairs per fixture, with all three wall ranges
crossing the original selector.

Apply only the predictor changes to the existing production
transform search. The native x86-64 default-thread screen
kept five pairs per case and preserved the original bytes
and exact PAMs. Trial-to-baseline wall ratios were 0.972
(0.933–0.982) for the gradient at level 1, 1.017
(1.002–1.030) for camera at level 6 and 1.005 (0.952–1.076)
for coffee at level 6. The narrower automatic path accounts
for most of the gradient's improvement. Keep the predictor
trial isolated while the regressions and single-thread
behavior are unresolved. The camera level 9 run was stopped
after repeated host-load rejections.

### Pass packed RGB8 to the lossless encoder

Compare macOS CLI Fast builds with the same automatic selector
and zero-cost predictor stop from the trial above. Let the
candidate unpack RGB8 directly into Webpkit's working pixels
instead of first allocating a full RGBA8 buffer. The three
PNG fixtures retained five admitted pairs each and produced
identical WebP files and independently decoded PAMs. One
Photopea round failed the host-load gate.

| Fixture | Trial / prior wall | Wall range | Trial / prior peak RSS |
| --- | ---: | ---: | ---: |
| Gradient (RGB8) | 0.989 | 0.982–1.042 | 0.825 |
| Alpha logo (RGBA8) | 0.996 | 0.920–1.011 | 1.002 |
| Photopea UI (RGBA8) | 0.985 | 0.916–1.117 | 1.012 |

This isolates the temporary-buffer change in the prototype.
The gradient's peak RSS fell by 17.5%. The wall ranges crossed
the prior build on all three fixtures.

### Compare packed RGB8 and RGBA8 samples

Use the same macOS CLI Fast PNG protocol with the automatic
selector and zero-cost predictor stop. Photopea's PNG stores
RGBA8 with all alpha bytes opaque. The WebP decoder returns
RGB8 for that output. Compare the packed channels directly
and require alpha 255 at every pixel. The other two fixtures
compare matching sample layouts.

Across five admitted pairs per fixture, all candidate files
remained byte-identical to the prior build. Photopea's paired
wall ratio was 0.850 (0.814–0.872) and peak RSS ratio was 1.009.
Both other fixture wall ranges crossed 1.00. The separate
five-pair Photopea comparison with pinned cwebp still had a
wall ratio of 1.131 (1.070–1.157) and peak RSS ratio of 0.956.
The two tools wrote 35,626 and 35,856 bytes respectively and
independent dwebp recovered the exact source samples from each.

### Run fixed-cache stream candidates concurrently

Combine the parallel predictor, packed RGB8 encode and packed
sample check with a Rayon join for the two fixed-cache parser
paths. One task accumulates the global histogram and writes the
plain stream. The other plans and writes the best grouped
stream. Retain the plain stream on a tie.

The bundled macOS CLI trial from PNG preserved all three WebP
files across five admitted pairs per fixture against the prior
prototype. All three fixtures also retained five default-thread
pairs against cwebp. Pinned dwebp recovered the exact source from
both tool outputs. The gradient and alpha logo met the wall,
memory and bytes targets in this capture. Photopea still exceeded
the wall target.

| Fixture | Trial / cwebp bytes | Median wall ratio | Wall range | Median peak RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| Gradient | 12,998 / 13,442 | 0.384 | 0.374–0.396 | 0.906 |
| Alpha logo | 24,348 / 24,624 | 0.558 | 0.534–0.617 | 0.602 |
| Photopea UI | 35,626 / 35,856 | 1.108 | 1.075–1.156 | 0.959 |

With one Rayon thread and cwebp run without `-mt`, the files
stayed identical to the default-thread outputs. Five pairs
per case gave wall ratios of 0.608, 0.661 and 1.192 and peak
RSS ratios of 0.895, 0.596 and 0.946, respectively. Photopea's
wall range was 1.142–1.584. Two attempted pairs failed the
host-load gate.

On Linux ARM64 under OrbStack, repeat the direct PAM test on
CPUs 0–3 with BusyBox time. Five pairs per fixture and thread
mode produced byte-identical trial files to macOS. All three
met the direct wall, RSS and byte targets in both modes.
Default-thread wall and peak RSS ratios were 0.245/0.960
for the gradient, 0.345/0.671 for the alpha logo and
0.741/0.922 for Photopea. With one thread they were
0.415/0.963, 0.365/0.671 and 0.822/0.915 respectively.

For the macOS Photopea PNG run, enable img's verbose and
JSON diagnostics and cwebp's `-v`. Across five admitted
pairs the output hashes matched the normal CLI capture.
Img's median process wall was 42.3 ms, with 10.2 ms timed
around its encode call and 25.2 ms in the admitted job
outside that call. Cwebp's median process wall was 37.7 ms
and its reported input read and encode medians were 19
and 14 ms. The tools time different internal boundaries.

An instrumented img build split the same job into source
PNG decode (5.9 ms), output WebP decode (4.6 ms), exact
sample and metadata checks (1.1 ms), and publication
(11.1 ms). Values are medians of five admitted pairs with
unchanged output hashes. The publication section includes
the file and directory syncs required by img's contract.
Cwebp 1.6.0's file output uses `fwrite` and `fclose`.
[Publication contract](CODEC-BOUNDARY.md)

Repeat the comparison with both tools writing to stdout.
All ten pairs matched the original output hashes. Photopea's
default-thread wall ratio was 0.773 (0.754–1.122) and peak
RSS ratio was 0.938. With one thread the ratios were
0.814 (0.810–0.818) wall and 0.926 RSS. The default-thread
spread still crosses 1.00.

In the matched-publication comparison, both tools again
write to stdout. The same harness stages each output in the
destination directory, syncs it, links without clobbering,
unlinks the staging name, and syncs the directory. The wall
interval includes the harness's publication. Peak RSS is
measured for the encoder process. Five admitted pairs per
mode preserved all output hashes.

| Photopea mode | Wall ratio | Wall range | Encoder peak RSS ratio |
| --- | ---: | ---: | ---: |
| Default threads | 0.782 | 0.765–0.955 | 0.942 |
| One thread | 0.841 | 0.810–0.844 | 0.935 |

On native x86-64, repeat the six-order direct PAM capture
on CPUs 0–3. All three files remained identical to the
selector's output. Photopea's default-thread median wall
and peak RSS ratios against cwebp were 0.952 and 0.897.
The wall range of 0.905–1.046 still crosses 1.00.

In a second native capture, compare the same concurrent-stream
build with a clustering variant. Heapify the initial pairs in
one pass and skip reinserting unchanged deltas or nonnegative
deltas once the group count is within the limit. The nine
focused clustering tests passed, including the comparison
with the reference planner. All three files stayed identical.
Photopea's wall ratio against concurrent streams was 1.009
(0.946–1.051). Against cwebp, the concurrent-stream build ran
at 0.931 (0.897–0.992) and the heap variant ran at 0.935
(0.907–0.958). Keep the existing heap.

With one thread for both tools, the concurrent-stream build's
native median wall ratios against cwebp were 1.016, 0.568 and
1.076 for the gradient, alpha logo and Photopea. The gradient
range was 0.999–1.040 and Photopea's was 1.047–1.112. A
separate trial used the high bit of each byte to isolate
borrows during packed residual subtraction. All files stayed
identical. Six native single-thread pairs lowered gradient
wall to 0.971× (0.949–0.976) of the concurrent-stream build.
It ran at 0.991× (0.963–1.001) cwebp wall. Photopea's
trial-to-baseline range crossed 1.00.

### Reuse histogram entropy totals across group comparisons

At `ee1e627`, keep each channel's total, support size and
fixed-point sum of count times log-count. When comparing two
groups with little symbol overlap, add the cached sums and
correct only the shared bins. Retain the existing full
cost calculation for more heavily overlapping supports.
Recompute the cached state after each actual merge.

The focused macOS Rayon lossless suite passed 377 tests and
the alloc-only check passed. In five native x86-64 direct
pairs per fixture, the histogram change in the two-cache
short-copy build preserved both WebP files byte for byte.
The alpha logo's paired wall ratio was 0.976 (0.963–0.998)
and Photopea's was 0.951 (0.920–0.979). Median peak RSS
ratios were 0.993 and 0.994 respectively. These ratios compare
the exact same parser and cache schedule before and after
the histogram change.

The existing macOS CLI Fast path also preserved the three files
byte for byte. The five-pair wall medians were 1.002 on the
gradient, 0.997 on the alpha logo and 1.036 on Photopea. All
three ranges crossed baseline. Keep the histogram trial
isolated while its broader timing effect is unresolved.

A separate exact cache trial skipped the entire write when a
copy ends on its original period. It passed the focused cache
test and preserved both native direct files, but ran at
1.015× and 1.034× wall against the existing two-cache logo and
Photopea builds. The one-cache trial above uses the existing
copy-tail updates.

### Bitmask indexing for optimal-parse costs

At `fb67c95`, size the DP cost ring to the next power of two of
`min(pixel_count, MAX_COPY_LENGTH)`. Read candidate suffix costs
before overwriting the current slot so a maximum-length copy can
still read the suffix it shares with that slot. Use `index & (ring - 1)`
for each lookup.

The native Linux x86-64 run passed all 32 backward-reference tests
with the Rayon and oracle features and 4,096 property cases.
Direct L1 on large, mm-logo-alpha and photopea-ui produced byte-identical
streams in both builds. Independent dwebp decoding recovered the packed
RGBA input. The Linux ARM64 build passed the same direct L1 identity
check on coffee. Build for Linux aarch64 with the same dist profile and
run against the reference RGBA PAM from the pinned Linux ARM64 tools.

The macOS timing variant uses a constant power-of-two mask and
allocates only `min(n + 1, ring)` costs. Five admitted pairs at
coffee L6 and large, photopea-ui and mm-logo-alpha L1 preserved the
same output SHA-256 on each fixture. Paired wall medians ranged
from 0.996× to 1.053× with every fixture's range crossing 1.00.
The experiment stayed outside production.

### Compact optimal-parse decisions

Store each backward-parse decision in one 32-bit word. The VP8L window
fits in 20 bits and the copy length minus one fits in the remaining
12. A zero decision encodes a literal because valid copy distances
start at one. The new test checks the minimum and maximum values.

On native Linux x86-64, three alternating pairs on CPUs 0–3 produced
byte-identical streams in both builds. Independent dwebp decoded the
exact source samples. Median paired peak RSS was 0.801× on large L1,
0.805× on mm-logo-alpha L1, 0.810× on photopea-ui L1 and 0.994× on
coffee L6. The alloc-only check passed, as did 933 Rayon and oracle
tests and 33 focused parser tests with 4,096 property cases.

The same change raised median default-thread peak RSS on the M1 Max
to 1.097× on large L1, 1.113× on mm-logo-alpha L1 and 1.108× on
photopea-ui L1. All outputs were identical and wall medians stayed
within 1.1% of the baseline. The Photopea RSS increase reproduced at
one and four threads. A Rust allocator counter at four threads saw
the peak of live requested bytes fall from 279.5 to 226.8 MiB, while
OS peak RSS rose from 303.4 to 330.0 MiB. The counter measures requested
allocation sizes and the OS measures resident pages. The candidate
stays isolated.

Changing only the initialization to `Vec::with_capacity` followed by
`resize_with` reproduced the increased RSS at one and four threads.

Reapplying the packed decision alone to `93d6530` reproduced the
macOS default-thread RSS increase. Five pairs kept identical files
and independently verified exact RGBA. Paired peak RSS was 1.117×
on Photopea and 1.123× on the alpha logo. The standalone change
remains isolated. The grouped Photopea trial uses both packed
decisions and compact match lists, with different working storage.

The native Linux x86-64 repeat on CPUs 0–3 kept five pairs
per thread mode. For the standard L1 encoder, packing decisions
reduced median Photopea peak RSS from 252.0 to 226.1 MiB at
default threads and from 133.2 to 126.7 MiB at one thread.
Both modes preserved the exact 31,508-byte stream. Paired
wall ratios were 0.992 (range 0.882–1.203) and 0.993
(range 0.984–0.998).

The integrated parser packs decisions on Linux and uses the
original enum layout on other platforms. In five admitted native
default-thread pairs, the Linux build preserved the 31,508-byte
file and reduced median peak RSS from 252.1 to 226.2 MiB
(paired ratio 0.897, range 0.896–0.899). The paired wall ratio
was 1.002 (range 0.993–1.133). In five admitted macOS pairs per
fixture, both files stayed identical and median wall and peak RSS
ratios were within 0.3% for Photopea and the alpha logo. All 34
back-reference tests and the alloc-only check passed on macOS
ARM64 and Linux x86-64.

### Combined transforms at large-image L1

On Linux x86-64, the direct L1 trace returned the transform-free floor
on mm-logo-alpha and photopea-ui, and the standalone predictor on
large. The trace printed each evaluated task's smallest stream just
before `reduce_task_minima` and reproduced the original bytes.

In a separate build, remove `PredictorCross` tasks from
`encode_best_breadth` at L1 for images at or above
`DEEP_CHAIN_MIN_PIXELS`. Decode the prepared lossless WebPs to RGBA8,
encode those samples at L1, and compare with `cwebp -z 1 -exact` on
the corresponding originals. Independent dwebp recovered the same
samples for all 13 development inputs. Twelve img streams stayed
byte-identical. On `photo-01.jpg`, bytes rose from 6,833,190 to
7,680,962 against cwebp's 7,113,156. The wider size check rules out
adopting the size-based pruning rule as tested.

### Earlier investigations

The 2026-11-15 matched-score capture deepened the optimal-parse chain walk to 256 and reduced large.png lossless output from 12,682 to 4,846 bytes. Its wall rose from 8,640 to 40,385 ms. The captured destination gate remained unmet.

The 2026-11-18 lossless comparison recorded camera L9 at 124,614 bytes versus cwebp -z9 at 123,720, coffee L9 at 340,156 versus 336,030, and mm-logo-alpha L1 at 24,720 versus 23,696. These cases do not bound the corpus.

In the earlier shared workflow capture, five-run serial medians for img and cwebp were 1.040 s and 0.309 s on coffee at minimum 80, 1.430 s and 0.393 s on grass at minimum 95, and 1.382 s and 0.364 s on gravel at minimum 90. The achieved scores were 80.42 and 85.82, 95.22 and 95.73, and 90.10 and 94.19, respectively. Host drift ruled out comparison with the img-only runs that followed. [Timed capture](../benchmarks/results/timed-fast-defer.json)

Several searches were rejected on the measured configurations: a trellis inner-loop micro-hoist was slower in all five paired rounds; an all-literal meta-Huffman shot saved 38 bytes on coins L6 while costing 5–11% wall on other inputs; transform-spec hashing found 20 distinct pixel streams among 20 mm-logo-alpha specs. These results do not rule out other changes.

At revision `ddb143b`, 373 lossless library tests passed with 4096 proptest cases, and independent dwebp decoding of L6 chelsea, text and coins matched source RGBA pixels. Native Linux timing was not measured.

## Current encoder profiles

Instruments Time Profiler sampled the symbolized dist encoder on an Apple M1 Max with one Rayon thread. Both profiles passed the host load gate before and after capture. The harness decoded the PNG once, packed RGBA8 samples, encoded once to save the output, then repeated the same encode for at least eight seconds. To reproduce, keep dist optimization and disable stripping, enable line-table debug info, and record the process with the Time Profiler template. For L1 use `Encoder::lossless().effort(Effort::level(1))`. For q90 use `Encoder::lossy().effort(Effort::AUTO).quality(90)`. Both use empty metadata.

| Input and mode | Target-process samples | Leading self-time shares |
| --- | ---: | --- |
| mm-logo-alpha, codec L1 | 54,823 | `find_candidates` 42.2%, cross-color transform leaf frames 17.4% |
| coffee, direct lossy q90 | 8,129 | `trellis_quantize_block` 19.9%, `block_token_cost` 10.4%, `bit_cost` 6.7% |

Independent dwebp decoding of the 24,720-byte L1 output reproduced the source samples, including hidden RGB. Coffee produced 59,772 bytes at SSIMULACRA2 81.94. The shares use sample weights for the leaf frame of the target process. The profile covers the first encode and one repeat for L1, and the first encode and 98 repeats for q90.

## Cross-color residual experiment

On an Apple M1 Max, five admitted paired rounds of the Fast lossless WebP workflow produced 35 byte-identical pairs. All 70 outputs passed independent fidelity checks. One attempt was discarded for an overlapping Cargo build. The candidate-to-baseline ratios were 1.058 [1.045, 1.072] for wall time, 0.998 [0.994, 1.001] for peak RSS and 1.000 for output bytes. On mm-logo-alpha, the candidate was at least 6.3% slower in each paired round. The baseline implementation remains in use.

To reproduce, build the dist binaries from `48dc91f` and from that revision with `residual_magnitude` in `codecs/webpkit/src/lossless/transform/cross_color.rs` evaluating `u32::from(i8::from_ne_bytes([byte]).unsigned_abs())` for its input byte. Run `benchmarks/codecs/workflow.py` in Fast lossless WebP mode on `coffee.png`, `large.png`, `grass.png`, `camera.png`, `chelsea.png`, `mm-logo-alpha.png` and `photopea-ui.png` under `benchmarks/corpus` with both binaries, five kept rounds and one Rayon thread.

## Current direct lossy size sweep

### Skip final reconstruction in payload-only encodes

Encode the VP8 payload from the planned macroblocks and drop
the working YUV planes before partition emission. The
reconstruction checks retain the planes and apply the filter
described in the encoded frame. The 56 focused frame tests
passed, including production payload equality with the
reconstructed path and the decoder reconstruction checks.

On macOS ARM64, compare the normal CLI Balanced quality 90
path at default threads. Five alternating pairs per fixture
produced identical WebP files and identical independent
dwebp outputs. The ratios compare the payload-only build
with its original CLI build.

| Fixture | Median wall ratio | Wall range | Median peak RSS ratio |
| --- | ---: | ---: | ---: |
| Coffee | 0.944 | 0.925–1.074 | 1.004 |
| Gradient | 0.908 | 0.889–0.922 | 1.000 |
| Alpha logo | 0.990 | 0.962–0.999 | 1.011 |
| Photopea UI | 0.965 | 0.922–1.044 | 1.002 |

The gradient's wall time fell by 9.2%. The peak RSS changes
were small in this capture.

### Matched-score quality sweep

On the seven campaign inputs, img Balanced and cwebp 1.6.0 at methods 4 and 6 each produced a verified score at every quality from 0 through 100 in steps of five. All 441 outputs were byte-identical between the single-thread and default-thread configurations. Eleven of 21 input and target-score pairs had adjacent qualities that bracketed the score in all three tools. Across those pairs, the interpolated img byte ratios ranged from 0.962× to 1.295× against method 4 and from 0.993× to 1.295× against method 6. On `large.png` at score 80, the interpolated estimates were 21,068 bytes for img and 16,274 for both methods. This sweep established size and score. Wall and RSS require the paired replay of the bracketing encodes.

Use `img convert --format webp --quality Q --effort balanced` and `cwebp -q Q -m M -exact -alpha_q 100 -metadata all`. Set `RAYON_NUM_THREADS=1` for the single-thread configuration. For the default configuration, unset it and pass `-mt` to cwebp. Score every result through `benchmarks/codecs/verify.rs`. Use the adjacent bracket and linear byte interpolation in `benchmarks/codecs/jpeg/matching.py` at scores 80, 90 and 95.

### Matched direct lossy timing on Linux

On native Linux musl x86-64 (Ryzen 9 9950X, CPU affinity to four physical cores), 11 of 21 input and target pairs bracketed the target in all three tools. Those brackets retained five interleaved rounds per fixture in both thread configurations. All timed files matched the hashes of the scored sweep files. There were 141 rejected or deferred single-thread attempts and two default-thread attempts. The direct lossy binary predates the W3 change to lossless sub-images.

| Threads | cwebp method | img / cwebp wall | img / cwebp peak RSS | img / cwebp bytes |
| --- | ---: | ---: | ---: | ---: |
| One | 4 | 5.762× | 2.913× | 1.063× |
| One | 6 | 2.323× | 2.960× | 1.087× |
| Default | 4 | 3.019× | 2.915× | 1.063× |
| Default | 6 | 1.180× | 2.935× | 1.087× |

The table gives geometric means over matched input and score pairs. Wall uses the median of five linearly interpolated bracket measurements. Peak RSS uses the greater of the two bracket medians from three fresh encoder launches under `/usr/bin/time -f %M`. The latter avoids charging the benchmark runner's inherited RSS to short-lived encoders. Under default threading at score 80, img was 0.793× method 6 wall on photopea-ui and 6.954× on mm-logo-alpha.

### Short-copy search for lossy alpha

For alpha planes of at least 1,048,576 pixels, try the
distance-one and previous-row parse. When copies cover at
least 90% of the plane, emit the best of the plain and
subtract-green candidates using the existing cache and
group search. Preserve the four outer alpha filters and
the legacy search on planes below the thresholds.

On the 4.7-megapixel alpha logo, five admitted macOS
Balanced quality 90 CLI pairs produced identical dwebp
decoded pixels from 93,280-byte trial files and 93,068-byte
baseline files. The trial's paired wall ratio was
0.0227 (0.0225–0.0230) and peak RSS ratio was 0.491.
The alpha payload grew from 24,124 to 24,336 bytes.

Add a sorted color-indexing candidate and repeat on native
Linux x86-64 using prepared RGBA PAM on CPUs 0–3. The five
default-thread pairs preserved the decoded pixels and
gave wall and peak RSS ratios of 0.037 and 0.617. The
color-indexed alpha payload was 24,173 bytes in the
93,118-byte trial. On this source, pinned cwebp at quality
90 and alpha quality 100 wrote 25,437 alpha bytes at
method 4 and 23,262 at method 6. This compares exact alpha
payloads independently of the lossy RGB score. Both
short-copy variants still need alpha-fixture coverage and
a matched-score replay of the full file.

Try the adjacent-row offsets, two- and three-row offsets,
and distance-one or previous-row lookahead alongside the
basic parse for each transform. The native untimed quality
90 screen reproduced the baseline's decoded pixels on
the logo and on two diagnostic patterns made by expanding
the development synthetics 4× with nearest-neighbor
sampling. The logo went from 93,068 to 92,770 bytes.
The two patterns went from 57,020 to 56,646 and from
34,606 to 34,284 bytes. The 14 alpha tests and 27 focused
lossless tests passed. The macOS CLI kept five quality 90
pairs for the logo and independently reproduced identical
decoded pixels. The median wall ratio was 0.0817
(0.0812–0.0830), with a peak RSS ratio of 0.617.

The native logo rate comparison brackets SSIMULACRA2 80
with qualities 50 and 55 in img and both cwebp methods.
Each of the six outputs preserves the source alpha under
dwebp. Adjacent linear interpolation gives 76,125 bytes
for img, 64,141 for method 4 and 61,072 for method 6.
The size ratios are 1.187 and 1.246. The speed gain is
measured against the prior img build at quality 90. A
matched-score timing and RSS comparison, production
alpha coverage and the holdout remain open.

### Replay the logo at matched score with codec level 9

Screen the parser-menu build at qualities 45, 50, 55, 60
and 65 on native x86-64. Sharp YUV, segment smoothing,
filter strength zero, frequency sharpening, a second
entropy pass, and sharp YUV with filtering disabled each
left the estimated score-80 size above both references or
failed to bracket the score. Explicit codec effort 9
bracketed score 80 at qualities 55 and 60. Its estimated
size was 63,909 bytes, down from 76,125 at automatic
effort in the same build.

Replay the six bracketing encodes using the same prepared
RGBA PAM and CPUs 0–3 with default threads. Rotate each
encode through every order position in six admitted
rounds. The cwebp PAM output hashes matched the previously
scored PNG-source outputs. Independent dwebp verified
the source alpha in all six preflight files. Every timed
output matched its preflight hash. Interpolate wall
within each score bracket before taking the median
paired ratio. Take the greater of the two bracket
medians for each tool's peak RSS.

| Reference | Trial / reference bytes | Wall ratio | Wall range | Peak RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| Method 4 | 63,909 / 64,141 | 10.590 | 10.516–10.651 | 0.663 |
| Method 6 | 63,909 / 61,072 | 0.733 | 0.729–0.742 | 0.574 |

For the logo at score 80, the method 4 wall target and
method 6 byte target remain open. This is a direct
single-fixture result.

### Reduce work in the logo alpha path

Set the outer alpha filter to None in the level-9 native logo
trial. Both score-80 bracket files matched the exhaustive
filter search byte for byte. The existing Fast filter
estimator instead chose Gradient and added 7,966 bytes
at each endpoint. In six admitted rounds, the unfiltered
trial's matched wall ratios against cwebp were 3.907 for
method 4 and 0.271 for method 6. The bracket files and
their exact alpha stay the same, so the method 6 size gap
remains.

Reuse the short-copy parses across alpha transforms with
the same pixel layout. This reduced the quality-55 wall
ratio against the separate parses to 0.983 (0.967–0.995)
in eight admitted native rounds with identical files.
Profiling the resulting unfiltered encode attributed
23.2% of sampled user-space weight to filling candidate
histograms. During the cache-size sweep, remember only the
last occurrence of each alpha value in a copy's cache
suffix, in write order. This preserves the last write to
every cache slot, including slot collisions. In a second
eight-round capture the full encode ran at 0.660×
(0.629–0.666) the previous trial's wall, with identical
WebP bytes. Median wall was 0.308 s. A VP8-only diagnostic
wrote the same VP8 payload in 0.186 s. Method 4 wrote its
complete file at the tested upper bracket in 0.123 s.
The shared-parse and cache changes remain experimental.

In the current encoder, borrow the source alpha at full
quality and reuse it for the unfiltered candidate. Build
a raw payload only when its length can improve the current
winner. The 14 alpha tests and the alloc-only build passed.
Five macOS quality-55 PAM pairs using codec effort 9 and
no outer alpha filter produced identical WebP files with
exact alpha under dwebp. The paired peak RSS ratio was
0.963 and the wall ratio was 0.997. This isolates the
allocation change in the current encoder.

### Score intra-4×4 reconstructions in place

Each predictor overwrites the current 4×4 block and
reads its neighbors. Reconstruct and score each candidate
in that block. Use the quantizer's last nonzero index
to skip empty residuals and dispatch DC-only blocks to
the existing DC inverse transform.

At codec effort 9 and quality 55, ten native x86-64 logo
rounds preserved the VP8 payload and the full
short-copy trial file. The VP8-only paired wall ratio
was 0.857 (0.837–0.900) and the full encode ratio was
0.911 (0.892–0.923). The 56 frame and 11 inverse-transform
tests passed.

Five macOS PAM pairs per fixture compared the same
change in the current VP8 encoder, at effort 9 and
quality 55. All payloads matched byte for byte.

| Fixture | Trial / prior wall | Wall range | Trial / prior peak RSS |
| --- | ---: | ---: | ---: |
| Gradient | 0.925 | 0.888–0.946 | 1.002 |
| Alpha logo | 0.924 | 0.904–0.942 | 1.001 |
| Photopea UI | 0.926 | 0.919–0.960 | 1.000 |
| Coffee | 0.989 | 0.945–1.016 | 1.000 |

### Skip redundant VP8 predictions on uniform edges

When the reconstructed neighbors give every whole-block mode
the same prediction, encode the first mode once. For intra-4×4,
also require a uniform top-right edge. The predictor shortlist
then breaks its distortion tie in mode order, so encode its
lowest signaling-cost mode once. The checks cover every
predictor and exercise the top-right edge separately.

Repeat the five-pair macOS PAM capture above at effort 9 and
quality 55, using the in-place reconstruction as the baseline.
All VP8 payloads matched byte for byte.

| Fixture | Trial / prior wall | Wall range | Trial / prior peak RSS |
| --- | ---: | ---: | ---: |
| Gradient | 0.861 | 0.789–0.885 | 1.001 |
| Alpha logo | 0.689 | 0.673–0.694 | 1.001 |
| Photopea UI | 0.791 | 0.741–0.809 | 1.001 |
| Coffee | 0.983 | 0.952–1.033 | 1.012 |

On native x86-64 the combined shortcuts, run with the
experimental unfiltered alpha encoder described above, took
0.079 s median for the logo's VP8 payload and 0.205 s for the
complete WebP at quality 55. Method 4 completed in 0.122 s at
the tested upper bracket. Ten admitted rounds comparing the
combined shortcuts with the whole-block shortcut alone had
a paired full encode ratio of 0.765 (0.740–0.788) and a
VP8-only ratio of 0.560 (0.549–0.612). The full WebP and VP8
payload matched their corresponding controls in every round.

### Replay matched-score logo after the alpha palette change

Index alpha palettes using the green byte, which carries
every source value in the headerless stream. A fixed lookup
table reproduces the sorted color map and its bundled
indices. In ten admitted native quality-55 rounds, this
change preserved the full logo WebP and reduced the paired
wall ratio to 0.928 (0.904–0.955). Median peak RSS fell from
92.4 MB to 75.1 MB. The VP8-only control's paired wall
ratio was 0.999. Both binaries also included an alpha
cache-width shortcut. On its own, that shortcut preserved
bytes but had overlapping wall measurements against its
unchanged VP8 control, so the combined trial below leaves
the cache-width sweep intact.

Rank the four outer filters by the estimated no-cache
VP8L size after a run and previous-row copy parse. The
estimate picked the same complete WebP as exhaustive
filtering at quality 55 on the logo and on both 4×
synthetic patterns above. The smaller versions of those
synthetics still use the existing residual estimate. It
selected a gradient filter that produced 866 and 773 alpha
bytes, versus 57 and 52 for the exhaustive vertical filter.
All five cases retained exact alpha at qualities 55 and 90.
Combine the large-plane filter estimate, the
indexed palette, short-copy parse reuse, and the uniform-edge
VP8 build. Replay the same two quality settings per encoder
against pinned cwebp on native x86-64, CPUs 0–3. All bracket
files matched the prior capture byte for byte, and dwebp
verified exact alpha. Interpolate the six admitted rounds
at SSIMULACRA2 80 using the method above.

| Reference | Trial / reference bytes | Wall ratio | Wall range | Peak RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| Method 4 | 63,909 / 64,141 | 1.685 | 1.562–1.718 | 0.499 |
| Method 6 | 63,909 / 61,072 | 0.113 | 0.103–0.115 | 0.436 |

The trial took 0.209 s median at the matched score. Method 4
wall time and method 6 output bytes remain above target.
The alpha search changes remain experimental.

### Overlap lossy color and alpha encoding

Estimate the filtered alpha rate directly from its bytes.
Count literal symbols and the same run and previous-row
copies without expanding the plane to ARGB or storing
tokens. A property test matched the expanded-plane
estimator on arbitrary, repeated-row and solid inputs.
Ten native quality-55 pairs preserved the logo file and
reduced wall to 0.945× (0.914–0.980). At qualities 55
and 90, this estimator matched the exhaustive alpha
payload on the logo and the two 4× synthetics. On the
generated batch inputs for seeds 900 and 901 it chose
vertical instead of horizontal filtering, adding three
alpha bytes each. Independent dwebp verified exact alpha
on all eight inputs in the filter screen.

Reuse last-occurrence positions and copy prefix costs
across the raw, unbundled palette and subtract-green
trials. Bundled palettes still build their own summary.
Ten more native quality-55 pairs preserved the logo
file, with a wall ratio of 0.928 (0.914–0.950). A
property test matched the ordinary transformed-plane
histogram for every cache width.

Run the VP8 frame and ALPH encoders concurrently for
large transparent inputs using the Fast alpha setting.
On native x86-64, ten pairs at quality 55 gave a
0.600× ratio (0.572–0.619) against the same work in
sequence. Peak RSS increased from 69.2 MB to 115.2 MB.
The last round of matched-score measurements used the
same six quality brackets, CPU affinity and dwebp
checks as above. The trial preserved all bracket hashes
and took 0.096 s median at SSIMULACRA2 80.

| Reference | Trial / reference bytes | Wall ratio | Wall range | Peak RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| Method 4 | 63,909 / 64,141 | 0.805 | 0.788–0.825 | 0.831 |
| Method 6 | 63,909 / 61,072 | 0.053 | 0.053–0.054 | 0.722 |

The default-thread native logo case meets the method 4
targets in this trial. Method 6 still produces a smaller
file at the same score. Of the 2,837-byte gap, 563 bytes
are in ALPH and about 2,272 bytes are in the VP8 payload.
With one CPU and one Rayon thread,
the measured wall ratios were 1.226 (1.217–1.231) against
method 4 and 0.128 (0.127–0.130) against method 6. Peak
RSS ratios were 0.524 and 0.443. Six rounds were admitted
after one host-load discard. All bracket hashes matched
the default-thread capture.

The two generated alpha batch inputs also produced
identical files with sequential and overlapping encode,
with exact alpha under dwebp. In five native quality-55
pairs each, the wall ratios were 0.926 for seed 900 and
0.883 for seed 901. Peak RSS increased from 46.9 to
56.7 MB and from 87.7 to 106.7 MB. These are individual
encodes. Fixed-memory batch throughput and peak RSS still
need qualification.

On macOS ARM64, six quality-55 pairs reproduced the
native hashes for the overlapping trial and method 4.
The trial ran at 0.563× (0.549–0.568) the sequential
trial's wall time and 0.763× (0.748–0.769) method 4's.
Its median peak RSS was 135.4 MB, versus 123.8 MB for the
sequential trial and 143.4 MB for method 4. This compares
the lower trial bracket with the upper method 4 bracket.
The full matched-score capture also reproduced all six
native bracket hashes and kept six rounds after eight
preflight delays and one host-load discard. At score 80,
median wall was 0.116 s. The paired wall ratios were
0.758 (0.756–0.771) against method 4 and 0.027
(0.0266–0.0273) against method 6. Peak RSS ratios were
0.947 and 0.765. The native byte comparisons therefore
also apply to the macOS result.

The experimental source is preserved locally at
`3704119` on `campaign/webp-alpha-overlap`.

### Reduce the serial alpha search

Compare chunked pixel matching, duplicate-parse removal
and merged cache updates across consecutive copies. In
separate ten-pair Linux x86-64 captures with one CPU and
one Rayon thread, all trials preserved the quality-55
logo file. Their median wall ratios versus the overlapping
prototype, run with one thread, were 1.060, 1.016 and
1.008. Keep the existing matching and cache walks.

Remove subtract-green from the short-copy alpha path and
retain raw and indexed alpha. Ten one-thread quality-55
logo pairs gave a wall ratio of 0.867 (0.859–0.874). The
full files matched across eight transparent inputs at
qualities 55 and 90, and dwebp confirmed exact source
alpha. A one-parser screen found that the run and
previous-row parser with one-pixel lookahead reproduced
the existing alpha payload on all eight at quality 55.
Run just that parser for the raw and indexed candidates.
Ten further pairs gave a wall ratio of 0.859
(0.825–0.895) against the trial that removed only
subtract-green, with identical logo files.

Replay the score-80 brackets with one CPU and one Rayon
thread. All six rounds were admitted, all bracket hashes
matched the previous captures, and independent dwebp
verified exact alpha. The trial's median interpolated
wall was 0.185 s.

| Reference | Trial / reference bytes | Wall ratio | Wall range | Peak RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| Method 4 | 63,909 / 64,141 | 0.921 | 0.912–0.944 | 0.525 |
| Method 6 | 63,909 / 61,072 | 0.096 | 0.095–0.098 | 0.444 |

With default threads on CPUs 0–3, six more rounds
reproduced the same files. Matched-score median wall was
0.075 s. The wall ratios were 0.620 (0.598–0.639) against
method 4 and 0.042 (0.041–0.043) against method 6. Peak RSS
ratios were 0.596 and 0.516. The reduced parser also
reproduced all 16 quality-55 and quality-90 files from
the eight-input alpha screen. The 941 release tests with
Rayon and the decoder oracle and the alloc-only check
passed. The experimental source is preserved locally
at `a58a2e2` on `campaign/webp-alpha-serial`.

Repeat the matched brackets on Linux ARM64 under OrbStack
with the same reduced alpha build and pinned libwebp.
Use CPU 0 in the one-thread capture and CPUs 0–3 in the
default capture. Both kept six rounds. The one-thread
run discarded three rounds after the load check. The
physical host also passed the checks before and after
the session. All six preflight files in both modes
reproduced the native x86-64 hashes and exact source alpha.

| Threads | Trial median wall | Method 4 wall ratio | Method 4 wall range | Method 4 peak RSS ratio | Method 6 wall ratio | Method 6 peak RSS ratio |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| One | 0.251 s | 0.809 | 0.716–0.843 | 0.526 | 0.051 | 0.444 |
| Default | 0.137 s | 0.776 | 0.649–0.965 | 0.605 | 0.028 | 0.513 |

Replay the four method 4 and trial brackets on macOS
ARM64 with the same reduced alpha build. Eight rounds
in each thread mode reproduced the native bracket hashes
with exact alpha under dwebp. The one-thread capture
had nine load delays before rounds.

| Threads | Trial median wall | Method 4 wall ratio | Wall range | Method 4 peak RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| One | 0.242 s | 0.903 | 0.886–0.908 | 0.844 |
| Default | 0.101 s | 0.665 | 0.654–0.680 | 0.797 |

Against the unmodified Fast alpha path at codec effort 9,
the reduced search produced smaller files in ten of the
16 quality-55 and quality-90 comparisons and identical
files in the other six. The logo saved 6,890 bytes at
each quality. Both builds preserved source alpha under
dwebp on all eight fixtures. This was an untimed check.

### Refine the logo rate sweep

Keep the experimental Fast alpha path and codec effort 9.
Vary the segment count, spatial-noise shaping, and deblock
strength and sharpness on native x86-64. The smallest
tested file to reach score 80 used three segments, spatial-noise
shaping 0, deblock strength 100, and quality 64. It wrote
62,336 bytes at score 80.080. One segment and deblock strength
100 at the same quality wrote 62,350 bytes at score 80.120.
Independent dwebp reproduced the source alpha in both files.

In a cwebp sweep at qualities 50 through 55, method 6
reached score 80.167 at quality 54 with 61,054 bytes.
The smallest passing trial was 2.1% larger. Interpolating
the narrower method 6 bracket gives 60,882 bytes at score
80. This screen measures size and decoded fidelity. The
wall and RSS captures above used the earlier tuning.

Repeat at qualities 61–65 and 68 with the reduced alpha
path and the stronger deblock, three-segment tuning.
Test a second and third entropy pass, sharp YUV, frequency
sharpening, segment smoothing, and two combinations with
the second pass. Across the 48 encodes, the smallest file
to reach score 80 still used 62,336 bytes.

### Reallocate the logo's chroma quantization

Start from the same three-segment tuning and apply VP8's signed
chroma DC and AC quantizer deltas to each segment. Write the
same deltas in the control header. Run the direct encoder at
effort 9 on macOS ARM64. The zero-delta control reproduced
62,336 bytes at score 80.080.

First sweep AC −12, −8, −4, +4, +8 and +12 at qualities
62, 64 and 66 with DC zero. Then test qualities 56, 58, 60
and 61 with (DC, AC) pairs (0, −4), (−6, −4), (+6, −4),
(−6, −2) and (−6, −6). Pinned dwebp recovered exact alpha
for all 39 files including the control. The encoder and
decoder also agreed on the reconstructed planes in the
tuning test with nonzero, mixed-sign deltas.

| Quality | Chroma DC / AC | WebP bytes | Decoded score |
| --- | --- | ---: | ---: |
| 64 | 0 / 0 | 62,336 | 80.080 |
| 58 | −6 / −4 | 61,484 | 79.607 |
| 60 | −6 / −4 | 61,706 | 80.347 |
| 61 | −6 / −4 | 61,706 | 80.347 |
| cwebp method 6, 54 | Reference settings | 61,054 | 80.167 |

The smallest passing trial saved 630 bytes and remained
652 bytes larger than the passing method 6 reference.
Interpolating at score 80 gives 61,602 bytes for the
trial and 60,882 for method 6. This was an untimed rate
screen on the logo. Keep the deltas experimental.

At quality 60 with those deltas, the logo's ALPH payload
is 23,825 bytes versus method 6's 23,262. The VP8 payload
is 37,833 versus 37,746. The two encoders both use the
unfiltered alpha plane. Adding copy distances two and
three rows back increased ALPH size by 144 bytes. Adding
the immediate diagonals as well reduced that increase to
26 bytes. Both trials preserved exact alpha and the VP8
payload. Keep the existing copy distances.

With those distances, sweep ALPH Huffman grid bits 6
through 9 and color-cache bits 0, 4, 6 and 8. The
64-pixel grid with cache disabled saved 700 ALPH
bytes. With that grid, repeat qualities 58–60 with
nearby chroma deltas. Pinned dwebp recovered exact
alpha in all 34 files.

| Quality | Chroma DC / AC | WebP bytes | Decoded score |
| --- | --- | ---: | ---: |
| 58 | −6 / −4 | 60,784 | 79.607 |
| 60 | −6 / −4 | 61,006 | 80.347 |
| 60 | −7 / −4 | 61,006 | 80.150 |
| 60 | −8 / −4 | 61,002 | 80.348 |
| cwebp method 6, 54 | Reference settings | 61,054 | 80.167 |

The smallest passing trial was 52 bytes smaller than
the passing method 6 reference. Within the fixed
−6/−4 tuning, interpolation at score 80 gives 60,902
bytes, 20 above the method 6 estimate.

For the fine-grid trial at quality 60 and DC/AC −7/−4,
run five alternating peak-RSS pairs per thread mode on
macOS ARM64. The kept trial and method 6 files wrote
61,006 and 61,054 bytes at scores 80.150 and 80.167.
All files matched the preflight hashes and preserved
exact alpha. Median peak RSS ratios were 0.716
(range 0.707–0.722) with one thread and 0.793
(range 0.788–0.807) with default threads. Host load
prevented wall timing in that run.

Repeat the near-matched score pair on macOS with the
host gate. Keep five pairs per thread mode and discard
one busy one-thread pair. All files reproduce the
independently decoded preflight hashes and exact alpha.

| Threads | Trial median wall | Method 6 median wall | Paired wall ratio (range) | Paired peak RSS ratio (range) |
| --- | ---: | ---: | --- | --- |
| One | 0.253 s | 4.480 s | 0.0564 (0.0561–0.0578) | 0.715 (0.708–0.718) |
| Default | 0.086 s | 4.205 s | 0.0207 (0.0183–0.0565) | 0.785 (0.692–0.797) |

The trial scores 80.150 against method 6's 80.167. The
fixed score-80 size projection remains a separate gate.

### Combine the lossy and lossless trials

At `fbe6edd` on the local `campaign/webp-combined` branch,
the reduced alpha encoder and parallel shared effort floor
use the same row matcher and palette bundler. On native Linux
x86-64 the combined build reproduced all 16 files from the
alpha screen with exact source alpha under dwebp. It also
reproduced the nine previously verified L0, L1 and L2
files for the gradient, logo and Photopea. All 941 release
library tests with Rayon and the decoder oracle passed,
as did the alloc-only build. The Linux x86-64 dist CLI
also passed all 37 tests in `webp_codec`, `codec_boundary`
and `optimizer`. The preceding timing tables
measure the separate trial builds.

Replay the logo brackets with the combined build on
native Linux x86-64. Pin the one-thread run to CPU 0
and the default-thread run to CPUs 0–3. Both kept six
rounds and reproduced the earlier hashes and exact alpha.
The combined build's estimated size is still 63,909 bytes
at score 80 against 64,141 for method 4 and 61,072 for
method 6 at the original brackets.

| Threads | Median wall | Method 4 wall ratio | Method 4 wall range | Method 4 RSS ratio | Method 6 wall ratio | Method 6 RSS ratio |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| One | 0.185 s | 0.956 | 0.941–0.970 | 0.525 | 0.101 | 0.441 |
| Default | 0.075 s | 0.625 | 0.621–0.635 | 0.600 | 0.043 | 0.519 |

Run the combined lossless encoder on the three shared-floor
fixtures. All L0/L1/L2 streams match the separate build.
At L1, five pairs per fixture and thread mode matched their
preflight hashes and dwebp recovered exact RGBA from both
encoders. The runs were pinned to CPUs 0–3.

| Fixture | One-thread wall ratio | Default-thread wall ratio | Default-thread wall range | Default-thread RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| Gradient | 1.015 | 0.573 | 0.567–0.582 | 0.934 |
| Alpha logo | 0.642 | 0.523 | 0.508–0.534 | 0.669 |
| Photopea UI | 1.187 | 1.023 | 0.925–1.105 | 0.906 |

The logo keeps its L1 gates in both thread modes and the
gradient keeps them with default threads. The one-thread
gradient wall range was 1.009–1.025. Photopea's wall gate
remains open in both modes.

Sorting the alpha palette by descending frequency kept
exact alpha on eight macOS inputs at quality 55. It saved
six bytes on generated seed 900, added two on seed 901
and added 14 on the logo. The best tested score-80 logo
from the reordered palette wrote 62,350 bytes at score
80.080. The combined build keeps its sorted alpha palette.

### Try a photo stream without backreferences

On macOS ARM64, compare a narrow L1 search with libwebp
1.6.0 `cwebp -z 1 -exact` on the frozen RGBA PAM inputs.
Apply subtract-green, the spatial predictor on 16-pixel
tiles and cross-color on 32-pixel tiles. For the cross-color
multipliers, use a coarse sweep followed by one coordinate
descent pass that examines every tile pixel. Emit only
literal and color-cache symbols. Choose the cache size
with the existing histogram estimator and keep the smaller
of the plain and grouped Huffman streams.

Each fixture and thread mode kept five paired rounds.
Use `RAYON_NUM_THREADS=1` for the one-thread trial and
`-mt` for cwebp in the default-thread trial. Both tools
reproduced their preflight hashes in every round. Independent
dwebp decoded each file to the exact source RGBA. Ratios
are trial over cwebp. Wall reports the median of paired ratios
and RSS compares the medians of whole-process peaks.

| Fixture | Trial bytes | cwebp bytes | One wall | Default wall | One RSS | Default RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| photo-01 | 6,843,858 | 7,113,156 | 1.264 | 0.823 | 0.964 | 0.965 |
| coffee | 350,584 | 355,726 | 2.053 | 2.052 | 1.337 | 1.343 |
| camera | 132,246 | 137,196 | 2.011 | 2.055 | 1.481 | 1.473 |
| texture-18 | 276,182 | 256,428 | 2.244 | 2.228 | 1.243 | 1.240 |

The photo's paired wall ratios ranged from 1.249 to 1.280
with one thread and 0.820 to 0.833 with default threads.
This stream closes the three direct L1 gates for that image
in default mode on macOS. Trying only every second row and
column during cross-color multiplier selection raised the
photo to 7,135,822 bytes. A greedy backreference parse
was also larger on tested photo and camera settings.
Keep the every-pixel sweep for this trial. Texture needs a
different search candidate, and one-thread wall and the
small photos' wall and RSS gates remain open.

Borrow the transformed pixels for the literal stream
through cache estimation, block histograms and emission.
This avoids allocating a token for each pixel. Interleave
the borrowed and materialized versions with cwebp for
five rounds per fixture and thread mode. The two versions
produce identical files. On the large photo, borrowing
reduced peak RSS from 243 MiB to 152 MiB in the one-thread
run. With default threads, the borrowed stream's paired
wall and RSS ratios against cwebp were 0.815 and 0.603.
Its one-thread wall ratio against cwebp was 1.246.

Choose the cache width using the first 2,048 consecutive
transformed pixels in every 8,192, then rebuild the
winning histogram over the full stream. That sample
produced byte-identical WebPs on all four fixtures.
With wider spacing, the texture output grew by 2,026
bytes. dwebp recovered exact RGBA at every spacing.

In the instrumented one-thread photo trial, predictor
selection and residual formation took about 710 ms.
Sampling cut the cache-selection stage from about
340 ms to 112 ms, and grouped Huffman work took longer
in the sampled run. The predictor is the largest
remaining stage in both runs.

Rank predictor modes using every second row and column
within each 16-pixel tile. Score the highest-ranked
modes over every interior pixel, then emit residuals
for the complete image. With five finalists, the exact
streams were 6,935,798 bytes for photo-01, 350,694 for
coffee, 131,574 for camera, and 277,400 for texture-18.
The first three remain smaller than cwebp. Three
finalists left the large photo just 10,406 bytes below
cwebp, so use five for the wall-time trial. dwebp
recovered exact RGBA in all 16 tests with three, five,
seven or 14 finalists.

Interleave the five-finalist build, the exhaustive
build with the same sampled cache selection, and
cwebp. Keep five rounds and check the file hashes
against the independently decoded preflight outputs.
With one thread on photo-01, the five-finalist wall
ratio was 0.887 against the exhaustive build and 0.961
against cwebp. The range against cwebp was 0.955–0.963.
The paired median peak RSS ratio against cwebp was
0.614. With default threads the same build ran at
0.629 cwebp wall (0.628–0.638) and 0.611 peak RSS,
writing the same bytes as in one-thread mode.
Photo-01 meets all three macOS L1 gates in both
thread modes in this trial.

In one-thread mode, coffee, camera and texture wall
ratios against cwebp were 1.770, 1.694 and 1.829.
Their peak RSS ratios were 1.069, 1.202 and 1.121.

Repeat the five-finalist comparison in the Alpine ARM64
benchmark container under OrbStack. Pin one-thread runs
to CPU 0 and default-thread runs to CPUs 0–3. The physical
host passed its pre- and post-session checks. Each fixture
and thread mode kept five pairs. The tested cwebp and trial
files matched their macOS hashes and independently decoded
to exact RGBA.

| Fixture | Threads | Wall ratio | Wall range | Peak RSS ratio |
| --- | --- | ---: | ---: | ---: |
| photo-01 | One | 0.984 | 0.917–0.991 | 0.542 |
| photo-01 | Default | 0.703 | 0.663–0.724 | 0.541 |
| coffee | One | 2.906 | 0.957–3.009 | 0.831 |
| camera | One | 1.872 | 0.899–2.743 | 0.904 |
| texture-18 | One | 2.169 | 0.943–3.985 | 0.687 |

The large photo meets all three direct L1 gates in both
thread modes. The smaller fixtures' paired wall ranges
leave those gates open.

On native Linux x86-64, the same photo-01 streams again
reproduced both hashes and exact source RGBA. The five
one-thread pairs had a median wall ratio of 1.922
(range 1.900–1.926) and peak RSS ratio of 0.532.
On CPUs 0–3 with default threads, wall was 1.446
(1.439–1.457) and peak RSS was 0.533. The x86-64
wall gates remain open in both modes.

Instrument three native encodes per thread mode and
check the output against the uninstrumented stream.
Median one-thread time was 443 ms for the predictor
and 465 ms for cross-color. With default threads the
predictor fell to 139 ms and cross-color took 467 ms.
Cross-color is the largest stage in both modes.

Encode independent cross-color tile rows in parallel.
Keep the existing four-unit multiplier grid for the
byte-identity check, then widen the grid to 16 units.
Run five paired native x86-64 rounds per mode with the
encoders pinned to CPU 0 or CPUs 0–3. All trial files
matched preflight hashes and independently decoded to
exact RGBA. cwebp wrote 7,113,156 bytes.

| Multiplier spacing | Bytes | One wall | Default wall | One RSS | Default RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| 4 | 6,935,798 | 1.911 | 0.952 | 0.531 | 0.539 |
| 16 | 6,916,172 | 1.399 | 0.797 | 0.532 | 0.540 |

At spacing 16 the paired wall ranges were 1.394–1.412
and 0.787–0.806. The native x86-64 default-thread
photo meets all three direct L1 gates. The one-thread
wall gate remains open. In the macOS rate screen, a
32-unit grid retained the large photo's size margin
and made coffee larger than cwebp. Keep the coarser
grid experimental pending broader coverage.

### Restrict the large photo's predictor modes

The reference photo stream's 64-pixel predictor grid
uses only modes 1, 11 and 12. Test those three modes
on 16-pixel tiles, and compare to modes 1 and 11 alone.
Keep the 32-pixel cross-color tiles, the 64-unit
multiplier grid, the sampled cache choice and the
literal and color-cache stream. Every trial file
independently decoded to exact RGBA.

The three-mode stream wrote 6,795,296 bytes and the
two-mode stream wrote 6,797,930. libwebp 1.6.0
`cwebp -z 1 -exact` wrote 7,113,156. Each accepted
cell below kept five paired rounds. All encodes
matched their preflight hashes.

| Host | Threads | Predictor modes | Wall ratio | Wall range | Peak RSS ratio |
| --- | --- | --- | ---: | ---: | ---: |
| macOS ARM64 | One | 1, 11, 12 | 0.531 | 0.529–0.538 | 0.605 |
| macOS ARM64 | Default | 1, 11, 12 | 0.385 | 0.383–0.389 | 0.620 |
| Linux ARM64 | One | 1, 11, 12 | 0.544 | 0.537–0.782 | 0.542 |
| Linux ARM64 | Default | 1, 11, 12 | 0.423 | 0.418–0.430 | 0.544 |
| Linux x86-64 | One | 1, 11, 12 | 0.860 | 0.834–0.865 | 0.535 |
| Linux x86-64 | Default | 1, 11, 12 | 0.627 | 0.623–0.648 | 0.540 |
| Linux x86-64 | One | 1, 11 | 0.789 | 0.784–0.790 | 0.535 |
| Linux x86-64 | Default | 1, 11 | 0.605 | 0.604–0.620 | 0.539 |

Linux ARM64 ran in the Alpine ARM64 benchmark container
under OrbStack on CPU 0 and CPUs 0–3. The first session
failed the physical host post-check. The table reports
the second session, which passed both physical host
checks and reproduced the native x86-64 output hashes.
The same three-mode configuration meets all three
photo-01 L1 gates on all three platforms in both modes.

The macOS rate screen also tried 16-unit multiplier
spacing and 16- or 32-pixel cross-color and predictor
tiles on camera, coffee, Chelsea and grass. The best
outputs for camera and Chelsea were 131,104 and
158,874 bytes, below cwebp's 137,196 and 160,410. The
best coffee and grass outputs were 368,852 and 217,486,
above cwebp's 355,726 and 213,430. Use the three-mode
result as a large-photo trial. A general selector
needs evidence across image types.

### Measure the combined build at score 95

On native Linux x86-64, run the combined dist CLI through
`benchmarks/codecs/batch.py` with the frozen 26 prepared
WebPs, reference search and standalone verifier. Use
CPUs 0–3, two workers and `IMG_MEMORY_BUDGET=4294967296`.
The gated run kept one of the five required pairs before
its time limit. A separate full pair measured coverage,
bytes and peak RSS with the load gate disabled. The
verifier accepted all 39 distinct outputs, covering all
52 results, including unchanged sources.

| Encoder | Verified inputs | Total bytes | Peak RSS |
| --- | ---: | ---: | ---: |
| Combined img | 26/26 | 8,603,210 | 1,215 MiB |
| cwebp search | 26/26 | 8,618,810 | 1,223 MiB |

Nine VP8L inputs still produced larger files. The
three largest absolute gaps were coffee (3,176 bytes),
camera (2,884), and texture (2,046).

Repeat the full run with the load gate and orchestration
on the host and pin each encode process to CPUs 0–3.
The run kept five alternating pairs and discarded one
overlapping build. The verifier accepted all 39 distinct
outputs and covered all 260 results. Total bytes matched
the coverage check above.

| Encoder | Successful throughput | Maximum peak RSS across five rounds |
| --- | ---: | ---: |
| Combined img | 0.37 images/s | 1,372 MiB |
| cwebp search | 0.49 images/s | 1,220 MiB |

Img's paired wall ratio was 1.319 (range 1.150–1.395).
The paired median RSS ratio was 1.014. The maximum
peak RSS ratio was 1.125. The timed combined build
trails the reference on both throughput and peak RSS
at this admission budget.

### Try the three photo modes in scored optimize

On macOS ARM64, run the combined dist CLI from the
three-mode experimental tree twice against the frozen
photo-01 VP8L source. Use `optimize --score 95 --effort fast
-j 1` and the 4 GiB admission cap. Select the three-mode
encoder only in the trial. Its score-100 winner wrote
6,813,990 bytes; the baseline's score-100 winner wrote
6,851,884. Independent dwebp matched both winners to
the exact source RGBA.

Five alternating macOS pairs reproduced both winner
hashes. Against the combined img baseline, the trial's
median paired wall ratio was 0.371 (range 0.338–0.464).
The paired peak RSS ratio was 0.526, and the ratio of
the tools' largest peaks was 0.577.

On native Linux x86-64, run the same trial against the
frozen in-process cwebp search with the one-input batch
harness. Pin both processes to CPUs 0–3 and use one
worker and a 4 GiB admission cap. Keep five alternating
pairs. The independent verifier found score 100 and
exact source RGBA for both winners, covering all ten
results. The trial wrote 6,813,990 bytes and the reference
wrote 6,868,670.

The median paired wall ratio was 0.485 (range
0.383–0.494). Median wall for each tool was 11.274 s
and 23.035 s. The median paired peak RSS ratio was
0.659, and the trial's largest peak was 0.847 of the
reference's largest peak. This closes the tested
score-95 workflow cell for the photo.

### Select the photo path in the full scored batch

Enable the content-based photo trial on the same 26
prepared WebPs. It samples repeated neighbors and green
variation, checks that the image is fully opaque, and
uses the same three-mode stream at the first two effort
levels. Run on native x86-64, pin both encoders to CPUs
0–3, and keep two workers and the 4 GiB admission cap.
The comparison kept five alternating pairs and discarded
one overlapping build. The verifier accepted all 39
distinct files and all 260 results.

| Encoder | Verified inputs per run | Successful throughput | Total bytes | Maximum peak RSS |
| --- | ---: | ---: | ---: | ---: |
| Content-selected img | 26/26 | 0.73 images/s | 8,565,316 | 1,215 MiB |
| cwebp search | 26/26 | 0.49 images/s | 8,618,810 | 1,235 MiB |

The paired wall ratio was 0.666 (range 0.657–0.675).
The ratio of the tools' largest peaks was 0.984.
The median paired peak RSS ratio was 1.014 and
individual ratios ranged from 0.984 to 1.027.
The trial changed only the photo-01 VP8L winner,
which matches the single-input scored pilot.
The nine individual VP8L size gaps remain.

### Choose cross-color multipliers from a residual histogram

Inspect the direct texture-18 VP8L streams. cwebp and
the earlier img candidates encoded no copied pixels.
The reference used subtract-green, 64-pixel predictor
and cross-color tiles, a 64-pixel Huffman grid and no
color cache. The prior photo trial wrote 277,400 bytes.

Rank cross-color multipliers by the combined entropy of
tile and accumulated residuals, with a bias toward small
residuals and nearby tiles' multipliers. Use subtract-green,
32-pixel cross-color tiles and a 32-pixel Huffman grid.
The texture trial skips prediction and the color cache
and writes 224,352 bytes against cwebp's 256,428.
Independent dwebp decoded exact source RGBA. Five paired
macOS rounds per thread mode put texture's wall ratio at
1.122 for one thread and 1.128 for default threads. Peak
RSS ratios were 1.218 and 1.222.

For coffee and camera, apply the 32-pixel predictor and
use 16-pixel cross-color tiles with the same histogram
cost. Their exact streams wrote 343,648 and 126,040
bytes. One-thread wall ratios were 2.184 and 1.993.
Their one-thread RSS ratios were 1.062 and 1.122.

Sample every second or fourth row and column to select
the cross-color multipliers. Apply the selected transform
to every pixel. On texture, a 64-pixel Huffman grid with
every second row and column selected wrote 248,070 bytes.
Sampling every fourth row and column wrote 254,234 bytes.
At the earlier 32-pixel grid, that spacing wrote 232,634
bytes. Independent dwebp recovered exact RGBA for all 18
grid and sampling combinations on texture, coffee and
camera.

On macOS, interleave the three texture configurations
with cwebp and retain five rounds per thread mode. All
files matched their exact-RGBA preflight hashes. Use
the 64-pixel group grid and every second row and column
for the next cross-platform test. It gives more size
margin than the wider sample and meets all three macOS
L1 gates in both thread modes.

| Group grid | Sample spacing | Bytes | One wall | Default wall | One RSS | Default RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 32 pixels | 4 | 232,634 | 0.983 | 0.978 | 1.171 | 1.182 |
| 64 pixels | 2 | 248,070 | 0.766 | 0.765 | 0.836 | 0.827 |
| 64 pixels | 4 | 254,234 | 0.736 | 0.753 | 0.836 | 0.834 |

The selected trial's paired wall ranges were 0.729–0.792
and 0.749–0.775. cwebp wrote 256,428 bytes.

The Linux ARM64 container reproduced those texture files
and independently decoded exact RGBA. Repeating the
comparison with both executables, input and output staged
on the same guest tmpfs kept five pairs per thread mode.
Peak RSS ratios were 0.533 and 0.537. Median wall ratios
were 1.234 and 1.235, with ranges of 0.567–1.406 and
0.450–1.375. The ARM64 Linux texture wall gates remain open.

### Skip constant residual channels

Camera's entire RGBA source is opaque grayscale.
Subtract-green leaves only the green byte varying.
Use 32-pixel predictor tiles, rank two modes for full
scoring, omit cross-color and the color cache, and
compare 32- and 64-pixel Huffman group grids. Scoring
the green channel alone reproduced the full-channel
files byte-for-byte across 24 camera configurations.
Independent dwebp recovered exact RGBA from them all.

The 64-pixel grid wrote 128,874 bytes against cwebp's
137,196. Five paired macOS rounds per mode gave wall
ratios of 0.517 and 0.518 for one and default threads.
The paired ranges were 0.499–0.520 and 0.506–0.522.
Both peak RSS ratios were 0.745. The generic scorer
with the same grid gave wall ratios of 0.653 and 0.662
with byte-identical streams. The 32-pixel grid wrote
126,232 bytes and exceeded the reference's peak RSS.

Coffee needs all three color channels. Use the same
32-pixel predictor tiles and two modes for full scoring,
sample contextual cross-color on 16-pixel tiles, and
use 64-pixel Huffman groups. The result wrote 349,986
bytes against cwebp's 355,726. The macOS one- and
default-thread wall ratios were 1.338 and 1.328.
Peak RSS ratios were 0.824 and 0.827.

### Price literal streams before emitting pixels

For a fixed Huffman grid, write the headers and
prefix codes for the plain and grouped alternatives.
Calculate their final byte counts from the histogram and
the actual emitted code lengths, including zero-bit
singleton codes and byte padding. Emit the residual
pixels once for the smaller stream. Camera, coffee and
texture each reproduced their previous bytes at Huffman
grid bits 5, 6 and 9 with cache bits 0, 7 and 11.
Independent dwebp decoded all 27 cases to exact RGBA.
The wall effect remains unmeasured.

For the ordinary grouped search, include copy extra
bits in the exact size and skip pixel emission when
the padded stream cannot beat the current winner.
Equal byte counts preserve the earlier winner. Five
paired macOS rounds gave identical output files on
camera and coffee at L6 and texture at L9. Independent
dwebp recovered exact RGBA.

| Fixture | Wall ratio vs previous img | Wall range | Median peak RSS ratio | Token positions visited |
| --- | ---: | ---: | ---: | ---: |
| Camera L6 | 0.954 | 0.902–0.981 | 1.027 | 0.662 |
| Coffee L6 | 0.890 | 0.833–1.023 | 0.996 | 0.743 |
| Texture L9 | 0.996 | 0.981–1.033 | 1.009 | 0.788 |

The token counts come from separate one-thread runs with
`work-count` enabled. The cost-model and codec tests
cover a grouped candidate at its exact byte limit,
cache symbols, copy extra bits and effort monotonicity.

### Check deeper lossless size targets

Pinned cwebp 1.6.0 wrote these bytes from the same PAM
inputs. Both efforts used `-exact` and decoded to exact
source RGBA.

| Fixture | cwebp -z6 | cwebp -z9 |
| --- | ---: | ---: |
| Camera | 126,758 | 123,720 |
| Coffee | 339,206 | 336,030 |
| Texture | 195,204 | 193,158 |
| Photo-01 | 6,852,318 | 6,849,976 |

The 6,795,296-byte three-mode photo stream is smaller
than both reference efforts. It was measured at img L1.
On texture, a 16-pixel Huffman grid with contextual
cross-color reduced the trial to 211,594 bytes. The
reference at `-z9` used 8-pixel predictor, cross-color
and Huffman grids, with nine Huffman groups and only 19
pixels in backreferences. Texture's deeper size gates
remain open.

### Use earlier residuals to rank predictor modes

Rank each tile's predictor by the entropy of its
residuals and the entropy after adding them to the
histogram of earlier tiles. Favor small residuals.
Screen with and without a bias for modes already used
by the top or left tile. Keep contextual cross-color
and price the grouped Huffman stream before emission.
Independent dwebp reproduced exact RGBA for all 39 files.

| Fixture | Predictor tile | Cross-color tile | Huffman grid | Trial bytes | cwebp -z9 bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Camera | 16 | Off | 16 | 123,530 | 123,720 |
| Coffee | 8 | 16 | 16 | 335,804 | 336,030 |
| Texture | 8 | 16 | 8 | 203,118 | 193,158 |

The camera winner used a neighbor bias. The coffee and
texture winners used the contextual entropy without
that bias. With the same tile and group dimensions, the
local predictor alone wrote 124,264, 354,318 and 214,264
bytes respectively. These are rate trials. Timing and
peak RSS at the deeper operating points remain open.

### Bound fine-grid Huffman clustering

On texture, omit predictor mode 0 from the contextual
ranker. With 8-pixel predictor and Huffman grids and
16-pixel cross-color tiles, the unbinned search wrote
192,084 bytes. Seed the merge by per-channel block
entropy using up to eight bins per channel. Reassign
original blocks against the merged groups and rebuild
their histograms before writing. With four color-cache
bits the binned stream wrote 193,150 bytes.

On macOS, five paired rounds per thread mode reproduced
the same files and exact source RGBA. The same binned
configuration was used for all comparisons.

| Reference effort | Reference bytes | One wall ratio | Default wall ratio | One peak RSS ratio | Default peak RSS ratio |
| --- | ---: | ---: | ---: | ---: | ---: |
| `-z6` | 195,204 | 0.428 | 0.434 | 0.936 | 0.938 |
| `-z9` | 193,158 | 0.0073 | 0.0116 | 0.529 | 0.351 |

The binned trial took about 75 ms in either mode. The
unbinned trial took about 1.48 s and peaked near 98 MiB.
The binned trial meets the deeper direct texture targets
on this host.

The same binned configuration reproduced 193,150 bytes
and exact RGBA in five native x86-64 pairs per mode.
Pin one-thread runs to CPU 0 and default-thread runs
to CPUs 0–3.

| Reference effort | One wall ratio | Default wall ratio | One peak RSS ratio | Default peak RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| `-z6` | 0.551 | 0.552 | 0.783 | 0.794 |
| `-z9` | 0.0087 | 0.0138 | 0.461 | 0.301 |

The same configuration on Linux ARM64 under OrbStack
produced 193,150 bytes and exact RGBA. Use the same
CPU sets as on native x86-64. Repeat the capture with
both physical Mac gate exit statuses recorded. Both
passed. The guest kept five pairs per mode with load
and build-overlap checks. It deferred one one-thread
start and discarded one one-thread pair for load.

| Reference effort | One wall ratio (range) | Default wall ratio (range) | One peak RSS ratio | Default peak RSS ratio |
| --- | ---: | ---: | ---: | ---: |
| `-z6` | 0.428 (0.418–0.449) | 0.410 (0.380–0.424) | 0.759 | 0.760 |
| `-z9` | 0.0075 (0.0071–0.0078) | 0.0115 (0.0114–0.0117) | 0.444 | 0.285 |

The normal effort schedule remains open.
A second rate screen used one bin along constant
channels. The best camera and coffee results were
124,292 and 336,126 bytes, below both `-z6` size
targets. Their `-z9` reference files are smaller.

### Try contextual streams in scored optimize

On native x86-64, use `optimize --score 95 --effort fast -j 1`
on the prepared VP8L inputs with a 4 GiB cap. Run each
input separately and select its contextual trial for
lossless candidates above the probe effort.
The independent verifier recovered exact source RGBA and
score 100 for all four results.

| Input | Combined batch winner | Scored contextual trial | cwebp search winner |
| --- | ---: | ---: | ---: |
| Camera | 126,604 | 123,530 | 123,720 |
| Coffee | 339,206 | 335,804 | 336,030 |
| Texture, binned | 195,204 | 195,204 | 193,158 |
| Texture, unbinned | 195,204 | 195,204 | 193,158 |

Both texture runs retained the original. The verbose
replay showed a 325,654-byte level-0 probe. That
exceeded 125% of the 195,204-byte incumbent and
ended the lossless search before the smaller binned
candidate ran. Enable the binned candidate at the
probe effort for the isolated replay. The optimizer
then published 193,150 bytes, eight bytes below the
reference winner. The verifier confirmed exact source
RGBA and score 100.

### Combine the contextual candidates

Select the gray, moderate-color or steep-texture stream
from the same opaque input samples used to detect edges
and repeated neighbors. For these routes, retain the
smaller of the contextual and existing results. Try
texture at L0 so it can survive the optimize probe.
Try the gray and moderate-color candidates from L1.
Enable the large photo route in the same process.

On macOS ARM64, encode the prepared development PAMs
directly at L0, L1 and L2. Pinned dwebp reproduced
exact RGBA in all 15 outputs. The table shows whole
WebP bytes. The separate workflow uses prepared WebP
inputs and includes publication and score verification.

| Input | L0 | L1 | L2 |
| --- | ---: | ---: | ---: |
| Camera | 154,642 | 123,530 | 123,530 |
| Coffee | 386,836 | 335,804 | 335,804 |
| Texture | 193,150 | 193,150 | 193,150 |
| Chelsea | 169,336 | 154,342 | 154,342 |
| Photo | 6,795,296 | 6,795,296 | 6,795,296 |

Run the frozen 26-input score-95 optimize batch on native
x86-64 with two workers, CPUs 0–3 and a 4 GiB budget.
The capture kept all five alternating pairs. The verifier
accepted 39 distinct outputs covering all 260 results.
Each tool reproduced the same output hashes across rounds.

| Encoder | Verified per run | Successful throughput | Total bytes | Maximum peak RSS |
| --- | ---: | ---: | ---: | ---: |
| Content-selected img | 26/26 | 0.721 images/s | 8,556,786 | 1,215 MiB |
| Frozen cwebp search | 26/26 | 0.494 images/s | 8,618,810 | 1,233 MiB |

The paired img-to-cwebp median wall ratio was 0.686
(range 0.635–0.692). The median peak RSS ratio was 0.996
(range 0.986–1.022). Compared with the photo-only run,
camera, coffee and texture were the only changed winners.
They matched the direct L1 byte counts above and recovered
exact source RGBA. Six VP8L-source winners remain larger
than the reference: Chelsea, gradient, alpha logo, Photopea
UI and the two alpha synthetics.

An isolated Chelsea replay tried a 160,620-byte candidate
at score 100 and kept the 159,906-byte original. The direct
154,342-byte stream excludes the 6,278 bytes of container
extension, ICC and XMP overhead carried by the workflow.
The reference preserved the same metadata and wrote a
159,700-byte winner.

Retune Chelsea's direct contextual candidate with
3-bit predictor tiles, 4-bit contextual cross-color
tiles, 3-bit Huffman tiles, eight clustering bins,
three cache bits and a predictor neighbor bonus of 10.
The 153,338-byte result recovered exact RGBA under
dwebp. Select this tuning for opaque moderate-color
inputs where fewer than one in twelve sampled green
edges have a delta of at least 16. An isolated macOS
score-95 Fast optimize run published 159,616 bytes
at score 100, 84 bytes below the reference winner.
Pinned dwebp recovered exact RGBA, and ICC and XMP
payloads matched the original byte for byte.

### Fix the gradient predictor and vary the copy parser

Use the 2048×1024 gradient decoded from the prepared
development input. In the direct L1 harness, fix a
single mode or limit the choices to left and top.
Test with and without subtract-green, with cache and
Huffman grouping disabled. Screen row/run and greedy
copies on 16- and 128-pixel tiles. Then try the optimal
parser on 128-pixel tiles. All 40 files recovered exact
RGBA with dwebp. The best greedy file took 11,798 bytes.
Mode 12 with the optimal parser and no subtract-green
used 2,836 bytes, below the 4,668-byte cwebp search
winner for the gradient workflow.

On macOS ARM64, keep five alternating pairs per thread
mode against direct `cwebp -z9 -exact`, adding `-mt` for
the default-thread reference. Both tools reproduced their
independently decoded preflight hashes. The trial wrote
2,836 bytes and took a median 1.61 s in both modes.

| Threads | Trial / reference wall (range) | Trial / reference peak RSS (range) |
| --- | --- | --- |
| One | 0.275 (0.274–0.276) | 0.577 (0.570–0.586) |
| Default | 0.476 (0.474–0.478) | 0.391 (0.390–0.403) |

The other direct reference efforts remain open.

Enable the same predictor at L0 for opaque images of at
least 1 Mi pixels whose sampled neighbors change smoothly
on both axes. In the first direct probe, capping the
chain walk at 128 hops wrote 7,092 bytes. The 256-hop
probe retained the 2,836-byte stream. Both decoded exactly.
An isolated native x86-64 score-95 optimize replay on
the prepared gradient published the same 2,836 bytes.
The independent verifier confirmed exact RGBA and score
100.

Run the same native two-worker, 4 GiB comparison on all
26 prepared sources. The capture kept five alternating
pairs and discarded an overlapping build. The verifier
accepted 39 distinct files covering all 260 results.
Every output reproduced its hash across rounds. The
gradient was the only changed winner.

| Encoder | Successful throughput | Total bytes | Maximum peak RSS |
| --- | ---: | ---: | ---: |
| img with the gradient route | 0.727 images/s | 8,553,498 | 1,215 MiB |
| Frozen cwebp search | 0.489 images/s | 8,618,810 | 1,203 MiB |

The paired wall ratio was 0.678 (range 0.661–0.697).
The median peak RSS ratio was 1.013 (range 1.010–1.023).
Five individual size gaps and the batch RSS gate remain.

Repeat the native batch with the finer Chelsea route.
Five pairs verified all 260 results and reproduced the
winning files in every round. One attempt overlapped
another build and was discarded. Chelsea was the only
changed winner and reproduced 159,616 bytes at score
100. The four remaining VP8L-source size gaps are the
alpha logo, Photopea UI and the two alpha synthetics.

| Encoder | Successful throughput | Total bytes | Maximum peak RSS |
| --- | ---: | ---: | ---: |
| img with the finer Chelsea route | 0.721 images/s | 8,553,208 | 1,215 MiB |
| Frozen cwebp search | 0.497 images/s | 8,618,810 | 1,233 MiB |

The paired wall ratio was 0.692 (range 0.680–0.694).
The median paired peak RSS ratio was 1.013 (range
0.986–1.022), leaving the batch RSS gate open.

### Try compact scoring on large WebPs

Keep the 4 GiB admission budget and existing WebP job
reservations. Use the compact score reference for explicit
WebP jobs of at least 4 Mi pixels. Run the prepared score-95 batch on
macOS ARM64 with two workers. In one diagnostic pair,
peak RSS was 1,348 MiB with the fast reference and
866 MiB with the compact reference. All 26 files and
reported score values matched exactly. The diagnostic
pair measures memory only.

Run the same comparison on native x86-64 with CPUs 0–3.
Rotate both img builds and the frozen cwebp search through
five rounds. Discard one build overlap. The verifier
accepted all 390 results and all 39 distinct files.
Both img builds wrote identical files in every round.

| Encoder | Successful throughput | Total bytes | Maximum peak RSS |
| --- | ---: | ---: | ---: |
| Compact img | 0.712 images/s | 8,553,208 | 644 MiB |
| Fast-reference img | 0.722 images/s | 8,553,208 | 1,215 MiB |
| Frozen cwebp search | 0.495 images/s | 8,618,810 | 1,234 MiB |

Compact img's paired median wall and RSS ratios against
cwebp were 0.693 (range 0.671–0.714) and 0.537
(range 0.520–0.542). Against fast-reference img they were
1.015 (range 1.005–1.077) and 0.530 (range 0.528–0.554).
The compact route meets the native batch throughput and
RSS targets. Four per-input size gaps remain in this capture.

### Enable compact scoring on the Fast CLI path

Build `6fe67a0` and `d6add5e` with `cargo build --locked
--profile dist --features build-binary --bin img`. In each
admitted round on macOS ARM64, alternate the order of the two
builds and run `img optimize --score 95 --effort fast -j 2
--out-dir DIR` with `IMG_MEMORY_BUDGET=4294967296`. Use
`mm-logo-alpha-vp8l.webp`, `photo-01-vp8l.webp` and
`synthetic-04-vp8l.webp` from the frozen batch inputs. Use a
fresh output directory for each run. The two larger inputs
exercise the compact reference. The third is below the
4 Mi pixel cutoff.

Five admitted pairs produced identical hashes for all three
outputs on both builds. The score reports agreed on all inputs,
and both `score_planar` tests passed. One attempt overlapped
a build. Maximum peak RSS fell from 2,109 MiB to 1,850 MiB.
The paired median RSS ratio was 0.895 (range 0.813–0.930).
The paired median wall ratio was 0.992 (range 0.983–1.014).

### Predict smooth alpha gradients from the top

On the two prepared synthetic PAMs, fix predictor mode
2 on 128-pixel tiles. Keep the original channels and
use an optimal copy parse, a four-bit cache and a
64-pixel Huffman grid. Try the stream on predominantly
nonopaque medium inputs with small vertical deltas and
few identical vertical neighbors. Retain the normal
encoder candidate.

On macOS ARM64, both fixtures reproduced their selected
byte counts at L0, L1 and L2. In two isolated score-95
Fast optimize replays, the outputs kept score 100.
Pinned dwebp matched the source RGBA in all eight files,
including RGB under zero alpha. The runs were untimed.
The Linux ARM64 guest reproduced both workflow outputs
byte for byte at score 100. The score verifier confirmed
exact decoded RGBA for both.

| Input | Previous batch winner | Trial workflow winner | cwebp search winner |
| --- | ---: | ---: | ---: |
| synthetic-04 | 4,576 | 3,184 | 4,308 |
| synthetic-12 | 2,872 | 2,756 | 2,762 |

#### Port the vertical route to the current encoder

Apply fixed-top prediction as an additional candidate in
`encode_best_breadth`. Use the normal optimal copy parser,
a four-bit cache, and both the single-group stream and
`meta::plan_at_bits` with 64-pixel tiles. Try the candidate
on images of 65,536–262,144 pixels. At least three quarters
of sampled pixels must be nonopaque, at least three quarters
must have vertical deltas within three in all lanes, and fewer
than one in sixteen may be identical to the top pixel.

The two synthetic fixtures reproduced 3,184 and 2,756
bytes at levels 0, 1, 2, 6 and 9, with exact RGBA in
dwebp. The fixed-top predictor round-trip test passed.
On macOS ARM64, run the current and trial encoders at
level 1 and cwebp 1.6.0 with `-z 1 -exact -mt`, using
the same RGBA PAMs and default threads. Five admitted
rounds decoded exactly. One round failed the post-run
load check.

| Input | Current img bytes / median wall | Trial img bytes / median wall | cwebp bytes / median wall |
| --- | ---: | ---: | ---: |
| synthetic-04 | 4,802 / 121 ms | 3,184 / 165 ms | 4,686 / 19 ms |
| synthetic-12 | 3,074 / 107 ms | 2,756 / 140 ms | 2,890 / 17 ms |

The paired trial-to-current wall ratios were 1.366
(range 0.839–1.383) and 1.308 (1.301–1.316).
Paired peak RSS medians were 1.000 and 0.992.
The port remains experimental while its added work
exceeds the wall target.

Replacing the optimal tokens with the same greedy LZ77
parse used to seed the search wrote 3,312 and 2,800 bytes
at level 1. The run parser wrote 4,622 and 3,074 bytes.
All four files decoded exactly. Neither cheaper parser
matched the best size on both fixtures.

### Use a finer palette grid on the lossless logo

Try a palette on large images whose sampled pixels
are at least half nonopaque. Keep cases with 17–256
colors, where each palette index occupies one byte.
Use the sorted palette, the near-copy parser with
lookahead, no color cache and a 64-pixel Huffman grid.
Retain the normal encoder candidate.

The direct logo screen wrote 23,656 bytes. A macOS
score-95 Fast optimize replay published the same file
size at score 100. Independent dwebp recovered exact
RGBA including hidden RGB. The previous batch winner
was 24,348 bytes and the reference wrote 23,696.
This is a size and correctness replay.
The Linux ARM64 guest reproduced the output byte for
byte at score 100 with exact decoded RGBA.

### Audit the alpha batch output artifacts

Use the verified compact-reference capture for the
frozen 26 inputs. Replace the three img hashes for
the logo and alpha synthetics with the hashes from
their exact score-100 pilots. Keep the reference
hashes and the other 23 img hashes from the capture.
The Linux ARM64 input hashes matched the frozen
x86-64 input hashes. The content-addressed output
stores from both alpha batch runs contained exactly
the expected 39 distinct WebPs.

The expected winners total 8,551,008 bytes for img
and 8,618,810 for cwebp. Photopea is the sole larger
img winner at 30,052 versus 28,792 bytes.

### Run the alpha batch on Linux ARM64

Run the frozen 26-input score-95 optimize batch in
the Alpine ARM64 guest on the M1 Max. Use CPUs 0–3,
two image workers, default codec threading and the
4 GiB admission budget. The physical host checks
passed. Guest load deferred one start and discarded
three pairs. The five admitted pairs reproduced the
audited artifact set and passed the independent
verifier for all 260 outputs.

| Encoder | Successful throughput | Total bytes | Maximum peak RSS |
| --- | ---: | ---: | ---: |
| img with compact scoring and alpha routes | 0.555 images/s | 8,551,008 | 703 MiB |
| Frozen cwebp search | 0.334 images/s | 8,618,810 | 1,189 MiB |

The paired median wall ratio was 0.591 (range
0.572–0.612) and the paired median peak RSS ratio
was 0.539 (range 0.539–0.592). The logo and both
alpha synthetics were exact at score 100 in both
tools. Photopea remains the batch's size gap.

### Run the alpha batch on native x86-64

Repeat the frozen score-95 batch with compact scoring and the
three alpha routes on native Linux x86-64, CPUs 0–3, two
image workers, default codec threading and 4 GiB. Six attempts
were deferred for load and 15 were discarded for build
overlap. The five admitted pairs verified all 260 timed
outputs. The 39 distinct files matched the ARM64 audit.

| Encoder | Successful throughput | Total bytes | Maximum peak RSS |
| --- | ---: | ---: | ---: |
| img with compact scoring and alpha routes | 0.710 images/s | 8,551,008 | 644 MiB |
| Frozen cwebp search | 0.496 images/s | 8,618,810 | 1,237 MiB |

The paired median wall ratio was 0.687 (range
0.679–0.704) and the paired median peak RSS ratio
was 0.523 (range 0.520–0.540). Photopea was the
sole larger img winner at 30,052 versus 28,792 bytes.

## Lossless search removals

The single-thread direct size matrix covered seven inputs at L1, L6 and L9. Current Webpkit, three removal variants, and cwebp 1.6.0 produced 105 outputs. Independent dwebp decoding reproduced the source dimensions and RGBA8 samples for every output, including RGB under zero alpha. These direct encodes use empty metadata. Pixel verification compares expanded PNG samples, while the product workflow uses the original file and verifies color and fidelity.

| Change | Largest growth against current |
| --- | ---: |
| Remove sub-image optimal parsing, retaining greedy and literal alternatives | 0.026% on photopea-ui L9 |
| Emit only sub-image literals | 0.212% on mm-logo-alpha L9 |
| Retain merged histogram membership, omitting cross-entropy reassignment | 0.048% on camera L9 |

Each variant met the 0.25% case cap and the named L9 cwebp gaps. To reproduce, start from `d5670fd`. For the first two variants, change sub-image serialization in `codecs/webpkit/src/lossless/vp8l/encode.rs` while preserving the main image parse. For the third, track each original block's merge representative in both builders in `codecs/webpkit/src/lossless/vp8l/meta.rs` and use the surviving histograms directly. Encode RGBA8 through Webpkit with the explicit lossless effort level and empty metadata, and use `cwebp -z N -exact` at the same level.

Single-thread L1 timing kept five paired rounds per fixture on the M1 Max. Every timed output matched its independently decoded size-matrix output byte for byte. There were two build overlaps, one post-run load rejection and one load deferral. The wall ratios below use the geometric mean of per-fixture medians of paired ratios, with 95% bootstrap intervals over the seven fixtures.

| Comparison | Wall ratio | Peak RSS ratio |
| --- | ---: | ---: |
| Greedy sub-image and literals / current | 0.992 [0.987, 0.996] | 1.004 [0.993, 1.017] |
| Sub-image literals only / current | 0.988 [0.983, 0.994] | 0.987 [0.975, 0.997] |
| Merged histogram membership / current | 0.992 [0.985, 0.999] | 0.964 [0.937, 0.988] |
| Current / cwebp `-z1` | 110.85 [65.56, 200.98] | 5.17 [4.72, 5.74] |

The direct L1 current-to-cwebp byte ratio was 0.824× [0.600, 0.985]. The direct wall interval includes process startup, PNG input preparation and writing the WebP output.

The same seven-fixture protocol at L6 retained all five rounds per fixture and discarded three attempts that overlapped Cargo builds.

| Comparison | Wall ratio | Peak RSS ratio |
| --- | ---: | ---: |
| Greedy sub-image and literals / current | 0.984 [0.976, 0.992] | 1.000 [0.992, 1.009] |
| Sub-image literals only / current | 0.978 [0.969, 0.987] | 0.998 [0.990, 1.007] |
| Merged histogram membership / current | 0.993 [0.988, 0.999] | 0.975 [0.964, 0.988] |
| Current / cwebp `-z6` | 138.04 [58.41, 340.76] | 4.65 [3.64, 5.77] |

The direct L6 current-to-cwebp byte ratio was 0.956× [0.861, 1.019].

### Literal-only sub-images meet the removal gates

L9 retained five paired rounds per fixture with no load or build discards. All three variants ran on chelsea, grass and large. Literal-only, the fastest at L1 and L6, ran on all seven. At L9, literal-only wall was 0.989× [0.983, 0.993] and peak RSS was 0.994× [0.988, 0.999] against the prior encoder. Across all 21 fixture-level pairs, the largest increases were 0.14% wall, 1.69% peak RSS and 0.212% bytes. Every fixture retained nonincreasing output bytes from L1 to L6 to L9.

The adopted encoder writes literal tokens for sub-images. The main-image parse and cross-entropy cluster reassignment stay in use. Native Linux passed 925 release library tests, 374 lossless tests with 4,096 property cases, 932 Rayon and oracle tests, the alloc-only check, and 37 codec, boundary and optimizer tests. Independent dwebp decoding verified exact RGBA8 for every named lossless output.

## Direct lossless against cwebp

On the Apple M1 Max, the selected encoder and cwebp 1.6.0 each retained five rounds per fixture and level in both modes. The default mode exposed ten cores to Rayon and passed `-mt` to cwebp. All 210 default-mode outputs matched the corresponding single-thread hashes from the independent exact-decode proof. At default threads, host load deferred or discarded zero attempts at L1, seven at L6, and 29 at L9.

| Threads | Level | img / cwebp wall | img / cwebp peak RSS | img / cwebp bytes |
| --- | ---: | ---: | ---: | ---: |
| One | 1 | 109.466 [64.722, 198.756] | 5.114 [4.693, 5.664] | 0.824 [0.600, 0.985] |
| One | 6 | 135.191 [56.764, 334.348] | 4.639 [3.618, 5.774] | 0.956 [0.861, 1.019] |
| One | 9 | 12.875 [5.055, 32.092] | 6.151 [3.152, 12.524] | 0.998 [0.940, 1.041] |
| Default | 1 | 22.320 [13.335, 39.962] | 12.479 [12.054, 12.935] | 0.824 [0.600, 0.985] |
| Default | 6 | 22.009 [9.557, 52.824] | 12.148 [9.030, 15.366] | 0.956 [0.861, 1.019] |
| Default | 9 | 3.556 [1.428, 8.531] | 7.743 [5.266, 11.489] | 0.998 [0.940, 1.041] |

Ratios are geometric means of per-fixture paired medians, with 95% bootstrap intervals over the seven fixtures. Default threads reduced the aggregate wall gap and widened the peak RSS gap. At L9 the aggregate output size was close to cwebp, with different results across fixtures. For example, large used 0.853× the bytes and photopea-ui used 1.082×.

### Reproduce the comparison

Use `b92e0d1` and cwebp/dwebp 1.6.0. Use the `dist` profile for img and its Webpkit dependency. Run `coffee.png` and `grass.png` from `benchmarks/corpus`, `large.png` from `benchmarks/corpus/generated`, and `camera.png`, `chelsea.png`, `mm-logo-alpha.png` and `photopea-ui.png` from `benchmarks/corpus/validation`.

For each PNG, decode with `StillImage`, expand the 8-bit samples to RGBA without applying the ICC profile, and construct `ImageRef` with `PixelLayout::Rgba8`. Encode once using `Encoder::lossless().effort(Effort::level(level)).metadata(Metadata::none()).encode_ref(input)` and write its bytes. For cwebp use `cwebp -z LEVEL -exact INPUT -o OUTPUT`. Run both at levels 1, 6 and 9. Use one Rayon thread without `-mt` for the single-thread mode. For default threading, unset `RAYON_NUM_THREADS` and add `-mt` for cwebp. Decode with `dwebp -pam` and check dimensions and all four sample channels against the source PNG expanded to RGBA8, including hidden RGB.

Measure wall from child launch through exit, including PNG input preparation and output writing. On macOS take each child's maximum resident set from `wait4`. Alternate tool order over five admitted rounds for each fixture and level. Gate before and after each pair and discard pairs that overlap builds. Match each timed encode to the hash of its independently decoded output. Use the median of paired img/cwebp ratios per fixture, then take the geometric mean over the seven fixtures at each level. Bootstrap intervals resample fixtures.

## Scored workflow against cwebp

On the Apple M1 Max, img Fast and the cwebp method 4 grid ran five interleaved rounds per fixture at score floors 80, 90 and 95. All 14 fixture and thread-mode captures passed the timing gates on their first attempt. The 420 records included 320 passing outputs. In both modes, coverage, achieved scores and output sizes were identical. The default mode exposed ten cores to Rayon and passed `-mt` to cwebp.

| Threads | img passing cells | cwebp passing cells | img / cwebp wall | img / cwebp peak child RSS | img / cwebp bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| One | 21/21 | 11/21 | 5.921× | 7.760× | 0.589× |
| Default | 21/21 | 11/21 | 2.589× | 12.602× | 0.589× |

The ratios use the geometric mean of paired medians over the 11 jointly passing cells in each mode. cwebp reached 80 on coffee, large, mm-logo-alpha and photopea-ui, 90 on camera and chelsea, and 95 on grass. Default-thread wall ratios ranged from 1.623× on grass at 80 to 16.850× on mm-logo-alpha at 80. On large at 80, peak child RSS was 43.699× cwebp and the output used 0.104× the bytes.

`make benchmark-verify` passed with all 14 capture documents and their output files present. It rechecked the 320 passing outputs and the saved schema, coverage counts and summaries.

Selected single-thread medians show how achieved scores and bytes vary at the same floor.

| Fixture | Score floor | img bytes at score | cwebp bytes at score | img / cwebp wall |
| --- | ---: | ---: | ---: | ---: |
| coffee | 80 | 53,874 at 80.42 | 87,502 at 85.82 | 3.61× |
| grass | 95 | 165,462 at 95.22 | 176,330 at 95.73 | 3.93× |
| large | 80 | 4,358 at 100.00 | 42,032 at 84.08 | 16.22× |
| mm-logo-alpha | 80 | 24,722 at 100.00 | 67,296 at 84.50 | 20.79× |

Large and mm-logo-alpha used lossless img output. The scored comparison measures search, selection and score-floor coverage. The direct lossy sweep uses interpolated matched scores. [Direct lossy comparison](#current-direct-lossy-size-sweep)

### Reproduce the workflow comparison

In a disposable worktree at `b92e0d1`, build img with `cargo build --locked --profile dist --features build-binary` and the harness with `cargo build --locked --profile dist --all-features --example benchmark`. Put cwebp 1.6.0 on `PATH`. From the worktree, run one capture per fixture and thread mode so an interrupted round does not invalidate the other fixtures.

```sh
IMG_BENCH_BIN="$PWD/target/dist/img" IMG_BENCH_TOOLS=img,cwebp \
  IMG_BENCH_FIXTURES=coffee.png IMG_BENCH_PEAK_CHILD_RSS=1 \
  IMG_BENCH_OUTPUT_PREFIX=coffee-single- IMG_RESULTS_NAME=coffee-single.json \
  target/dist/examples/benchmark run
```

Use the seven direct-comparison inputs. Set `IMG_BENCH_CORPUS=validation` for camera, chelsea, mm-logo-alpha and photopea-ui. For the default mode, set `IMG_BENCH_DEFAULT_THREADS=1` and use a distinct result name and prefix. Gate before and after each capture and discard overlaps with builds. Run `make benchmark-verify` in the worktree containing the saved records and their output files.

The harness runs five interleaved repetitions at score floors 80, 90 and 95. img uses the Fast workflow with a ten-candidate cap. cwebp searches method 4 at qualities 0, 25, 50, 75, 95 and 100 with exact hidden RGB and alpha quality 100. Compare only jointly completed cells and record achieved scores as well as requested floors. The wall includes reference preparation, encoder launches, readback, decode and score. Peak child RSS is the largest peak among encoder launches within that fixture and target, with separate launches for the cwebp qualities.

## Still decode against dwebp

Build the img harness with `cargo build --locked --profile dist --features
build-binary --example webp-decode`. Prepare VP8 with pinned cwebp 1.6.0
using `-m 4 -q 75 -exact -alpha_q 100` and VP8L with `-z 6 -exact`.
Use the same encoded inputs for both decoders. Record their hashes.

```sh
python3 benchmarks/codecs/webp-decode.py target/dist/examples/webp-decode \
  /path/to/pinned/dwebp single .work/tmp/webp-decode-single.json \
  .work/tmp/webp-fixtures/*.webp
```

Use Python 3.10 or later. Repeat with `default` and a distinct results
path. Record the selected CPU set alongside captures that use affinity.
Both sides read the
source file and write packed RGBA8 PAM through a fresh process. The img
harness uses `StillImage::decode` and borrows tightly packed samples when
writing PAM. The earlier baselines below used an owned copy. The reference uses `dwebp -pam` and adds `-mt` in the default mode. Wall
includes startup, output writing and the peak RSS launcher. Each fixture
keeps nine alternating pairs after the load and build overlap gates.
Timed outputs must match their own preflight hashes. Compare parity
only where the preflight outputs have the same dimensions and samples.
The record retains mismatches, including the maximum sample delta and
whether alpha is exact.

The native Linux x86-64 memory capture used CPUs 0–3 on the Ryzen 9
9950X. Both tools decoded VP8 and VP8L made from coffee, grass, large,
mm-logo-alpha and photopea-ui. All 120 fresh-process runs had
byte-identical output within each pair. The table shows the range of
per-fixture img-to-dwebp median RSS ratios from three pairs per fixture
and thread mode. The capture contains no wall results.

| Threads | VP8 peak RSS | VP8L peak RSS |
| --- | ---: | ---: |
| One | 1.161–1.554× | 0.899–1.081× |
| Default | 1.156–1.534× | 0.908–1.049× |

VP8 exceeded the reference's peak RSS on all five inputs in both
modes. The default-thread large VP8 run used 13.62 MiB versus 9.73 MiB.
The img measurements include the packed-sample copy.

The native timing comparison then retained nine gated pairs per
fixture in each thread mode on CPUs 0–3. All 360 timed outputs
matched the reference. The table gives ranges of fixture-level
paired medians. The single-thread and default-thread runs rejected
202 and 92 attempts for host load or build overlap.

| Threads | Codec | img / dwebp wall | img / dwebp peak RSS |
| --- | --- | ---: | ---: |
| One | VP8 | 1.833–3.316× | 1.154–1.431× |
| One | VP8L | 0.919–1.979× | 0.899–1.047× |
| Default | VP8 | 2.091–3.505× | 1.148–1.488× |
| Default | VP8L | 0.917–2.004× | 0.899–1.037× |

### Linux ARM64 decode baseline

Use the same five VP8 and five VP8L fixtures in the Alpine ARM64
guest on the Apple M1 Max. Pin the processes to guest CPUs 0–3.
Build the same PAM harness at `7bf2993` and run dwebp 1.6.0.
Measure with `/usr/bin/time -f` as a fresh process so the Python
runner's memory stays outside short samples. Retain nine admitted
pairs per fixture in each thread mode. All 360 timed outputs matched
the independent PAM preflight, and no rounds were discarded.

| Threads | Codec | Img / dwebp wall | Img / dwebp peak RSS |
| --- | --- | ---: | ---: |
| One | VP8 | 1.234–2.059× | 1.165–1.456× |
| One | VP8L | 0.532–1.488× | 0.896–1.071× |
| Default | VP8 | 1.184–1.672× | 1.157–1.440× |
| Default | VP8L | 0.525–1.496× | 0.897–1.077× |

The ranges show per-fixture paired medians. VP8 still exceeds both
limits on all five fixtures. VP8L has remaining regressions in both
thread modes.

### Borrow decoded samples for PAM output

The trial lets the decode harness call the existing
`StillImage::sample_bytes` accessor and assert that the result borrows the
packed buffer. Build that trial at the same encoder and decoder revision
as the copying harness. Compare both with libwebp 1.6.0's `dwebp -pam -mt`.
Run three interleaved sets of the same ten encoded fixtures with
`taskset -c 0-3 /usr/bin/time -f %M` on Linux x86-64. All 90 runs wrote
byte-identical PAM within their fixture.

| Fixture | Borrowed / copied VP8 peak RSS | Borrowed / copied VP8L peak RSS |
| --- | ---: | ---: |
| coffee | 0.867× | 1.051× |
| grass | 0.967× | 1.063× |
| large | 0.788× | 1.002× |
| mm-logo-alpha | 1.001× | 0.522× |
| photopea-ui | 0.818× | 1.023× |

The ratios compare medians from fresh processes. The small VP8L
measurements on coffee and grass overlap between the two builds.
Borrowing reduced the large lossless alpha logo from 37.6 to 19.6 MiB.
The five VP8 runs still used 1.104–1.240× dwebp's memory. The lossless
alpha improvement came from removing a client-side copy. For lossy
alpha, look at the YUV frame lifetime while the decoder reads and
reconstructs the alpha plane. The trial has no admitted timings and
remains outside the public API.

The PAM harness now uses the public packed sample view. At
`3e8c8e1`, compare it with the copying harness at `00b2716` on
macOS ARM64. Keep the same decoded dimensions, RGB-to-RGBA expansion
for opaque images, and PAM writes. All 540 timed outputs matched the
reference across the three binaries, with nine rounds per fixture and
thread mode and one load discard.

At default threads, the median paired peak RSS ratios against
the copying harness were 0.711× on the VP8 gradient, 0.724× on
Photopea VP8 and 0.566× on the VP8L alpha logo. The VP8L alpha
logo came within dwebp's memory use at 0.613×. The gradient and
Photopea VP8 remained at 1.442× and 1.486× dwebp's RSS.

### Release the lossy YUV frame before alpha reconstruction

In a scratch build of image-webp 0.2.4, copy the frame dimensions and
drop the frame immediately after `fill_rgba` in the still-image alpha
branch of `WebPDecoder::read_image`. The remainder reads the same alpha
chunk and uses the saved dimensions to reconstruct it. Use cwebp 1.6.0
with `-m 4 -q 75 -exact -alpha_q 100` to prepare WebP from
`mm-logo-alpha.png` and `transparent.png`. Both versions fill a caller's
packed RGBA8 buffer and write a PAM file. Run three interleaved sets per
fixture with `taskset -c 0-3 /usr/bin/time -f %M` on Linux x86-64.
Use `dwebp -pam -mt` as the independent reference.

All 18 runs wrote byte-identical PAM within their fixture. The large
logo's median peak RSS fell from 48.3 to 41.7 MiB, or 0.980× dwebp.
The small generated fixture stayed between 1.1 and 1.2 MiB in the
two Rust builds.

Repeat with the img decoder harness from the borrowing trial and a Cargo
path override for the patched image-webp crate. Across all five VP8
fixtures and the generated transparent image, the 54 outputs matched
the reference PAM exactly. On mm-logo-alpha, the img median fell from
49.1 to 42.2 MiB against dwebp's 42.6 MiB. The three candidate-to-dwebp
pairs ranged from 0.958 to 1.0005×. The other five fixtures still had
median RSS ratios above 1.00, from 1.018× on grass to 1.242× on
transparent.

Nine gated Linux x86-64 pairs per thread mode tested the patched
img harness on the alpha logo. All 36 timed outputs matched the
preflight RGBA bytes. Default threading used CPUs 0–3 and discarded
12 attempts. The single-thread capture had no discards. The median
paired img-to-dwebp wall ratio was 2.709× default and 2.310× single.
Peak RSS ratios were 0.992× and 1.0003×, respectively. The candidate
has a remaining wall-time gap and has yet to change the dependency pin.

A gated Linux `perf record -F 199 -e cycles:u --call-graph fp` profile
reused one RGBA output buffer across 320 image-webp decodes of the
alpha logo. The dist build retained line tables and frame pointers.
The horizontal and vertical macroblock filters and the vertical
filter predicate together accounted for 31.1% of sampled self
weight. The two-row fancy upsampler accounted for 14.4%. This
profile measures decoder internals with file I/O outside the loop.

### Webpkit decoder comparison

At `0522839`, build a dist harness with Webpkit's Rayon feature. Read
the file, use `probe` to refuse animation, then use `decode_with`
with the img pixel cap and packed RGBA8 output. Write the returned
samples as PAM. All five VP8 and five VP8L baseline fixtures matched
dwebp exactly in the untimed native x86-64 check.

Nine default-thread pairs on CPUs 0–3 compared the harness with
`dwebp -pam -mt` for three VP8 fixtures. Every timed output matched
its preflight RGBA bytes. Ratios are paired medians.

| Fixture | Webpkit / dwebp wall | Webpkit / dwebp peak RSS |
| --- | ---: | ---: |
| coffee | 2.252× | 1.024× |
| mm-logo-alpha | 1.426× | 0.976× |
| photopea-ui | 1.766× | 1.241× |

The alpha-logo decode is closer to the target with this implementation.
The opaque Photopea UI case exceeds the memory target. This harness
uses Webpkit directly. Any use in img needs the still-image, color and
metadata checks at the img boundary.

An isolated img adapter uses Webpkit for VP8 when the container
declares alpha. The existing parser still rejects animation and
collects metadata within the img limits. The adapter checks the
decoded dimensions against the original canvas. On native Linux,
all 37 release tests passed across `webp_codec`, `codec_boundary`
and `optimizer`. Nine default-thread pairs per fixture on CPUs 0–3
matched the independent RGBA for both alpha inputs. The logo's
paired wall and RSS ratios were 1.480× and 0.996×. The generated
transparent input had ratios of 1.314× and 1.388×. The adapter
remains experimental.

### Native libwebp decoder trial

Build `00b2716` with libwebp-sys 0.14.4 (libwebp 1.6.0). In the
trial, image-webp still parses the container and reads metadata.
Check the native header against the Rust dimensions and decode
into the existing RGB8 or RGBA8 buffer. Use `WebPDecodeRGBInto`
or `WebPDecodeRGBAInto`, with libwebp's default single-thread decode
in both trial thread modes. Keep the Rust WebP encoder. Run the
copying PAM harness on the five VP8 and five VP8L fixtures above,
alternating the Rust baseline, native trial and pinned dwebp.

The M1 Max, Linux ARM64 guest and native 9950X each kept nine
rounds in each thread mode. Both Linux hosts used CPUs 0–3. All
1,620 timed PAM outputs matched the reference across the three
tools, including hidden RGB and alpha on the supplied fixtures.
One macOS round and two Linux x86-64 rounds were discarded.
The ranges below are fixture-level paired medians at default threads.

| Host | Codec | Trial / img wall | Trial / dwebp wall | Trial / dwebp peak RSS |
| --- | --- | ---: | ---: | ---: |
| macOS ARM64 | VP8 | 0.450–0.773× | 0.738–1.168× | 1.075–2.328× |
| macOS ARM64 | VP8L | 0.605–0.956× | 0.632–1.085× | 1.088–1.807× |
| Linux ARM64 | VP8 | 0.470–0.724× | 0.564–1.004× | 1.006–1.481× |
| Linux ARM64 | VP8L | 0.623–1.015× | 0.539–1.082× | 0.921–1.164× |
| Linux x86-64 | VP8 | 0.396–0.609× | 1.151–1.485× | 1.004–1.617× |
| Linux x86-64 | VP8L | 0.566–1.039× | 0.955–1.362× | 0.922–1.151× |

Repeating the x86-64 trial with borrowed decoded samples preserved
all 540 timed PAM outputs. Relative to the copying native trial,
default-thread VP8 peak RSS fell to 0.582× on the gradient and
0.591× on Photopea UI. Both came within dwebp's RSS (0.833× and
0.835×). The alpha logo stayed at 1.007× dwebp and the two smaller
VP8 fixtures remained above 1.00×. The wall-time gate remained
open on all five VP8 inputs.

The native decoder remains a trial. The upstream CMake
`webpdecoder` target also built as a standalone archive on macOS;
it exposes the required decode entry points and contains no
public encode entry point. It provides a way to evaluate the
native decoder with upstream SIMD selection and without building
the C encoder. [libwebp 1.6.0 build definition](https://github.com/webmproject/libwebp/blob/v1.6.0/CMakeLists.txt#L339-L367)

On native Linux x86-64, link the borrowed-output trial to the
same upstream CMake archive instead of the bundled sys build.
Use the pinned 1.6.0 release tarball and build only the
`webpdecoder` target in Release mode. Keep the same nine-pair
measurement, CPU affinity and fixture checks. All 540 timed
outputs matched. At default threads the VP8 wall ratios to
dwebp ranged from 1.080× to 1.369× and peak RSS from 0.824× to
1.194×. The archive reduced the VP8L wall ratio on the gradient
to 0.941×, compared with 1.128× for the bundled build using the
same borrowed output.

A second x86-64 archive build uses `WebPDecoderConfig` with an
external packed output buffer. Set `options.use_threads` for the
default-thread run. Pin the same four CPUs and keep nine pairs per
fixture and mode. All 540 timed outputs matched and no rounds were
discarded. With default threads, the coffee, grass and Photopea VP8
wall ratios against the single-thread native build were 0.754×,
0.857× and 0.894×, respectively.

| VP8 fixture | Threaded trial / dwebp wall | Threaded trial / dwebp peak RSS |
| --- | ---: | ---: |
| coffee | 1.036× | 1.171× |
| grass | 1.061× | 1.263× |
| large | 1.239× | 0.873× |
| mm-logo-alpha | 0.988× | 1.012× |
| photopea-ui | 1.187× | 0.865× |

The wall and memory ratios are fixture-level paired medians.
Every VP8 fixture still has at least one open gate in this build.
