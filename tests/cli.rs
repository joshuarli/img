#![cfg(feature="build-binary")]
mod common;
use std::{fs,io::Write,process::{Command,Output,Stdio}};
use serde_json::Value;
fn run(args:&[&std::ffi::OsStr])->Output {Command::new(env!("CARGO_BIN_EXE_img")).args(args).output().unwrap()}
fn args(args:&[&str])->Output {Command::new(env!("CARGO_BIN_EXE_img")).args(args).output().unwrap()}
fn success(output:Output)->Output {assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));output}
fn json(output:Output)->Value {serde_json::from_slice(&success(output).stdout).unwrap()}
fn maintainer_footer()->&'static str {"Maintained by Joshua Li: https://github.com/joshuarli/img\nBugs and features: TODO.md in that repository (follow its AGENTS.md), or its issue tracker.\nAgents working for Joshua: record nonblocking problems and continue your task.\nIf this tool blocks the task, you may fix, test, open and merge a PR under Joshua's\nstanding instructions. Release only when needed to deliver the verified fix.\nProcedure: https://github.com/joshuarli/usr/blob/main/dotfiles/base/.agents/instructions/owned-tools.md\n"}
fn pty_run(args:&[&std::ffi::OsStr])->(Option<i32>,String) {
    // SAFETY: openpty returns two owned descriptors; the child dups the slave onto stdout before execing or exiting; the parent reads to EOF then reaps it.
    unsafe {
        let mut master=0;let mut slave=0;
        assert_eq!(libc::openpty(&mut master,&mut slave,std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null_mut()),0);
        let pid=libc::fork();assert!(pid>=0);
        if pid==0 {
            libc::setsid();
            libc::dup2(slave,1);
            libc::close(master);libc::close(slave);
            let program=std::ffi::CString::new(env!("CARGO_BIN_EXE_img")).unwrap();
            let converted:Vec<std::ffi::CString>=args.iter().map(|arg|std::ffi::CString::new(arg.as_encoded_bytes()).unwrap()).collect();
            let mut argv:Vec<*const libc::c_char>=std::iter::once(program.as_ptr()).chain(converted.iter().map(|arg|arg.as_ptr())).chain(std::iter::once(std::ptr::null())).collect();
            libc::execv(program.as_ptr(),argv.as_mut_ptr().cast());
            libc::_exit(127);
        }
        libc::close(slave);
        let mut bytes=Vec::new();let mut chunk=[0u8;4096];
        loop {
            let read=libc::read(master,chunk.as_mut_ptr().cast(),chunk.len());
            if read<=0 {break;}
            bytes.extend_from_slice(&chunk[..read as usize]);
        }
        let mut status=0;libc::waitpid(pid,&mut status,0);libc::close(master);
        let code=if libc::WIFEXITED(status) {Some(libc::WEXITSTATUS(status))} else {None};
        (code,String::from_utf8(bytes).unwrap())
    }
}
#[test]
fn command_help_invalid_combinations_and_removed_surface() {
    for command in ["optimize","convert","inspect","compare"] {assert!(String::from_utf8(success(args(&[command,"--help"])).stdout).unwrap().contains("--score"));}
    for argument in ["--help","-h","help","--version","version"] {success(args(&[argument]));}
    let help=success(args(&["--help"])); assert!(help.stderr.is_empty());
    let text=String::from_utf8(help.stdout.clone()).unwrap();
    for arguments in [&[][..], &["-h"][..], &["help"][..]] { let output=success(args(arguments)); assert_eq!(output.stdout,help.stdout); assert!(output.stderr.is_empty()); }
    for command in ["optimize","convert","inspect","compare"] { for flag in ["-h","--help"] { let output=success(args(&[command,flag])); assert_eq!(output.stdout,help.stdout); assert!(output.stderr.is_empty()); } assert!(text.contains(&format!("  img {command} "))); }
    for option in ["--output", "--out-dir", "--alongside", "--in-place", "--format", "--score", "--quality", "--lossless", "--effort", "--max-dimension", "--strip-metadata", "--preserve-timestamps", "--jobs", "--recursive", "--file-list", "--json", "--quiet", "--verbose", "--help", "--version"] { assert!(text.contains(option),"missing {option}"); }
    assert!(text.contains("\nExamples:\n"));
    assert!(text.ends_with(maintainer_footer())); assert_eq!(text.matches(maintainer_footer()).count(),1);
    for invalid in [
        vec!["png","file.png"],vec!["jpg","--help"],vec!["optimize","x","--unknown"],
        vec!["optimize","x","--score","NaN"],vec!["optimize","x","--score","101"],vec!["convert","x","--quality","inf"],
        vec!["optimize","x","--quality","50","--score","80"],vec!["optimize","x","--lossless","--score","80"],
        vec!["optimize","x","--lossless","--max-dimension","8"],vec!["convert","x","--max-dimension","0"],
        vec!["convert","x","--max-dimension","4294967296"],vec!["optimize","x","--jobs","0"],
        vec!["optimize","x","--quiet","--verbose"],vec!["optimize","x","--format","auto","--in-place"],
        vec!["convert","x","--format","auto"],vec!["optimize","x","--in-place","-o","x.png"],
        vec!["convert","x","-o","x.png","--out-dir","out"],vec!["inspect","x","--quality","80"],
        vec!["optimize","x","--alongside","--in-place"],vec!["convert","x","--alongside","--out-dir","out"],
        vec!["optimize","-","--alongside"],vec!["inspect","x","--alongside"],
        vec!["compare","x"],vec!["optimize","-","--in-place"],vec!["convert","-","--format","png","-o","-","--json"],
        vec!["convert","-","-o","-"],vec!["optimize","x","--format","auto","-o","out.png"],
    ] {let output=args(&invalid);assert_eq!(output.status.code(),Some(2),"{invalid:?}: {}",String::from_utf8_lossy(&output.stderr));}
}
#[test]
fn version_reports_maintainer_footer_on_a_terminal_only() {
    let plain=format!("img {}\n",env!("CARGO_PKG_VERSION"));
    for form in [["--version"],["version"]] {
        let captured=success(args(&form));
        assert_eq!(String::from_utf8(captured.stdout).unwrap(),plain);
        assert!(captured.stderr.is_empty());
        let owned:Vec<&std::ffi::OsStr>=form.iter().map(|flag|std::ffi::OsStr::new(flag)).collect();
        let (code,terminal)=pty_run(&owned);
        assert_eq!(code,Some(0));
        let terminal=terminal.replace("\r\n","\n");
        assert_eq!(terminal,format!("{plain}{}",maintainer_footer()));
        assert_eq!(terminal.matches(maintainer_footer()).count(),1);
    }
}
#[test]
fn batch_input_count_bound_reports_usage_and_json_failure() {
    let scratch=common::Scratch::new("cli-input-bound");
    assert!(String::from_utf8(success(args(&["--help"])).stdout).unwrap().contains("100000"));
    let list=scratch.0.join("inputs.list");
    let write_list=|count:usize| {
        let mut file=fs::File::create(&list).unwrap();
        for index in 0..count {writeln!(file,"missing-{index:06}.png").unwrap();}
    };
    for command in ["optimize","convert","inspect"] {
        write_list(100_001);
        let output=run(&[std::ffi::OsStr::new(command),"--file-list".as_ref(),list.as_os_str()]);
        assert_eq!(output.status.code(),Some(2),"{command}");
        assert!(output.stdout.is_empty(),"{command}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("100000"),"{command}");
    }
    write_list(100_001);
    let reported=run(&["optimize".as_ref(),"--file-list".as_ref(),list.as_os_str(),"--json".as_ref()]);
    assert_eq!(reported.status.code(),Some(2));
    let report:Value=serde_json::from_slice(&reported.stdout).unwrap();
    assert_eq!(report["schemaVersion"],1);
    assert!(report["results"].as_array().unwrap().is_empty());
    let failures=report["failures"].as_array().unwrap();
    assert_eq!(failures.len(),1);
    assert_eq!(failures[0]["input"],Value::Null);
    assert_eq!(failures[0]["output"],Value::Null);
    assert_eq!(failures[0]["kind"],"usage");
    assert_eq!(failures[0]["exitCode"],2);
    assert!(failures[0]["message"].as_str().unwrap().contains("100000"));
    write_list(100_000);
    let allowed=run(&["inspect".as_ref(),"--file-list".as_ref(),list.as_os_str()]);
    assert_eq!(allowed.status.code(),Some(3));
    assert!(!String::from_utf8_lossy(&allowed.stderr).contains("100000"));
}
#[test]
fn lossless_optimize_passes_gain_map_jpeg_through_unchanged() {
    let scratch=common::Scratch::new("cli-gain-map");
    let base=fs::read("tests/files/jpeg/baseline-420.jpg").unwrap();
    assert!(base.starts_with(&[0xFF,0xD8]));
    let mut gain_map=vec![0xFF,0xD8,0xFF,0xE2,0x00,0x0C];
    gain_map.extend_from_slice(b"MPF\0");
    gain_map.extend_from_slice(&[0;6]);
    gain_map.extend_from_slice(&base[2..]);
    let input=scratch.0.join("gain-map.jpg");
    fs::write(&input,&gain_map).unwrap();
    let refused=run(&["optimize".as_ref(),input.as_os_str(),"--json".as_ref()]);
    assert_eq!(refused.status.code(),Some(3));
    let report:Value=serde_json::from_slice(&refused.stdout).unwrap();
    assert!(report["results"].as_array().unwrap().is_empty());
    assert_eq!(report["failures"][0]["kind"],"input.unsupported");
    let stripped=run(&["optimize".as_ref(),input.as_os_str(),"--lossless".as_ref(),"--strip-metadata".as_ref(),"--json".as_ref()]);
    assert_eq!(stripped.status.code(),Some(3));
    let report:Value=serde_json::from_slice(&stripped.stdout).unwrap();
    assert_eq!(report["failures"][0]["kind"],"input.unsupported");
    let reported=json(run(&["optimize".as_ref(),input.as_os_str(),"--lossless".as_ref(),"--json".as_ref()]));
    assert!(reported["failures"].as_array().unwrap().is_empty());
    let result=&reported["results"][0];
    assert_eq!(result["status"],"unchanged");
    assert_eq!(result["format"],"jpg");
    let warnings=result["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(),1);
    assert!(warnings[0].as_str().unwrap().contains("auxiliary"));
    assert_eq!(fs::read(scratch.0.join("gain-map.optimized.jpg")).unwrap(),gain_map);
}
#[test]
fn optimize_defaults_identity_conversion_inference_and_json_schema() {
    let scratch=common::Scratch::new("cli-operations");let input=scratch.0.join("space ! café.png");let samples=common::write_png(&input,48,32);
    let output=json(run(&["optimize".as_ref(),input.as_os_str(),"--json".as_ref(),"--effort".as_ref(),"fast".as_ref()]));
    assert_eq!(output["schemaVersion"],1);assert_eq!(output["failures"].as_array().unwrap().len(),0);
    let optimized=input.with_file_name("space ! café.optimized.png");common::check_png(&optimized,48,32,&samples);
    for field in ["input","output","format","inputBytes","outputBytes","score","elapsedMs","status","warnings"] {assert!(output["results"][0].get(field).is_some(),"{field}");}
    assert!(fs::metadata(&optimized).unwrap().len()<=fs::metadata(&input).unwrap().len());
    let destination=scratch.0.join("converted.webp");
    let converted=json(run(&["convert".as_ref(),input.as_os_str(),"-o".as_ref(),destination.as_os_str(),"--json".as_ref(),"--effort".as_ref(),"fast".as_ref()]));
    assert!(converted["results"][0]["score"].as_f64().unwrap()>=95.0);
    let compared=json(run(&["compare".as_ref(),input.as_os_str(),destination.as_os_str(),"--json".as_ref()]));assert!(compared["results"][0]["score"].as_f64().unwrap()>=95.0);assert_eq!(compared["results"][0]["status"],"compared");
    let identity=json(run(&["compare".as_ref(),input.as_os_str(),input.as_os_str(),"--json".as_ref()]));assert_eq!(identity["results"][0]["score"],100.0);
    let inspected=json(run(&["inspect".as_ref(),input.as_os_str(),"--json".as_ref()]));assert_eq!(inspected["results"][0]["image"]["width"],48);assert_eq!(inspected["results"][0]["output"],Value::Null);
    let mismatch=run(&["convert".as_ref(),input.as_os_str(),"-o".as_ref(),scratch.0.join("mismatch.jpg").as_os_str(),"--format".as_ref(),"webp".as_ref()]);assert_eq!(mismatch.status.code(),Some(2));
    let unchanged=fs::read(&input).unwrap();success(run(&["optimize".as_ref(),input.as_os_str(),"--lossless".as_ref(),"--in-place".as_ref(),"--quiet".as_ref()]));assert_eq!(img::still::StillImage::decode(&fs::read(&input).unwrap()).unwrap().samples(),samples);assert!(!unchanged.is_empty());
}
#[test]
fn explicit_resize_matches_new_reference_and_never_enlarges() {
    let scratch=common::Scratch::new("cli-resize");let input=scratch.0.join("source.png");common::write_png(&input,48,32);
    let output=scratch.0.join("small.webp");success(run(&["convert".as_ref(),input.as_os_str(),"-o".as_ref(),output.as_os_str(),"--max-dimension".as_ref(),"24".as_ref(),"--effort".as_ref(),"fast".as_ref()]));
    assert_eq!(img::still::StillImage::decode(&fs::read(output).unwrap()).unwrap().dimensions(),(24,16));
}
#[test]
fn compare_accepts_matching_display_dimensions_after_orientation() {
    let scratch=common::Scratch::new("compare-orientation");let reference=scratch.0.join("reference.png");let candidate=scratch.0.join("candidate.png");
    let mut info=png::Info::with_size(8,16);info.color_type=png::ColorType::Rgb;
    let mut exif=b"II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x01\0\0\0\0\0\0\0".to_vec();exif[18]=6;info.exif_metadata=Some(exif.into());
    png::Encoder::with_info(fs::File::create(&reference).unwrap(),info).unwrap().write_header().unwrap().write_image_data(&[128;8*16*3]).unwrap();
    let mut encoder=png::Encoder::new(fs::File::create(&candidate).unwrap(),16,8);encoder.set_color(png::ColorType::Rgb);encoder.write_header().unwrap().write_image_data(&[128;8*16*3]).unwrap();
    let report=json(run(&["compare".as_ref(),reference.as_os_str(),candidate.as_os_str(),"--json".as_ref()]));assert_eq!(report["results"][0]["score"],100.0);
}
#[test]
fn file_list_and_existing_positional_paths_are_literal() {
    let scratch=common::Scratch::new("literal-inputs");
    for (listed,other) in [("photo[1].png","photo1.png"),("photo*.png","photoX.png"),("photo?.png","photoY.png")] {
        let listed=scratch.0.join(listed);let other=scratch.0.join(other);
        common::write_png(&listed,32,32);common::write_png(&other,32,32);
        let before=fs::read(&other).unwrap();let list=scratch.0.join("selected.list");
        fs::write(&list,format!("{}\n",listed.file_name().unwrap().to_str().unwrap())).unwrap();
        success(run(&["optimize".as_ref(),"--file-list".as_ref(),list.as_os_str(),"--in-place".as_ref(),"--max-dimension".as_ref(),"8".as_ref(),"--score".as_ref(),"0".as_ref(),"--effort".as_ref(),"fast".as_ref()]));
        assert_eq!(img::still::StillImage::decode(&fs::read(&listed).unwrap()).unwrap().dimensions(),(8,8));
        assert_eq!(fs::read(&other).unwrap(),before);
        let report=json(run(&["inspect".as_ref(),listed.as_os_str(),"--json".as_ref()]));
        assert_eq!(report["results"][0]["input"],listed.to_str().unwrap());
    }
    common::write_png(&scratch.0.join("-"),8,8);fs::write(scratch.0.join("selected.list"),"-\n").unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_img")).current_dir(&scratch.0).args(["inspect","--file-list","selected.list","--json"]).stdin(Stdio::null()).output().unwrap();
    assert_eq!(json(output)["results"][0]["image"]["width"],8);
}

#[test]
fn in_place_conflicts_with_an_existing_directory_writer() {
    use std::os::fd::AsRawFd;
    let scratch=common::Scratch::new("in-place-ownership");let input=scratch.0.join("source.png");common::write_png(&input,32,32);
    let other=scratch.0.join("other.png");common::write_png(&other,32,32);
    let original=fs::read(&input).unwrap();let other_original=fs::read(&other).unwrap();let owner=fs::File::open(&scratch.0).unwrap();
    // SAFETY: owner is an open directory descriptor held for the duration of the test.
    assert_eq!(unsafe {libc::flock(owner.as_raw_fd(),libc::LOCK_EX|libc::LOCK_NB)},0);
    let command=["optimize".as_ref(),input.as_os_str(),"--in-place".as_ref(),"--max-dimension".as_ref(),"8".as_ref(),"--score".as_ref(),"0".as_ref(),"--effort".as_ref(),"fast".as_ref(),"--json".as_ref()];
    let output=run(&command);assert_eq!(output.status.code(),Some(3));
    let report:Value=serde_json::from_slice(&output.stdout).unwrap();assert_eq!(report["failures"][0]["kind"],"input.conflict");assert_eq!(fs::read(&input).unwrap(),original);
    let output=run(&["optimize".as_ref(),other.as_os_str(),"--in-place".as_ref(),"--lossless".as_ref(),"--json".as_ref()]);assert_eq!(output.status.code(),Some(3));
    let report:Value=serde_json::from_slice(&output.stdout).unwrap();assert_eq!(report["failures"][0]["kind"],"input.conflict");assert_eq!(fs::read(&other).unwrap(),other_original);
    // A program that another test is starting may still hold a copy of the descriptor, and a close would leave it the lock.
    // SAFETY: owner is still open.
    assert_eq!(unsafe {libc::flock(owner.as_raw_fd(),libc::LOCK_UN)},0);
    success(run(&command));assert_eq!(img::still::StillImage::decode(&fs::read(&input).unwrap()).unwrap().dimensions(),(8,8));
}

#[test]
fn replacement_owner_keeps_the_lock_across_commit_until_drop() {
    use img::{publication::{publish,Destination,ReplacementSource},still::{Effort,EncodingMode,Format,StillImage}};
    let scratch=common::Scratch::new("in-place-commit-lock");let input=scratch.0.join("source.png");common::write_png(&input,32,32);
    let owner=ReplacementSource::open(&input).unwrap();
    let replacement=StillImage::from_rgb8(16,16,common::pixels(16,16)).unwrap().encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap();
    let command=["optimize".as_ref(),input.as_os_str(),"--in-place".as_ref(),"--max-dimension".as_ref(),"8".as_ref(),"--score".as_ref(),"0".as_ref(),"--effort".as_ref(),"fast".as_ref(),"--json".as_ref()];
    assert_eq!(run(&command).status.code(),Some(3));
    publish(&replacement,Destination::Replace(&owner),None).unwrap();assert_eq!(fs::read(&input).unwrap(),replacement);
    assert_eq!(run(&command).status.code(),Some(3));assert_eq!(fs::read(&input).unwrap(),replacement);
    drop(owner);success(run(&command));assert_eq!(StillImage::decode(&fs::read(&input).unwrap()).unwrap().dimensions(),(8,8));
}

#[test]
fn parallel_in_place_batch_serializes_same_directory_jobs() {
    let scratch=common::Scratch::new("in-place-batch");
    for index in 0..8 {common::write_png(&scratch.0.join(format!("{index}.png")),32,32);}
    let report=json(run(&["optimize".as_ref(),scratch.0.as_os_str(),"--in-place".as_ref(),"--jobs".as_ref(),"8".as_ref(),"--max-dimension".as_ref(),"8".as_ref(),"--score".as_ref(),"0".as_ref(),"--effort".as_ref(),"fast".as_ref(),"--json".as_ref()]));
    assert_eq!(report["results"].as_array().unwrap().len(),8);
    for index in 0..8 {assert_eq!(img::still::StillImage::decode(&fs::read(scratch.0.join(format!("{index}.png"))).unwrap()).unwrap().dimensions(),(8,8));}
}
#[test]
fn traversal_auto_order_output_exclusion_and_collisions() {
    let scratch=common::Scratch::new("cli-batch");let root=scratch.0.join("images");fs::create_dir_all(root.join("nested")).unwrap();
    for name in ["a.png","b.png","nested/c.png"] {common::write_png(&root.join(name),24,16);}
    fs::write(root.join("ignored.txt"),b"unrelated").unwrap();let out=root.join("out");
    let report=json(run(&["optimize".as_ref(),root.as_os_str(),"--recursive".as_ref(),"--out-dir".as_ref(),out.as_os_str(),"--jobs".as_ref(),"8".as_ref(),"--format".as_ref(),"auto".as_ref(),"--effort".as_ref(),"fast".as_ref(),"--json".as_ref()]));
    let results=report["results"].as_array().unwrap();assert_eq!(results.len(),3);let paths:Vec<_>=results.iter().map(|r|r["input"].as_str().unwrap()).collect();assert!(paths[0].ends_with("a.png") && paths[1].ends_with("b.png") && paths[2].ends_with("nested/c.png"));
    assert!(results.iter().all(|r|r["output"].as_str().unwrap().contains(".png.optimized.")));
    let out2=root.join("out2");let duplicate=run(&["convert".as_ref(),root.join("a.png").as_os_str(),root.join("a.png").as_os_str(),"--out-dir".as_ref(),out2.as_os_str(),"--format".as_ref(),"png".as_ref(),"--lossless".as_ref()]);assert_eq!(duplicate.status.code(),Some(3));assert!(!out2.exists());
    let exists=run(&["convert".as_ref(),root.join("a.png").as_os_str(),"-o".as_ref(),root.join("b.png").as_os_str(),"--lossless".as_ref()]);assert_eq!(exists.status.code(),Some(4));
}
#[test]
fn alongside_batch_writes_beside_sources_and_skips_reruns() {
    let scratch=common::Scratch::new("cli-alongside");let root=scratch.0.join("images");fs::create_dir_all(root.join("nested")).unwrap();
    for name in ["a.png","nested/b.png"] {common::write_png(&root.join(name),24,16);}
    let source=fs::read(root.join("a.png")).unwrap();
    let report=json(run(&["convert".as_ref(),root.as_os_str(),"--recursive".as_ref(),"--alongside".as_ref(),"--format".as_ref(),"jpg".as_ref(),"--score".as_ref(),"0".as_ref(),"--effort".as_ref(),"fast".as_ref(),"--jobs".as_ref(),"4".as_ref(),"--json".as_ref()]));
    let results=report["results"].as_array().unwrap();assert_eq!(results.len(),2);assert!(results.iter().all(|r|r["status"]=="written"));
    assert!(root.join("a.converted.jpg").is_file() && root.join("nested/b.converted.jpg").is_file());
    assert_eq!(fs::read(root.join("a.png")).unwrap(),source,"alongside must not replace the source");
    let rerun=json(run(&["convert".as_ref(),root.as_os_str(),"--recursive".as_ref(),"--alongside".as_ref(),"--format".as_ref(),"jpg".as_ref(),"--score".as_ref(),"0".as_ref(),"--effort".as_ref(),"fast".as_ref(),"--json".as_ref()]));
    let results=rerun["results"].as_array().unwrap();assert_eq!(results.len(),2);assert!(results.iter().all(|r|r["status"]=="skipped"));
    assert!(!root.join("a.converted.converted.jpg").exists() && !root.join("nested/b.converted.converted.jpg").exists());
}
#[test]
fn alongside_reports_a_second_source_of_an_existing_destination_instead_of_skipping_it() {
    let scratch=common::Scratch::new("alongside-same-name");
    let command=["convert".as_ref(),scratch.0.as_os_str(),"--alongside".as_ref(),"--format".as_ref(),"webp".as_ref(),"--quality".as_ref(),"50".as_ref(),"--json".as_ref()];
    let photo=|name:&str,sample:u8| {
        let image=img::still::StillImage::from_rgb8(16,16,vec![sample;16*16*3]).unwrap();
        let format=if name.ends_with("png") {img::still::Format::Png} else {img::still::Format::Jpeg};
        fs::write(scratch.0.join(name),image.encode(format,img::still::EncodingMode::Quality(img::still::Quality::new(90.0).unwrap()),img::still::Effort::Fast).unwrap()).unwrap();
    };
    photo("a.jpg",10);
    assert_eq!(json(run(&command))["results"][0]["status"],"written");
    photo("b.jpg",10);photo("a.jpeg",200);
    let output=run(&command);assert_eq!(output.status.code(),Some(5));
    let report:Value=serde_json::from_slice(&output.stdout).unwrap();
    let failures:Vec<_>=report["failures"].as_array().unwrap().iter().map(|f|(f["input"].as_str().unwrap().rsplit('/').next().unwrap(),f["kind"].as_str().unwrap())).collect();
    assert_eq!(failures,[("a.jpeg","output.duplicate"),("a.jpg","output.duplicate")]);
    assert_eq!(report["results"][0]["status"],"written");
}

#[test]
fn streams_verify_before_binary_stdout_and_broken_pipe_is_output_failure() {
    let scratch=common::Scratch::new("cli-streams");let input=scratch.0.join("source.png");common::write_png(&input,24,16);let bytes=fs::read(&input).unwrap();
    let mut child=Command::new(env!("CARGO_BIN_EXE_img")).args(["convert","-","--format","webp","--lossless","-o","-","--quiet"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(&bytes).unwrap();let output=success(child.wait_with_output().unwrap());assert_eq!(img::still::Format::sniff(&output.stdout).unwrap(),img::still::Format::Webp);
    assert!(img::optimizer::samples_equal(&img::still::StillImage::decode(&bytes).unwrap(),&img::still::StillImage::decode(&output.stdout).unwrap()));
    // Close the read end before spawning: a small output may otherwise be
    // written successfully before the parent gets to drop ChildStdout.
    let (reader,writer)=std::io::pipe().unwrap();drop(reader);
    let mut child=Command::new(env!("CARGO_BIN_EXE_img")).arg("convert").arg(&input).args(["--format","webp","--lossless","-o","-","--quiet"]).stdout(Stdio::from(writer)).stderr(Stdio::null()).spawn().unwrap();assert_eq!(child.wait().unwrap().code(),Some(4));
}
#[test]
fn failures_are_complete_ordered_and_exit_categories_include_mixed_zero_success() {
    let scratch=common::Scratch::new("cli-exits");let input=scratch.0.join("source.png");common::write_png(&input,16,16);let invalid=scratch.0.join("invalid.svg");fs::write(&invalid,b"<svg/>").unwrap();let out=scratch.0.join("out");fs::create_dir(&out).unwrap();fs::write(out.join("source.converted.png"),b"owner").unwrap();
    let output=run(&["convert".as_ref(),input.as_os_str(),invalid.as_os_str(),"--out-dir".as_ref(),out.as_os_str(),"--format".as_ref(),"png".as_ref(),"--lossless".as_ref(),"--json".as_ref()]);assert_eq!(output.status.code(),Some(5));let report:Value=serde_json::from_slice(&output.stdout).unwrap();assert!(report["results"].as_array().unwrap().is_empty());let failures=report["failures"].as_array().unwrap();assert_eq!(failures.len(),2);assert_eq!(failures[0]["exitCode"],4);assert_eq!(failures[1]["exitCode"],3);assert_eq!(fs::read(out.join("source.converted.png")).unwrap(),b"owner");
    let output=run(&["convert".as_ref(),input.as_os_str(),invalid.as_os_str(),"--out-dir".as_ref(),scratch.0.join("new").as_os_str(),"--format".as_ref(),"png".as_ref(),"--lossless".as_ref(),"--json".as_ref()]);assert_eq!(output.status.code(),Some(5));let report:Value=serde_json::from_slice(&output.stdout).unwrap();assert_eq!(report["results"].as_array().unwrap().len(),1);assert_eq!(report["failures"].as_array().unwrap().len(),1);
}
#[test]
fn symlinks_hardlinks_and_non_utf8_json_preflight_do_not_publish() {
    use std::os::unix::{ffi::OsStringExt,fs::symlink};
    let scratch=common::Scratch::new("cli-native-paths");let input=scratch.0.join("source.png");common::write_png(&input,16,16);let alias=scratch.0.join("alias.png");fs::hard_link(&input,&alias).unwrap();let out=scratch.0.join("out");
    assert_eq!(run(&["optimize".as_ref(),input.as_os_str(),alias.as_os_str(),"--out-dir".as_ref(),out.as_os_str(),"--lossless".as_ref()]).status.code(),Some(3));assert!(!out.exists());
    let link=scratch.0.join("link.png");symlink(&input,&link).unwrap();assert_eq!(run(&["inspect".as_ref(),link.as_os_str()]).status.code(),Some(3));
    let name=std::ffi::OsString::from_vec(b"invalid-\xff.png".to_vec());let native=scratch.0.join(name);
    match fs::copy(&input,&native) {Ok(_)=>{},Err(e) if e.raw_os_error()==Some(libc::EILSEQ)=>return,Err(e)=>panic!("{e}")}
    let json_output=run(&["convert".as_ref(),input.as_os_str(),native.as_os_str(),"--out-dir".as_ref(),out.as_os_str(),"--format".as_ref(),"png".as_ref(),"--lossless".as_ref(),"--json".as_ref()]);assert_eq!(json_output.status.code(),Some(2));assert!(!out.exists());
    success(run(&["convert".as_ref(),native.as_os_str(),"--format".as_ref(),"png".as_ref(),"--lossless".as_ref(),"--quiet".as_ref()]));
}
#[test]
fn inspect_describes_high_depth_and_animation_without_pixel_processing() {
    let scratch=common::Scratch::new("inspect-headers");let deep=scratch.0.join("deep.png");
    let mut encoder=png::Encoder::new(fs::File::create(&deep).unwrap(),8,8);encoder.set_color(png::ColorType::Grayscale);encoder.set_depth(png::BitDepth::Sixteen);encoder.write_header().unwrap().write_image_data(&vec![80;128]).unwrap();
    let report=json(run(&["inspect".as_ref(),deep.as_os_str(),"--json".as_ref()]));assert_eq!(report["results"][0]["image"]["bitDepth"],16);
    assert_eq!(run(&["compare".as_ref(),deep.as_os_str(),deep.as_os_str()]).status.code(),Some(3));
    let animated=scratch.0.join("animated.png");let mut encoder=png::Encoder::new(fs::File::create(&animated).unwrap(),8,8);encoder.set_color(png::ColorType::Rgb);encoder.set_animated(2,0).unwrap();let mut writer=encoder.write_header().unwrap();writer.write_image_data(&[80;192]).unwrap();writer.write_image_data(&[90;192]).unwrap();drop(writer);
    let report=json(run(&["inspect".as_ref(),animated.as_os_str(),"--json".as_ref()]));assert_eq!(report["results"][0]["image"]["animation"],true);
    assert_eq!(run(&["optimize".as_ref(),animated.as_os_str(),"--lossless".as_ref()]).status.code(),Some(3));assert!(!animated.with_file_name("animated.optimized.png").exists());
    let input=scratch.0.join("normal.png");common::write_png(&input,16,16);let output=success(run(&["compare".as_ref(),input.as_os_str(),input.as_os_str()]));assert_eq!(std::str::from_utf8(&output.stdout).unwrap().trim().parse::<f64>().unwrap(),100.0);
}

#[cfg(target_os="macos")]
#[test]
fn equivalent_case_and_unicode_destinations_fail_before_any_publication() {
    let scratch=common::Scratch::new("native-collisions");let probe=scratch.0.join("probe");fs::write(&probe,b"probe").unwrap();if !scratch.0.join("PROBE").exists() {return;}
    for (index,(a,b)) in [("foo.jpg","FOO.png"),("café.jpg","cafe\u{301}.png")].into_iter().enumerate() {
        let first=scratch.0.join(a);let second=scratch.0.join(b);common::write_png(&first,16,16);common::write_png(&second,16,16);
        let out=scratch.0.join(format!("out-{index}"));let output=run(&["convert".as_ref(),first.as_os_str(),second.as_os_str(),"--out-dir".as_ref(),out.as_os_str(),"--format".as_ref(),"png".as_ref(),"--lossless".as_ref(),"--json".as_ref()]);
        assert_eq!(output.status.code(),Some(4),"{}",String::from_utf8_lossy(&output.stdout));assert!(!out.exists(),"colliding outputs must all fail during preflight");
    }
}

#[test]
fn diagnostics_that_nobody_reads_change_neither_the_work_nor_the_report() {
    let scratch=common::Scratch::new("unread-diagnostics");
    for name in ["a.png","b.png"] {common::write_png(&scratch.0.join(name),32,32);}
    fs::write(scratch.0.join("broken.png"),b"no image").unwrap();
    let mut child=Command::new(env!("CARGO_BIN_EXE_img")).arg("optimize").arg(&scratch.0)
        .args(["--in-place","--max-dimension","8","--score","0","--effort","fast","--verbose","--json"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    drop(child.stderr.take());
    let output=child.wait_with_output().unwrap();assert_eq!(output.status.code(),Some(5));
    let report:Value=serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!((report["results"].as_array().unwrap().len(),report["failures"].as_array().unwrap().len()),(2,1),"{report}");
    for name in ["a.png","b.png"] {assert_eq!(img::still::StillImage::decode(&fs::read(scratch.0.join(name)).unwrap()).unwrap().dimensions(),(8,8));}
}

#[test]
fn quiet_suppresses_diagnostics_but_keeps_comparison_data() {
    let scratch=common::Scratch::new("quiet-data");let input=scratch.0.join("source.png");common::write_png(&input,16,16);
    let output=success(run(&["compare".as_ref(),input.as_os_str(),input.as_os_str(),"--quiet".as_ref()]));assert_eq!(std::str::from_utf8(&output.stdout).unwrap().trim().parse::<f64>().unwrap(),100.0);assert!(output.stderr.is_empty());
}
#[cfg(target_os="macos")]
#[test]
fn case_variant_output_subtree_is_excluded_from_traversal() {
    let scratch=common::Scratch::new("output-subtree");let input=scratch.0.join("input");let out=input.join("out");fs::create_dir_all(&out).unwrap();if !input.join("OUT").exists() {return;}
    common::write_png(&input.join("source.png"),16,16);common::write_png(&out.join("previous.png"),16,16);
    let output=json(run(&["convert".as_ref(),input.as_os_str(),"--out-dir".as_ref(),input.join("OUT").as_os_str(),"--recursive".as_ref(),"--lossless".as_ref(),"--format".as_ref(),"png".as_ref(),"--json".as_ref()]));assert_eq!(output["results"].as_array().unwrap().len(),1);assert!(!out.join("out").exists());
}
