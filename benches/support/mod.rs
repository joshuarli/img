#![allow(dead_code)]
use std::{fs,path::{Path,PathBuf},process::Command};
use img::still::{Effort,EncodingMode,Format,SampleLayout,StillImage};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}
pub fn root()->PathBuf {Path::new(env!("CARGO_MANIFEST_DIR")).join("benchmarks")}
fn load_corpus(dir:&Path)->Vec<(String,Vec<u8>)> {
    let manifest:Value=serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    manifest["sources"].as_array().unwrap().iter().map(|entry| {
        let name=entry["file"].as_str().unwrap();let bytes=fs::read(dir.join(name)).unwrap();
        assert_eq!(sha256_hex(&bytes),entry["sha256"].as_str().unwrap());
        assert!(!entry["license"].as_str().unwrap().is_empty());assert!(!entry["evidence"].as_str().unwrap().is_empty());
        let decoded=StillImage::decode(&bytes).unwrap_or_else(|e|panic!("{name}: {e}"));assert_eq!(decoded.dimensions(),(entry["width"].as_u64().unwrap() as u32,entry["height"].as_u64().unwrap() as u32));
        (name.to_owned(),bytes)
    }).collect()
}
pub fn photographic()->Vec<(String,Vec<u8>)> {load_corpus(&root().join("corpus"))}
pub fn validation()->Vec<(String,Vec<u8>,String)> {
    load_corpus(&root().join("corpus/validation")).into_iter().map(|(name,bytes)|(name,bytes,String::from("corpus/validation"))).collect()
}
pub fn prepared_webp(holdout: bool) -> Vec<(String, Vec<u8>, String)> {
    let directory = if holdout { "../.work/tmp/webp-optimize-holdout" } else { "../.work/tmp/webp-optimize-inputs" };
    load_corpus(&root().join(directory)).into_iter()
        .map(|(name, bytes)| (name, bytes, directory.to_owned()))
        .collect()
}
pub fn generated()->Vec<(String,Vec<u8>)> {
    let mut cases=vec![];
    for name in ["ui","text","line","flat","transparent","gray","large","icc","deep"] {
        let (w,h)=if name=="large" {(2048,1024)} else {(96,64)};
        let layout=match name {"transparent"=>SampleLayout::Rgba8,"gray"=>SampleLayout::Gray8,"deep"=>SampleLayout::Gray16,_=>SampleLayout::Rgb8};
        let samples=(0..h).flat_map(|y|(0..w).flat_map(move|x| {
            let rgb=match name {
                "ui"=>[if x%32<30 {230} else {50},if y%16<14 {200} else {20},180],
                "text"=>[if x%7<2 && y%12<9 {20} else {250};3],
                "line"=>[if x%13==y%13 {0} else {255};3],
                "flat"=>[80,120,160],
                _=>[(x*255/w) as u8,(y*255/h) as u8,((x+y)*255/(w+h)) as u8],
            };
            match name {"transparent"=>vec![rgb[0],rgb[1],rgb[2],((x+y)%256) as u8],"gray"=>vec![rgb[0]],"deep"=>((x*65535/w) as u16).to_ne_bytes().to_vec(),_=>rgb.to_vec()}
        })).collect();
        let image=StillImage::from_samples(w,h,layout,samples).unwrap();
        let mut bytes=image.encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap();
        if name=="icc" {
            let mut info=png::Info::with_size(w,h);info.color_type=png::ColorType::Rgb;info.bit_depth=png::BitDepth::Eight;let mut profile=moxcms::ColorProfile::new_srgb().encode().unwrap();
            // moxcms 0.8.1 writes wall-clock creation time regardless of the profile field.
            profile[24..36].copy_from_slice(&[7,208,0,1,0,1,0,0,0,0,0,0]);info.icc_profile=Some(std::borrow::Cow::Owned(profile));
            bytes.clear();png::Encoder::with_info(&mut bytes,info).unwrap().write_header().unwrap().write_image_data(&image.samples()).unwrap();
        }
        cases.push((format!("{name}.png"),bytes));
    }
    let bytes=StillImage::decode(&cases[0].1).unwrap().encode(Format::Webp,EncodingMode::Lossless,Effort::Fast).unwrap();cases.push(("compressed.webp".into(),bytes));cases
}
#[derive(Debug,PartialEq)]
pub enum Gate {Improvement,Regression,Unchanged,BaselineDebt,Deferred}
pub fn gate(baseline:Option<(f64,f64)>,candidate:Option<(f64,f64)>,baseline_complete:bool,candidate_complete:bool)->Gate {
    if !candidate_complete {return Gate::Regression;}
    if !baseline_complete {return Gate::BaselineDebt;}
    let (Some((base,base_spread)),Some((new,new_spread)))=(baseline,candidate) else {return Gate::Deferred;};
    assert!(base.is_finite()&&base>0.0&&new.is_finite()&&new>0.0);
    let noise=base_spread.max(new_spread);
    if new-base>base*0.1 && new-base>noise {Gate::Regression} else if base-new>noise {Gate::Improvement} else {Gate::Unchanged}
}
pub fn validate_record(value:&Value)->Result<(),String> {
    let fail=||Err("invalid saved benchmark record".into());
    if value["schemaVersion"]!=1 || !value["tool"].is_string()||!value["fixture"].is_string()||!value["revision"].is_string() {return fail();}
    let expected_command=match value["tool"].as_str() {Some("original-mozjpeg")=>Some("mozjpeg"),Some("original-oxipng")=>Some("oxipng"),Some("original-ravif")=>Some("avif"),Some("img-optimize")=>Some("optimize"),Some("img"|"img-png"|"img-jpeg"|"img-avif"|"zen-jpeg"|"zen-png"|"zen-avif"|"rimage"|"rimage-png")=>Some("convert"),_=>None};
    if let Some(expected)=expected_command {let attempts=value["attempts"].as_array().ok_or("missing tool invocations")?;if attempts.iter().any(|attempt|attempt["command"][1]!=expected) {return Err("benchmark tool label does not match invoked command".into());}}
    if value["completed"]!=true {return if value["failure"].is_string() {Ok(())} else {fail()};}
    let width=value["width"].as_u64().ok_or("missing width")?;let height=value["height"].as_u64().ok_or("missing height")?;
    if width==0||height==0||value["outputWidth"]!=width||value["outputHeight"]!=height||value["inputBytes"].as_u64().is_none_or(|n|n==0)||value["outputBytes"].as_u64().is_none_or(|n|n==0) {return fail();}
    if is_webp_optimize(value) {
        let input = value["inputBytes"].as_u64().unwrap();
        let output = value["outputBytes"].as_u64().unwrap();
        match value["unchanged"].as_bool() {
            Some(true) if output == input && value["lossless"] == true && value["score"] == 100.0 => {},
            Some(false) if output < input => {},
            _ => return Err("WebP optimize must keep the source or make it smaller".into()),
        }
    }
    if value["lossless"]==true {if value["exactSamples"]!=true {return fail();}}
    else {let score=value["score"].as_f64().ok_or("missing score")?;let target=value["target"].as_f64().ok_or("missing target")?;if !score.is_finite()||score<target {return fail();}}
    if value["timingAccepted"]==true {if value["run"].as_u64().is_none_or(|n|n>=5)||value["elapsedMs"].as_f64().is_none_or(|n|!n.is_finite()||n<=0.0) {return fail();}}
    else if !value["elapsedMs"].is_null() {return fail();}
    Ok(())
}
fn is_webp_optimize(record: &Value) -> bool {
    matches!(record["tool"].as_str(), Some("img-optimize" | "cwebp-search-optimize"))
}
/// Outcome of replaying saved benchmark records under the current decoder and scorer.
#[derive(Debug,Default)]
pub struct Verification {pub documents:usize,pub replayed:usize,pub historical_unreplayed:usize,pub missing_artifacts:usize,pub failures:Vec<String>}
/// Replays every saved record. `results/historical.json` names documents captured
/// before a decoder change (their JPEG-source records are checked for identity and
/// size only; their replay path is recorded there) and documents whose outputs were
/// never committed or were later overwritten. Any other mismatch is a failure.
pub fn verify_saved(directory:&Path)->Verification {
    let mut out=Verification::default();if !directory.exists() {return out;}
    let registry:Value=serde_json::from_slice(&fs::read(directory.join("historical.json")).unwrap()).unwrap();
    let listed=|key:&str|->Vec<String> {registry[key]["documents"].as_array().unwrap().iter().map(|d|d.as_str().unwrap().to_owned()).collect()};
    let (historical,missing)=(listed("preDecoderChange"),[listed("missingArtifacts"),listed("overwrittenArtifacts")].concat());
    let mut records=Vec::new();
    let mut files:Vec<_>=fs::read_dir(directory).unwrap().map(|f|f.unwrap().path()).filter(|f|f.extension().is_some_and(|e|e=="json")&&f.file_name()!=Some("historical.json".as_ref())).collect();files.sort();
    for file in files {
        let name=file.file_name().unwrap().to_str().unwrap().to_owned();
        let document:Value=serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();let expected=summarize(document["records"].as_array().unwrap());
        if document["summary"].as_object().unwrap().len()!=expected.as_object().unwrap().len() {out.failures.push(format!("{name}: summary keys differ"));}
        for (key,value) in expected.as_object().unwrap() {if &document["summary"][key]!=value {out.failures.push(format!("{name}: summary {key}"));}}
        for record in document["records"].as_array().unwrap() {records.push((name.clone(),historical.contains(&name),missing.contains(&name),record.clone()));}
        out.documents+=1;
    }
    let next=std::sync::atomic::AtomicUsize::new(0);let results=std::sync::Mutex::new(Vec::new());
    let workers=std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1).min(records.len().max(1));
    std::thread::scope(|scope| {for _ in 0..workers {scope.spawn(|| loop {
        let index=next.fetch_add(1,std::sync::atomic::Ordering::Relaxed);let Some((name,historical,missing,record))=records.get(index) else {break;};
        let outcome=std::panic::catch_unwind(||verify_record(record,*historical,*missing)).unwrap_or_else(|e|Err(e.downcast_ref::<String>().cloned().or_else(||e.downcast_ref::<&str>().map(|s|s.to_string())).unwrap_or_default()));
        results.lock().unwrap().push((name.clone(),record["fixture"].clone(),record["tool"].clone(),outcome));
    });}});
    for (name,fixture,tool,outcome) in results.into_inner().unwrap() {match outcome {
        Ok(Replay::Replayed)=>out.replayed+=1,Ok(Replay::Historical)=>out.historical_unreplayed+=1,Ok(Replay::MissingArtifact)=>out.missing_artifacts+=1,
        Err(e)=>out.failures.push(format!("{name} {fixture} {tool}: {e}")),
    }}
    out.failures.sort();out
}
enum Replay {Replayed,Historical,MissingArtifact}
fn verify_record(record:&Value,historical:bool,missing:bool)->Result<Replay,String> {
    validate_record(record)?;
    if record["completed"]!=true {return Ok(Replay::Replayed);}
    let input=root().join(record["sourcePath"].as_str().unwrap());let output=root().join(record["outputPath"].as_str().unwrap());
    let source_bytes=fs::read(&input).map_err(|e|format!("source {}: {e}",input.display()))?;
    if source_bytes.len() as u64!=record["inputBytes"].as_u64().unwrap() {return Err("source size differs".into());}
    if let Some(expected) = record["sourceSha256"].as_str() {
        if sha256_hex(&source_bytes) != expected {
            return Err("source SHA-256 differs".into());
        }
    }
    if !output.exists() && missing {return Ok(Replay::MissingArtifact);}
    let bytes=fs::read(&output).map_err(|e|format!("output {}: {e}",output.display()))?;
    if bytes.len() as u64!=record["outputBytes"].as_u64().unwrap() {return if missing {Ok(Replay::MissingArtifact)} else {Err("output size differs".into())};}
    if is_webp_optimize(record) {
        if record["unchanged"] == true && bytes != source_bytes {
            return Err("unchanged WebP optimize bytes differ from source".into());
        }
        let source_metadata = webpkit::read_metadata(&source_bytes).map_err(|err| err.to_string())?;
        let candidate_metadata = webpkit::read_metadata(&bytes).map_err(|err| err.to_string())?;
        if source_metadata != candidate_metadata {
            return Err("WebP optimize metadata differs from source".into());
        }
    }
    let jpeg_source=input.extension().is_some_and(|e|e=="jpg"||e=="jpeg");
    if historical && jpeg_source {return Ok(Replay::Historical);}
    let a=StillImage::decode(&source_bytes).map_err(|e|e.to_string())?;let b=StillImage::decode(&bytes).map_err(|e|e.to_string())?;
    if a.dimensions()!=b.dimensions() || a.dimensions()!=(record["width"].as_u64().unwrap() as u32,record["height"].as_u64().unwrap() as u32) {return Err("dimensions differ".into());}
    if record["lossless"]==true {
        let exact=if record["tool"]=="cwebp-lossless" && jpeg_source {libwebp_domain_exact(&input,&output)?} else {img::optimizer::samples_equal(&a,&b)};
        if !exact {return Err("samples differ".into());}
    } else {
        let actual=img::perceptual::PerceptualReference::new(&a).map_err(|e|e.to_string())?.score_encoded(&bytes).map_err(|e|e.to_string())?;
        if actual<record["target"].as_f64().unwrap() || (actual-record["score"].as_f64().unwrap()).abs()>=0.0001 {return Err(format!("actual={actual} saved={}",record["score"]));}
    }
    Ok(Replay::Replayed)
}
fn pnm_rgb(bytes:&[u8])->Result<(u32,u32,Vec<u8>),String> {
    fn token(bytes:&[u8],pos:&mut usize)->Result<String,String> {
        loop {
            while bytes.get(*pos).is_some_and(|b|b.is_ascii_whitespace()) {*pos+=1;}
            if bytes.get(*pos)==Some(&b'#') {while bytes.get(*pos).is_some_and(|b|*b!=b'\n') {*pos+=1;}}
            else {break;}
        }
        let start=*pos;
        while bytes.get(*pos).is_some_and(|b|!b.is_ascii_whitespace()&&*b!=b'#') {*pos+=1;}
        String::from_utf8(bytes[start..*pos].to_vec()).map_err(|e|e.to_string())
    }
    let mut pos=0;
    let magic=token(bytes,&mut pos)?;
    let (w,h):(u32,u32)=(token(bytes,&mut pos)?.parse::<u32>().map_err(|e|e.to_string())?,token(bytes,&mut pos)?.parse::<u32>().map_err(|e|e.to_string())?);
    let _max: u32=token(bytes,&mut pos)?.parse::<u32>().map_err(|e|e.to_string())?;
    pos+=1;
    let channels=match magic.as_str() {"P6"=>3,"P5"=>1,_=>return Err(format!("unsupported PNM magic {magic}"))};
    let count=(w as usize)*(h as usize)*channels as usize;
    let raster=bytes.get(pos..pos+count).ok_or("truncated PNM raster")?.to_vec();
    if channels==1 {
        let mut rgb=Vec::with_capacity(count*3);
        for g in raster {rgb.extend_from_slice(&[g,g,g]);}
        Ok((w,h,rgb))
    } else {Ok((w,h,raster))}
}
pub fn libwebp_domain_exact(input:&Path,candidate:&Path)->Result<bool,String> {
    let reference=Command::new("djpeg").arg("-pnm").arg(input).output().map_err(|e|format!("djpeg unavailable: {e}"))?;
    if !reference.status.success() {return Err(format!("djpeg failed: {}",String::from_utf8_lossy(&reference.stderr)));}
    let output=Command::new("dwebp").arg("-ppm").arg(candidate).args(["-o","-"]).output().map_err(|e|format!("dwebp unavailable: {e}"))?;
    if !output.status.success() {return Err(format!("dwebp failed: {}",String::from_utf8_lossy(&output.stderr)));}
    let a=pnm_rgb(&reference.stdout)?;let b=pnm_rgb(&output.stdout)?;
    Ok(a==b)
}
pub fn record_base(tool:&str,name:&str,revision:&str)->Value {json!({"schemaVersion":1,"tool":tool,"fixture":name,"revision":revision,"threads":1,"architecture":std::env::consts::ARCH,"timingAccepted":false,"elapsedMs":null,"completed":false})}
pub fn summarize(records:&[Value])->Value {
    let mut groups=std::collections::BTreeMap::<String,Vec<&Value>>::new();
    for record in records {groups.entry(format!("{}:{}:{}",record["tool"].as_str().unwrap(),record["fixture"].as_str().unwrap(),record["target"])).or_default().push(record);}
    let median=|values:&mut Vec<f64>| {values.sort_by(f64::total_cmp);let len=values.len();if len==0 {None} else if len.is_multiple_of(2) {Some((values[len/2-1]+values[len/2])*0.5)} else {Some(values[len/2])}};
    let mut result=serde_json::Map::new();
    for (tool,rows) in groups {
        let completed=rows.iter().filter(|r|r["completed"]==true).copied().collect::<Vec<_>>();
        let mut sizes=completed.iter().map(|r|r["outputBytes"].as_u64().unwrap() as f64).collect::<Vec<_>>();let mut timings=completed.iter().filter_map(|r|r["elapsedMs"].as_f64()).collect::<Vec<_>>();
        let time=median(&mut timings);let size=median(&mut sizes);let spread=timings.last().zip(timings.first()).map(|(max,min)|max-min);
        result.insert(tool,json!({"completed":completed.len(),"failures":rows.len()-completed.len(),"medianOutputBytes":size,"medianElapsedMs":time,"spreadMs":spread,"timingGate":if timings.is_empty() {"deferred"} else {"accepted"}}));
    }
    Value::Object(result)
}
