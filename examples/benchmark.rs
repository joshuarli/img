#[path="../benches/support/mod.rs"] mod support;
use std::{fs,path::{Path,PathBuf},process::{Command,Output},time::Instant};
use img::{perceptual::PerceptualReference,still::StillImage};
use serde_json::{json,Value};
fn main() {
    if let Err(error)=run() {eprintln!("benchmark: {error}");std::process::exit(1);}
}
fn run_tool(command: &mut Command, capture_rss: bool) -> Result<(Output, Option<u64>), String> {
    let unavailable = |error| format!("tool unavailable: {error}");
    if !capture_rss {
        return command.output().map(|output| (output, None)).map_err(unavailable);
    }
    let linux = cfg!(target_os = "linux");
    let mut measured = Command::new("/usr/bin/time");
    if linux {
        measured.args(["-f", "%M", "--"]);
    } else {
        measured.arg("-l");
    }
    measured.arg(command.get_program()).args(command.get_args()).env("LC_ALL", "C");
    for (key, value) in command.get_envs() {
        if let Some(value) = value {
            measured.env(key, value);
        } else {
            measured.env_remove(key);
        }
    }
    let output = measured.output().map_err(unavailable)?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let rss = if linux {
        stderr.lines().last().and_then(|line| line.trim().parse::<u64>().ok())
            .and_then(|kib| kib.checked_mul(1024))
    } else {
        stderr.lines().find(|line| line.ends_with(" maximum resident set size"))
            .and_then(|line| line.split_whitespace().next())
            .and_then(|bytes| bytes.parse::<u64>().ok())
    }.ok_or("missing peak child RSS")?;
    Ok((output, Some(rss)))
}
fn run()->Result<(),Box<dyn std::error::Error>> {
    let mode=std::env::args().nth(1).unwrap_or_else(||"capture".into());
    if mode=="preparation-probe" {
        let directory=PathBuf::from(std::env::args_os().nth(2).ok_or("preparation-probe requires an output directory")?);fs::create_dir_all(&directory)?;
        for (name,path) in [("source","corpus/coffee.png"),("candidate","results/coffee_png-rimage-80-0.webp")] {
            let image=StillImage::decode(&fs::read(support::root().join(path))?)?;
            fs::write(directory.join(format!("{name}-samples.bin")),image.samples())?;
            let prepared=image.prepare()?;fs::write(directory.join(format!("{name}-linear.bin")),bytemuck::cast_slice(prepared.linear_rgb()))?;
        }
        return Ok(());
    }
    if mode!="run"&&mode!="capture" {return Err("expected run, capture or preparation-probe".into());}
    let timed=mode=="run";
    let capture_rss=std::env::var("IMG_BENCH_PEAK_CHILD_RSS").is_ok_and(|value| value=="1");
    if capture_rss && !cfg!(any(target_os="linux",target_os="macos")) {
        return Err("peak child RSS requires macOS or GNU time".into());
    }
    let default_threads=std::env::var("IMG_BENCH_DEFAULT_THREADS").is_ok_and(|value| value=="1");
    let rayon_threads=if default_threads {std::thread::available_parallelism()?.get()} else {1};
    if timed && !Command::new("perf-gate-ready").status()?.success() {return Err("perf gate deferred: host busy".into());}
    let repository=Path::new(env!("CARGO_MANIFEST_DIR"));let benchmark=support::root();let output_dir=benchmark.join("results");fs::create_dir_all(&output_dir)?;
    let scratch=repository.join(format!(".work/tmp/benchmark-capture-{}",std::process::id()));fs::create_dir_all(&scratch)?;
    let generated=benchmark.join("corpus/generated");fs::create_dir_all(&generated)?;
    let corpus = std::env::var("IMG_BENCH_CORPUS").ok();
    let mut cases = match corpus.as_deref() {
        Some("validation") => support::validation(),
        Some("webp-optimize") => support::prepared_webp(false),
        Some("webp-optimize-holdout") => support::prepared_webp(true),
        _ => support::photographic().into_iter().map(|(name,bytes)|(name,bytes,String::from("corpus"))).collect(),
    };
    if !matches!(corpus.as_deref(), Some("validation" | "webp-optimize" | "webp-optimize-holdout")) {
        for (name,bytes) in support::generated() {
            let path=generated.join(&name);
            let bytes=if path.exists() {let stored=fs::read(&path)?;if !img::optimizer::samples_equal(&StillImage::decode(&bytes)?,&StillImage::decode(&stored)?) {return Err(format!("generated fixture changed; update {name} explicitly").into());}stored} else {fs::write(path,&bytes)?;bytes};
            cases.push((name,bytes,"corpus/generated".into()));
        }
    }
    let current=std::env::var_os("IMG_BENCH_BIN").map(PathBuf::from).unwrap_or_else(||repository.join("target/dist/img"));
    let original=std::env::var_os("IMG_ORIGINAL_BIN").map(PathBuf::from).unwrap_or_else(||repository.join(".work/tmp/original-target/release/img"));
    let revision=String::from_utf8(Command::new("git").current_dir(repository).args(["rev-parse","HEAD"]).output()?.stdout)?.trim().to_owned();
    let source_diff=Command::new("git").current_dir(repository).args(["diff","HEAD","--","src","codecs/webpkit/src","Cargo.toml","Cargo.lock","examples/benchmark.rs","benches/support/mod.rs"]).output()?.stdout;
    let source_diff_sha256={use sha2::{Digest,Sha256};Sha256::digest(&source_diff).iter().map(|byte| format!("{byte:02x}")).collect::<String>()};
    let binary_sha256={use sha2::{Digest,Sha256};Sha256::digest(fs::read(&current)?).iter().map(|byte| format!("{byte:02x}")).collect::<String>()};
    let withdrawn=std::env::var_os("IMG_WITHDRAWN_BIN").map(PathBuf::from).unwrap_or_else(||repository.join(".work/wt/withdrawn/target/release/rimage"));
    let tool_filter: Option<Vec<String>> = std::env::var("IMG_BENCH_TOOLS").ok().map(|v| v.split(',').map(str::to_string).collect());
    let selected = |label: &str| tool_filter.as_ref().is_some_and(|filter| filter.iter().any(|tool| tool == label));
    let optimize = selected("img-optimize") || selected("cwebp-search-optimize");
    if optimize && tool_filter.as_ref().is_some_and(|filter| filter.iter().any(|tool| {
        !matches!(tool.as_str(), "img-optimize" | "cwebp-search-optimize")
    })) {
        return Err("select only optimize tools for a WebP optimize capture".into());
    }
    let mut tools=vec![("img",current.as_os_str().to_owned(),"new"),("img-png",current.as_os_str().to_owned(),"new-png"),("original-mozjpeg",original.as_os_str().to_owned(),"original-jpeg"),("original-oxipng",original.as_os_str().to_owned(),"original-png"),("original-ravif",original.as_os_str().to_owned(),"original-avif"),("cwebp","cwebp".into(),"cwebp"),("cwebp-lossless","cwebp".into(),"cwebp-lossless")];
    if selected("img-optimize") {
        tools.push(("img-optimize", current.as_os_str().to_owned(), "new-optimize"));
    }
    if selected("cwebp-search") || selected("cwebp-search-optimize") {
        let reference = std::env::var_os("IMG_BENCH_CWEBP_BIN").ok_or("cwebp-search requires IMG_BENCH_CWEBP_BIN")?;
        let reference = fs::canonicalize(reference)?;
        let version = Command::new(&reference).arg("-version").output()?;
        if !version.status.success() || String::from_utf8(version.stdout)?.lines().next() != Some("1.6.0") {
            return Err("cwebp-search requires cwebp 1.6.0".into());
        }
        let label = if optimize { "cwebp-search-optimize" } else { "cwebp-search" };
        tools.push((label, reference.into_os_string(), label));
    }
    tools.extend([("img-jpeg",current.as_os_str().to_owned(),"new-jpeg"),("img-avif",current.as_os_str().to_owned(),"new-avif")]);
    if withdrawn.exists() {tools.extend([("withdrawn",withdrawn.as_os_str().to_owned(),"withdrawn"),("zen-jpeg",withdrawn.as_os_str().to_owned(),"withdrawn-jpeg"),("zen-png",withdrawn.as_os_str().to_owned(),"withdrawn-png"),("zen-avif",withdrawn.as_os_str().to_owned(),"withdrawn-avif")]);}
    let mut tool_digests=serde_json::Map::new();
    {
        use sha2::{Digest,Sha256};
        for (tool,executable,_) in &tools {
            let digest=fs::read(executable).ok().map(|bytes|Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>()).unwrap_or_else(||"unavailable".into());
            tool_digests.insert((*tool).to_owned(),json!(digest));
        }
    }
    let rustc=Command::new("rustc").arg("--version").output().ok().map(|o|String::from_utf8_lossy(&o.stdout).trim().to_owned());
    let output_prefix=std::env::var("IMG_BENCH_OUTPUT_PREFIX").unwrap_or_default();
    let fixture_filter: Option<Vec<String>> = std::env::var("IMG_BENCH_FIXTURES").ok().map(|v| v.split(',').map(str::to_string).collect());
    if let Some(filter)=&fixture_filter {cases.retain(|(name,_,_)|filter.iter().any(|f|f==name));}
    if optimize {
        cases.retain(|(_, source, _)| img::still::Format::sniff(source).is_ok_and(|format| format == img::still::Format::Webp));
        if cases.is_empty() {
            return Err("WebP optimize capture has no WebP fixtures".into());
        }
    }
    let floors: &[f64] = if corpus.as_deref() == Some("webp-optimize-holdout") {
        &[70.0, 75.0, 78.0, 86.0]
    } else if optimize {
        &[70.0, 75.0, 80.0, 90.0, 95.0]
    } else {
        &[80.0, 90.0, 95.0]
    };
    let mut records=vec![];
    for run in 0..if timed {5} else {1} {
        for (name,source,source_directory) in &cases {
            let image=StillImage::decode(source)?;let (width,height)=image.dimensions();
            let optimize_source_sha256 = optimize.then(|| {
                use sha2::{Digest, Sha256};
                Sha256::digest(source).iter().map(|byte| format!("{byte:02x}")).collect::<String>()
            });
            for &target in floors {
                let mut order=(0..tools.len()).collect::<Vec<_>>();if run%2==1 {order.reverse();}
                for index in order {
                    let (tool,executable,kind)=&tools[index];
                    if let Some(filter) = &tool_filter {
                        if !filter.iter().any(|t| t == tool) { continue; }
                    }
                    if kind.ends_with("png") && target!=80.0 {continue;}
                    let mut record=support::record_base(tool,name,&revision);record["attempts"]=json!([]);record["run"]=json!(run);record["target"]=json!(target);record["sourcePath"]=json!(format!("{source_directory}/{name}"));record["width"]=json!(width);record["height"]=json!(height);record["inputBytes"]=json!(source.len());record["parameters"]=match *kind {"new"|"new-optimize"=>json!({"target":target,"effort":"fast","globalCandidateCap":10}),"withdrawn"=>json!({"target":target,"effort":"fast","oracle":"rimage 5424df8 zenwebp 0.4.6"}),"new-png"=>json!({"lossless":true,"effort":"fast"}),"original-jpeg"=>json!({"qualityGrid":[1,25,50,75,95,100],"progressive":true,"qtable":"NRobidoux"}),"original-png"=>json!({"lossless":true,"effort":2}),"original-avif"=>json!({"qualityGrid":[1,25,50,75,95,100],"speed":6,"sourcePrecision":"original ravif defaults to 10-bit; scored decode may refuse"}),_=>json!({"qualityGrid":[0,25,50,75,95,100],"method":4,"alphaQuality":100,"exact":true,"metadata":"all"})};
                    if kind.starts_with("cwebp-search") {
                        record["parameters"]["losslessLevels"] = json!([1, 6, 9]);
                    }
                    if optimize {
                        record["parameters"]["operation"] = json!("optimize");
                        record["sourceSha256"] = json!(optimize_source_sha256);
                    }
                    let tool_default_threads=default_threads && (kind.starts_with("new") || kind.starts_with("cwebp"));
                    if tool_default_threads {
                        record["threadMode"]=json!("default");
                        record["threads"]=if kind.starts_with("new") {json!(rayon_threads)} else {Value::Null};
                    }
                    let extension=if kind.ends_with("jpeg") {"jpg"} else if kind.ends_with("png") {"png"} else if kind.ends_with("avif") {"avif"} else {"webp"};
                    let input=benchmark.join(source_directory).join(name);
                    let target_name=format!("{}{}{}-{}-{}-{}.{}",output_prefix,if timed {"timed-"} else {""},name.replace('.',"_"),tool,target,run,extension);let saved=output_dir.join(&target_name);
                    let reference_optimize = optimize && *kind == "cwebp-search-optimize";
                    let img_optimize = *kind == "new-optimize";
                    let mut img_optimize_wall = None;
                    let start=Instant::now();
                    let result=(||->Result<(Vec<u8>,Option<f64>,bool),String> {
                        let exact_kind=kind.ends_with("png")||*kind=="cwebp-lossless";
                        if image.bit_depth()>8 && !kind.ends_with("png") {return Err("quality comparison excludes high-depth samples; exact proof is separate".into());}
                        let reference_source = if reference_optimize {
                            let bytes = fs::read(&input).map_err(|err| err.to_string())?;
                            let source_image = StillImage::decode(&bytes).map_err(|err| err.to_string())?;
                            let metadata = webpkit::read_metadata(&bytes).map_err(|err| err.to_string())?;
                            Some((source_image, metadata, bytes))
                        } else { None };
                        let image = reference_source.as_ref().map_or(&image, |(decoded, _, _)| decoded);
                        let reference=if exact_kind || img_optimize {None} else {Some(PerceptualReference::new(image).map_err(|e|e.to_string())?)};
                        let mut winner: Option<(Vec<u8>, Option<f64>, bool)> = None;
                        let qualities=if kind.starts_with("new")||kind.starts_with("withdrawn")||kind.ends_with("png")||*kind=="cwebp-lossless" {vec![95]} else if kind.starts_with("original-") {vec![1,25,50,75,95,100]} else {vec![0,25,50,75,95,100]};
                        let lossless_levels: &[u8] = if kind.starts_with("cwebp-search") { &[1, 6, 9] } else { &[] };
                        let candidates = qualities.into_iter().map(|quality| (Some(quality), None))
                            .chain(lossless_levels.iter().map(|&level| (None, Some(level))));
                        for (quality, lossless_level) in candidates {
                            let quality = quality.unwrap_or_default();
                            let candidate_name = match lossless_level {
                                Some(level) => format!("{tool}-z{level}"),
                                None => format!("{tool}-{quality}"),
                            };
                            let attempt=scratch.join(candidate_name);fs::create_dir_all(&attempt).map_err(|e|e.to_string())?;
                            let candidate=attempt.join(if kind.starts_with("original-") {format!("{}.{}",Path::new(name).file_stem().unwrap().to_str().unwrap(),extension)} else {format!("output.{extension}")});
                            if candidate.exists() {fs::remove_file(&candidate).map_err(|e|e.to_string())?;}
                            let mut command=Command::new(executable);
                            if tool_default_threads {
                                command.env_remove("RAYON_NUM_THREADS");
                                if kind.starts_with("cwebp") {command.arg("-mt");}
                            } else {
                                command.env("RAYON_NUM_THREADS","1");
                            }
                            if let Some(level) = lossless_level {
                                command.args(["-quiet", "-z", &level.to_string(), "-exact", "-metadata", "all"])
                                    .arg(&input).arg("-o").arg(&candidate);
                            } else { match *kind {
                                "new"|"withdrawn"=>{command.arg("convert").arg(&input).arg("-o").arg(&candidate).args(["--score",&target.to_string(),"--effort","fast","--quiet"]);},
                                "new-optimize"=>{
                                    command.arg("optimize").arg(&input).arg("-o").arg(&candidate)
                                        .args(["--score",&target.to_string(),"--effort","fast","--quiet"]);
                                },
                                "new-jpeg"|"withdrawn-jpeg"|"new-avif"|"withdrawn-avif"=>{command.arg("convert").arg(&input).arg("-o").arg(&candidate).args(["--format",if kind.ends_with("jpeg") {"jpeg"} else {"avif"},"--score",&target.to_string(),"--effort","fast","--quiet"]);},
                                "new-png"|"withdrawn-png"=>{command.arg("convert").arg(&input).arg("-o").arg(&candidate).args(["--lossless","--effort","fast","--quiet"]);},
                                "original-jpeg"=>{command.arg("mozjpeg").arg(&input).arg("-d").arg(&attempt).args(["-q",&quality.to_string(),"-t","1","--quiet"]);},
                                "original-png"=>{command.arg("oxipng").arg(&input).arg("-d").arg(&attempt).args(["--effort","2","-t","1","--quiet"]);},
                                "original-avif"=>{command.arg("avif").arg(&input).arg("-d").arg(&attempt).args(["-q",&quality.to_string(),"--speed","6","-t","1","--quiet"]);},
                                "cwebp-lossless"=>{command.args(["-quiet","-lossless","-z","9","-exact","-metadata","all"]).arg(&input).arg("-o").arg(&candidate);},
                                _=>{command.args(["-quiet","-q",&quality.to_string(),"-m","4","-alpha_q","100","-exact","-metadata","all"]).arg(&input).arg("-o").arg(&candidate);},
                            } }
                            let invocation=std::iter::once(command.get_program()).chain(command.get_args()).map(|arg|arg.to_string_lossy().into_owned()).collect::<Vec<_>>();
                            let (output,rss)=run_tool(&mut command,capture_rss)?;
                            if img_optimize {
                                img_optimize_wall = Some(start.elapsed());
                            }
                            if let Some(rss)=rss {
                                record["peakChildRssBytes"]=json!(record["peakChildRssBytes"].as_u64().unwrap_or(0).max(rss));
                            }
                            let mut attempt_record = json!({"quality":if kind.ends_with("png")||*kind=="cwebp-lossless"||lossless_level.is_some() {None} else {Some(quality)},"command":invocation,"exitCode":output.status.code(),"stderr":String::from_utf8_lossy(&output.stderr)});
                            if let Some(level) = lossless_level {
                                attempt_record["losslessLevel"] = json!(level);
                            }
                            record["attempts"].as_array_mut().unwrap().push(attempt_record);
                            if !output.status.success() {continue;}
                            let bytes=fs::read(&candidate).map_err(|e|e.to_string())?;
                            let attempt = record["attempts"].as_array_mut().unwrap().last_mut().unwrap();
                            attempt["bytes"] = json!(bytes.len());
                            if let Some((_, metadata, original)) = &reference_source {
                                if bytes.len() >= original.len()
                                    || !webpkit::read_metadata(&bytes).is_ok_and(|candidate| &candidate == metadata)
                                {
                                    continue;
                                }
                            }
                            if img_optimize {
                                let original = webpkit::read_metadata(source).map_err(|err| err.to_string())?;
                                let candidate = webpkit::read_metadata(&bytes).map_err(|err| err.to_string())?;
                                if original != candidate {return Err("WebP optimize metadata differs from source".into());}
                                if &bytes == source {
                                    attempt["score"] = json!(100.0);
                                    winner = Some((bytes, Some(100.0), true));
                                    break;
                                }
                            }
                            let decoded=StillImage::decode(&bytes).map_err(|e|e.to_string())?;
                            if decoded.dimensions()!=image.dimensions() {return Err("output dimensions differ".into());}
                            let samples_match=if *kind=="cwebp-lossless" && input.extension().is_some_and(|e|e=="jpg"||e=="jpeg") {
                                support::libwebp_domain_exact(&input,&candidate)?
                            } else {
                                img::optimizer::samples_equal(&image,&decoded)
                            };
                            if (exact_kind || lossless_level.is_some()) && !samples_match {continue;}
                            let score = if exact_kind {
                                None
                            } else {
                                let score = if let Some(reference) = &reference {
                                    reference.score_encoded(&bytes)
                                } else {
                                    PerceptualReference::new(image).and_then(|reference| reference.score_encoded(&bytes))
                                };
                                let score = match score {
                                    Ok(score) => score,
                                    Err(error) if reference_optimize => {
                                        attempt["scoreError"] = json!(error.to_string());
                                        continue;
                                    }
                                    Err(error) => return Err(error.to_string()),
                                };
                                attempt["score"] = json!(score);
                                if score < target {continue;}
                                Some(score)
                            };
                            if winner.as_ref().is_none_or(|w|bytes.len()<w.0.len()) {winner=Some((bytes,score,samples_match));}
                        }
                        if winner.is_none()
                            && let Some((_, _, original)) = reference_source
                            && record["attempts"].as_array().unwrap().iter().any(|attempt| attempt["bytes"].is_u64())
                        {
                            winner = Some((original, Some(100.0), true));
                        }
                        let winner = winner.ok_or("no qualifying evaluated output (tool failure or fidelity refusal)")?;
                        if reference_optimize {
                            img::publication::publish(
                                &winner.0, img::publication::Destination::New(&scratch.join(format!("{target_name}.winner"))), None,
                            ).map_err(|err| err.to_string())?;
                        }
                        Ok(winner)
                    })();
                    let elapsed=img_optimize_wall.unwrap_or_else(|| start.elapsed()).as_secs_f64()*1000.0;
                    if optimize
                        && let Ok((bytes, _, _)) = &result
                    {
                        record["unchanged"] = json!(bytes == source);
                    }
                    match result {
                        Ok((bytes,score,exact))=>{fs::write(&saved,&bytes)?;record["completed"]=json!(true);record["lossless"]=json!(exact);record["exactSamples"]=json!(exact);record["score"]=json!(score);record["outputBytes"]=json!(bytes.len());record["outputWidth"]=json!(width);record["outputHeight"]=json!(height);record["outputPath"]=json!(format!("results/{target_name}"));record["matchedWithinHalfPoint"]=json!(score.is_some_and(|s|s-target<=0.5));if timed {record["timingAccepted"]=json!(true);record["elapsedMs"]=json!(elapsed);}},
                        Err(error)=>record["failure"]=json!(error),
                    }
                    support::validate_record(&record)?;records.push(record);
                }
            }
        }
    }
    if timed && !Command::new("perf-gate-ready").arg("-1").status()?.success() {return Err("discard overlapping timings; post-run perf gate failed".into());}
    let document=json!({"schemaVersion":1,"revision":revision,"architecture":std::env::consts::ARCH,"rustc":rustc,"cargoProfile":"dist","rayonThreads":rayon_threads,"threadMode":if default_threads {"default"} else {"single"},"toolSha256":Value::Object(tool_digests),"timingGate":if timed {"accepted"} else {"not measured: capture mode"},"runsPerSide":if timed {5} else {1},"sourceDirty":!source_diff.is_empty(),"sourceDiffSha256":source_diff_sha256,"binarySha256":binary_sha256,"tools":{"img":"locked repository dist","original":"66fc0fc plus docs/original-build.patch, release; mozjpeg 0.10.13 (mozjpeg-sys 2.2.3), oxipng 10.2.1, ravif 0.13.0","cwebp":if default_threads {"1.6.0, -mt; cwebp-lossless adds -lossless -z 9"} else {"1.6.0, single-threaded; cwebp-lossless adds -lossless -z 9"},"withdrawn":"pre-merge master 5424df8 (zenwebp 0.4.6), IMG_WITHDRAWN_BIN or .work/wt/withdrawn","jpegli":"unavailable","dedicatedAvif":"standalone unavailable; original ravif 0.13.0 included but emits unsupported 10-bit"},"summary":support::summarize(&records),"records":records});
    let results_name=std::env::var("IMG_RESULTS_NAME").unwrap_or_else(|_| if timed {"timed.json".to_string()} else {"untimed.json".to_string()});
    fs::write(output_dir.join(results_name),serde_json::to_vec_pretty(&document)?)?;
    println!("saved {} records; {} completed",document["records"].as_array().unwrap().len(),document["records"].as_array().unwrap().iter().filter(|r|r["completed"]==true).count());
    Ok(())
}
