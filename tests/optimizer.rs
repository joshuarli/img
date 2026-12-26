mod common;
use img::{optimizer::{self, Fidelity, FormatSelection, MetadataPolicy, Operation, Request}, perceptual::ScoreTarget, still::{Effort, EncodingMode, ErrorKind, Format, Quality, SampleLayout, StillImage}};
fn source() -> Vec<u8> { StillImage::from_rgb8(48,32,common::pixels(48,32)).unwrap().encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap() }
#[test]
fn global_budget_smallest_evaluated_winner_and_repeatability() {
    let bytes=source();
    let request=Request { operation:Operation::Optimize(FormatSelection::Auto),fidelity:Fidelity::Score(ScoreTarget::new(70.0).unwrap()),effort:Effort::Fast,..Request::default() };
    let a=optimizer::process(&bytes,request).unwrap(); let b=optimizer::process(&bytes,request).unwrap();
    assert_eq!(a.bytes,b.bytes); assert_eq!(a.format,b.format);
    assert_eq!(a.evaluations.len(),10);
    for format in [Format::Jpeg,Format::Png,Format::Webp,Format::Avif] { assert!(a.evaluations.iter().any(|e|e.format==format)); }
    assert!(a.bytes.len()<=bytes.len());
    let smallest=a.evaluations.iter().filter(|e|e.failure.is_none()).filter_map(|e|e.bytes).chain([bytes.len()]).min().unwrap();
    assert_eq!(a.bytes.len(),smallest);
    assert_eq!(a.evaluations.iter().filter(|e|e.format==Format::Png && e.quality.is_none()).count(),1);
}
#[test]
fn search_finishes_coarse_grid_before_refining_and_does_not_assume_monotonicity() {
    let bytes=StillImage::from_rgb8(48,32,(0..32u8).flat_map(|y|(0..48u8).flat_map(move|x|[x*4,y*6,100])).collect()).unwrap().encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap();
    let result=optimizer::process(&bytes,Request { operation:Operation::Convert(Format::Webp),fidelity:Fidelity::Score(ScoreTarget::new(40.0).unwrap()),effort:Effort::Balanced,..Request::default() }).unwrap();
    assert_eq!(result.evaluations.len(),24);
    assert_eq!(result.evaluations[..6].iter().map(|e|e.quality.unwrap()).collect::<Vec<_>>(),[95.0,50.0,0.0,100.0,75.0,25.0]);
    assert_eq!(result.evaluations[6].quality,None);
    assert_eq!(result.bytes.len(),result.evaluations.iter().filter(|e|e.failure.is_none()).map(|e|e.bytes.unwrap()).min().unwrap());
    let impossible=optimizer::process(&bytes,Request { operation:Operation::Convert(Format::Jpeg),fidelity:Fidelity::Score(ScoreTarget::new(100.0).unwrap()),effort:Effort::Fast,..Request::default() });
    assert!(impossible.is_err());
}
#[test]
fn strict_lossless_preserves_hidden_rgb_depth_and_jpeg_identity() {
    let image=StillImage::from_samples(16,16,SampleLayout::Rgba8,[80,90,100,0].repeat(256)).unwrap();
    let bytes=image.encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap();
    let output=optimizer::process(&bytes,Request { operation:Operation::Convert(Format::Webp),fidelity:Fidelity::Lossless,..Request::default() }).unwrap();
    assert!(optimizer::samples_equal(&image,&StillImage::decode(&output.bytes).unwrap()));
    let deep=StillImage::from_samples(16,16,SampleLayout::Gray16,(0..256u16).flat_map(|v|(v*251).to_ne_bytes()).collect()).unwrap();
    let deep_bytes=deep.encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap();
    let output=optimizer::process(&deep_bytes,Request { operation:Operation::Convert(Format::Png),fidelity:Fidelity::Lossless,..Request::default() }).unwrap();
    assert!(optimizer::samples_equal(&deep,&StillImage::decode(&output.bytes).unwrap()));
    let jpeg=StillImage::from_rgb8(48,32,common::pixels(48,32)).unwrap().encode(Format::Jpeg,EncodingMode::Quality(Quality::new(80.0).unwrap()),Effort::Fast).unwrap();
    let output=optimizer::process(&jpeg,Request { fidelity:Fidelity::Lossless,..Request::default() }).unwrap();
    assert!(output.unchanged); assert!(output.evaluations.is_empty()); assert_eq!(output.bytes,jpeg); assert_eq!(output.score,None);
    assert!(optimizer::process(&bytes,Request { operation:Operation::Convert(Format::Jpeg),fidelity:Fidelity::Lossless,..Request::default() }).is_err());
}
#[test]
fn original_fallback_is_explicit_and_cannot_bypass_stripping() {
    let bytes=source();
    let request=Request { fidelity:Fidelity::Score(ScoreTarget::new(100.0).unwrap()),effort:Effort::Fast,..Request::default() };
    let output=optimizer::process(&bytes,request).unwrap();
    assert!(output.bytes.len()<=bytes.len()); if output.unchanged { assert_eq!(output.bytes,bytes); }
    let mut tagged=bytes.clone(); let data=vec![b'x';200];
    let mut chunk=(data.len() as u32).to_be_bytes().to_vec();chunk.extend_from_slice(b"tEXt");chunk.extend_from_slice(&data);
    let crc=crc32fast::hash(&chunk[4..]);chunk.extend_from_slice(&crc.to_be_bytes());tagged.splice(33..33,chunk);
    let stripped=optimizer::process(&tagged,Request {metadata:MetadataPolicy::Strip,..request}).unwrap();
    assert!(!stripped.unchanged); assert!(stripped.bytes.len()<tagged.len()); assert!(!stripped.bytes.windows(4).any(|p|p==b"tEXt"));
    let scratch=common::Scratch::new("optimizer-publication");let path=scratch.0.join("existing.png");std::fs::write(&path,b"owner bytes").unwrap();
    assert!(img::publication::publish(&stripped.bytes,img::publication::Destination::New(&path),None).is_err());
    assert_eq!(std::fs::read(path).unwrap(),b"owner bytes");
}
#[test]
fn no_op_resize_keeps_the_original_eligible() {
    let mut bytes=Vec::new();let mut encoder=png::Encoder::new(&mut bytes,1,1);
    encoder.set_color(png::ColorType::Grayscale);encoder.write_header().unwrap().write_image_data(&[128]).unwrap();
    let request=Request {fidelity:Fidelity::Score(ScoreTarget::new(100.0).unwrap()),effort:Effort::Fast,max_dimension:std::num::NonZeroU32::new(10),..Request::default()};
    let result=optimizer::process(&bytes,request).unwrap();assert!(result.unchanged);assert_eq!(result.bytes,bytes);
    let large=source();let resized=optimizer::process(&large,Request {fidelity:Fidelity::Score(ScoreTarget::new(0.0).unwrap()),max_dimension:std::num::NonZeroU32::new(8),..request}).unwrap();
    assert!(!resized.unchanged);assert_eq!(StillImage::decode(&resized.bytes).unwrap().dimensions(),(8,5));
}
#[test]
fn direct_quality_converts_even_when_larger_and_cancellation_prevents_work() {
    let bytes=source();
    let result=optimizer::process(&bytes,Request {operation:Operation::Convert(Format::Webp),fidelity:Fidelity::Quality(Quality::new(100.0).unwrap()),..Request::default()}).unwrap();
    assert_eq!(result.format,Format::Webp); assert_eq!(result.evaluations.len(),1); assert!(!result.unchanged);
    assert!(optimizer::process_cancellable(&bytes,Request::default(),&{ let c=img::cancellation::Cancellation::default(); c.cancel(); c }).is_err());
}

#[test]
fn jpeg_identity_cannot_bypass_stripping_private_app_zero_data() {
    let image=StillImage::from_rgb8(24,16,common::pixels(24,16)).unwrap();let jpeg=image.encode(Format::Jpeg,EncodingMode::Quality(Quality::new(80.0).unwrap()),Effort::Fast).unwrap();
    for payload in [b"PRIVATE\0owner secret".to_vec(),[b"JFIF\0\x01\x02\0\0\x01\0\x01\0\0".as_slice(),b"owner secret"].concat()] {
        let mut tagged=jpeg[..2].to_vec();tagged.extend_from_slice(&[255,224]);tagged.extend_from_slice(&((payload.len()+2) as u16).to_be_bytes());tagged.extend_from_slice(&payload);tagged.extend_from_slice(&jpeg[2..]);
        let result=optimizer::process(&tagged,Request {fidelity:Fidelity::Lossless,metadata:MetadataPolicy::Strip,..Request::default()});
        assert!(result.is_err(),"original JPEG bytes contain private APP0 data and cannot satisfy strip");
    }
}

#[test]
fn jpeg_strip_cannot_copy_late_segments_or_trailing_payloads() {
    let image=StillImage::from_rgb8(24,16,common::pixels(24,16)).unwrap();let jpeg=image.encode(Format::Jpeg,EncodingMode::Quality(Quality::new(80.0).unwrap()),Effort::Fast).unwrap();
    let payload=b"private owner metadata";
    let mut late=jpeg[..jpeg.len()-2].to_vec();late.extend_from_slice(&[255,254]);late.extend_from_slice(&((payload.len()+2) as u16).to_be_bytes());late.extend_from_slice(payload);late.extend_from_slice(&[255,217]);
    let mut trailing=jpeg.clone();trailing.extend_from_slice(payload);
    StillImage::decode(&late).unwrap();
    for bytes in [late,trailing] {
        assert!(optimizer::process(&bytes,Request {fidelity:Fidelity::Lossless,metadata:MetadataPolicy::Strip,..Request::default()}).is_err(),"private data after scan start cannot survive strip fallback");
    }
}

#[test]
fn direct_quality_is_refused_for_a_lossless_only_png_representation() {
    let gray=StillImage::from_samples(16,16,SampleLayout::Gray8,vec![80;256]).unwrap().encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap();
    assert!(optimizer::process(&gray,Request {fidelity:Fidelity::Quality(Quality::new(80.0).unwrap()),..Request::default()}).is_err());
}


#[test]
fn webp_source_lossy_quality_matches_the_direct_yuv_reference_path() {
    use sha2::Digest;
    let image=StillImage::decode(include_bytes!("files/generated/rgb.png")).unwrap();
    let source=image.encode(Format::Webp,EncodingMode::Quality(Quality::new(75.0).unwrap()),Effort::Fast).unwrap();
    let result=optimizer::process(&source,Request { operation:Operation::Convert(Format::Webp),fidelity:Fidelity::Quality(Quality::new(75.0).unwrap()),effort:Effort::Fast,..Request::default() }).unwrap();
    assert_eq!(result.bytes.len(),13796);
    assert_eq!(sha2::Sha256::digest(&result.bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>(), "0ef479d32a1032d484819b09fad072680539858b7418004e4cb53ebc2d5ca24c");
}



#[test]
fn alpha_webp_source_lossy_quality_matches_the_direct_yuv_reference_path() {
    use sha2::Digest;
    let image=StillImage::decode(include_bytes!("../benchmarks/corpus/generated/transparent.png")).unwrap();
    let source=image.encode(Format::Webp,EncodingMode::Quality(Quality::new(75.0).unwrap()),Effort::Fast).unwrap();
    let result=optimizer::process(&source,Request { operation:Operation::Convert(Format::Webp),fidelity:Fidelity::Quality(Quality::new(75.0).unwrap()),effort:Effort::Fast,..Request::default() }).unwrap();
    assert_eq!(result.bytes.len(),330);
    assert_eq!(sha2::Sha256::digest(&result.bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>(), "2689ff3579810a16f08f5c495a4dbe495340084a609603f66db13436259a103a");
}

#[test]
fn truncated_webp_source_remains_an_input_decode_error() {
    let image=StillImage::decode(include_bytes!("files/generated/rgb.png")).unwrap();
    let source=image.encode(Format::Webp,EncodingMode::Quality(Quality::new(75.0).unwrap()),Effort::Fast).unwrap();
    let error=match optimizer::process(&source[..40],Request { operation:Operation::Convert(Format::Webp),fidelity:Fidelity::Quality(Quality::new(75.0).unwrap()),effort:Effort::Fast,..Request::default() }) { Err(error) => error, Ok(_) => panic!("truncated WebP source unexpectedly encoded") };
    assert_eq!(error.kind(),ErrorKind::Invalid);
}

#[test]
fn lossless_cross_format_cannot_discard_hdr_color_signaling() {
    let image=StillImage::from_rgb8(16,16,common::pixels(16,16)).unwrap();let mut bytes=image.encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap();
    let mut chunk=4u32.to_be_bytes().to_vec();chunk.extend_from_slice(b"cICP");chunk.extend_from_slice(&[9,16,0,1]);let crc=crc32fast::hash(&chunk[4..]);chunk.extend_from_slice(&crc.to_be_bytes());bytes.splice(33..33,chunk);
    assert!(optimizer::process(&bytes,Request {operation:Operation::Convert(Format::Webp),fidelity:Fidelity::Lossless,..Request::default()}).is_err(),"destination has no representation of the source HDR transfer");
}

#[test]
fn score_search_defers_exact_candidates_behind_the_quality_grid_when_budget_allows() {
    let bytes=source();
    let auto=optimizer::process(&bytes,Request { operation:Operation::Optimize(FormatSelection::Auto),fidelity:Fidelity::Score(ScoreTarget::new(70.0).unwrap()),effort:Effort::Fast,..Request::default() }).unwrap();
    assert_eq!(auto.evaluations[0].format,Format::Png); assert_eq!(auto.evaluations[0].quality,None);
    assert_eq!(auto.evaluations[1].format,Format::Webp); assert_eq!(auto.evaluations[1].quality,None);
    assert_eq!(auto.evaluations[2..6].iter().map(|e|(format!("{:?}",e.format),e.quality.unwrap())).collect::<Vec<_>>(),[("Jpeg".to_string(),95.0),("Png".to_string(),95.0),("Webp".to_string(),95.0),("Avif".to_string(),95.0)]);
    let webp=optimizer::process(&bytes,Request { operation:Operation::Convert(Format::Webp),fidelity:Fidelity::Score(ScoreTarget::new(70.0).unwrap()),effort:Effort::Fast,..Request::default() }).unwrap();
    assert_eq!(webp.evaluations.last().unwrap().quality,None);
    assert!(webp.evaluations.iter().all(|e|e.format==Format::Webp));
}

#[test]
fn score_search_selects_the_deep_lossless_candidate_when_lossy_cannot_qualify() {
    let mut state=0x9e3779b9u32;
    let samples=(0..64*64*3).map(|_|{state=state.wrapping_mul(1664525).wrapping_add(1013904223);(state>>24)as u8}).collect();
    let image=StillImage::from_rgb8(64,64,samples).unwrap();
    let bytes=image.encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap();
    let result=optimizer::process(&bytes,Request { operation:Operation::Convert(Format::Webp),fidelity:Fidelity::Score(ScoreTarget::new(100.0).unwrap()),effort:Effort::Fast,..Request::default() }).unwrap();
    assert_eq!(result.format,Format::Webp); assert!(!result.unchanged);
    let winner=result.evaluations.iter().find(|e|e.bytes==Some(result.bytes.len()) && e.failure.is_none()).unwrap();
    assert_eq!(winner.format,Format::Webp); assert_eq!(winner.quality,None);
    assert!(result.evaluations.iter().filter(|e|e.quality.is_some()).all(|e|e.failure.is_some()));
    assert_eq!(result.evaluations.iter().filter(|e|e.quality.is_none()).count(),1);
}
#[test]
fn fast_jpeg_score_search_publishes_a_progressive_repack_of_the_sequential_winner() {
    let bytes=StillImage::from_rgb8(256,192,common::pixels(256,192)).unwrap().encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap();
    let result=optimizer::process(&bytes,Request { operation:Operation::Convert(Format::Jpeg),fidelity:Fidelity::Score(ScoreTarget::new(85.0).unwrap()),effort:Effort::Fast,..Request::default() }).unwrap();
    let last=result.evaluations.last().unwrap();
    let sequential=result.evaluations[..result.evaluations.len()-1].iter().filter(|e|e.failure.is_none()).min_by_key(|e|e.bytes).unwrap();
    assert_eq!((last.quality,last.sampling,last.score),(sequential.quality,sequential.sampling,sequential.score));
    assert!(last.bytes<sequential.bytes);
    assert!(result.bytes.windows(2).any(|pair|pair==[0xff,0xc2]));
    assert_eq!(result.bytes.len(),last.bytes.unwrap());
}
#[test]
fn quantized_score_searches_stop_once_adjacent_controls_straddle_the_target() {
    let photo=StillImage::from_rgb8(64,48,common::pixels(64,48)).unwrap();
    let gradient=StillImage::from_rgb8(96,64,(0..64u32).flat_map(|y|(0..96u32).flat_map(move|x|[(x*8/3) as u8,(y*4) as u8,((x+y)*3/2) as u8])).collect()).unwrap();
    for (format,source,target) in [(Format::Avif,photo,80.0),(Format::Png,gradient,55.0)] {
        let bytes=source.encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap();
        let result=optimizer::process(&bytes,Request { operation:Operation::Convert(format),fidelity:Fidelity::Score(ScoreTarget::new(target).unwrap()),effort:Effort::Balanced,..Request::default() }).unwrap();
        assert!(result.evaluations.len()<24, "{format:?}");
        let encode=|q:f32|source.encode(format,EncodingMode::Quality(Quality::new(q).unwrap()),Effort::Balanced).unwrap();
        let lossy=|e:&&optimizer::Evaluation|e.quality.is_some();
        let winner=result.evaluations.iter().filter(lossy).filter(|e|e.failure.is_none()).min_by_key(|e|e.bytes).unwrap().quality.unwrap();
        if format==Format::Avif { assert_eq!(result.bytes,encode(winner)); }
        let below=result.evaluations.iter().filter(lossy).filter(|e|e.failure.is_some()).filter_map(|e|e.quality).filter(|&q|q<winner).max_by(f32::total_cmp).unwrap();
        assert!(!result.evaluations.iter().filter_map(|e|e.quality).any(|q|below<q && q<winner), "{format:?}");
        let between=encode((below+winner)*0.5);
        assert!(between==encode(winner) || between==encode(below), "{format:?} left an unexplored control between {below} and {winner}");
    }
}
#[test]
fn direct_quality_does_not_score_candidates() {
    let bytes=source();
    let result=optimizer::process(&bytes,Request { operation:Operation::Convert(Format::Jpeg),fidelity:Fidelity::Quality(Quality::new(80.0).unwrap()),..Request::default() }).unwrap();
    assert_eq!(result.score,None);
    assert!(result.evaluations.iter().all(|e|e.score.is_none() && e.failure.is_none()));
}
#[test]
fn sample_equality_expands_layouts_and_alpha_without_changing_meaning() {
    let gray=StillImage::from_samples(3,1,SampleLayout::Gray8,vec![10,20,30]).unwrap();
    let rgb=StillImage::from_rgb8(3,1,vec![10,10,10,20,20,20,30,30,30]).unwrap();
    let rgba=StillImage::from_samples(3,1,SampleLayout::Rgba8,vec![10,10,10,255,20,20,20,255,30,30,30,255]).unwrap();
    let translucent=StillImage::from_samples(3,1,SampleLayout::Rgba8,vec![10,10,10,255,20,20,20,254,30,30,30,255]).unwrap();
    assert!(optimizer::samples_equal(&gray,&rgb) && optimizer::samples_equal(&rgb,&rgba) && optimizer::samples_equal(&gray,&rgba));
    assert!(optimizer::samples_equal(&rgba, &rgb));
    assert!(!optimizer::samples_equal(&translucent, &rgb));
    assert!(!optimizer::samples_equal(&rgb, &translucent));
    let different = StillImage::from_rgb8(3,1,vec![10,10,10,20,20,21,30,30,30]).unwrap();
    assert!(!optimizer::samples_equal(&rgba, &different));
    assert!(!optimizer::samples_equal(&different, &rgba));
    assert!(!optimizer::samples_equal(&rgba,&translucent));
    assert!(!optimizer::samples_equal(&rgb, &different));
    let jpeg=|image:&StillImage|optimizer::process(&image.encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap(),Request { operation:Operation::Convert(Format::Jpeg),fidelity:Fidelity::Quality(Quality::new(90.0).unwrap()),..Request::default() });
    assert!(jpeg(&rgba).is_ok());
    assert!(jpeg(&translucent).is_err());
}

#[test]
fn fast_progressive_repack_reports_the_score_of_its_own_bytes() {
    let source = StillImage::from_rgb8(512, 384, common::pixels(512, 384)).unwrap().encode(Format::Png, EncodingMode::Lossless, Effort::Fast).unwrap();
    let request = Request { operation: Operation::Convert(Format::Jpeg), fidelity: Fidelity::Score(ScoreTarget::new(85.0).unwrap()), effort: Effort::Fast, ..Request::default() };
    let outcome = optimizer::process(&source, request).unwrap();
    let progressive = outcome.bytes.windows(2).any(|m| m == [0xff, 0xc2]);
    assert!(progressive, "fast scored JPEG ends with a progressive repack");
    let repack = outcome.evaluations.last().unwrap();
    assert_eq!(repack.bytes, Some(outcome.bytes.len()));
    let measured = img::perceptual::compare(&source, &outcome.bytes).unwrap();
    assert_eq!(outcome.score.unwrap().to_bits(), measured.to_bits());
    assert_eq!(repack.score.unwrap().to_bits(), measured.to_bits());
}

#[test]
fn a_fast_search_asks_a_cheap_encode_before_it_tries_lossless_webp() {
    let request=Request { operation:Operation::Convert(Format::Webp),fidelity:Fidelity::Score(ScoreTarget::new(0.0).unwrap()),effort:Effort::Fast,..Request::default() };
    // Grain on a gradient: lossy keeps the score, and lossless is too large to be worth a full try.
    let grain=|channels: u32| (0..64*64*channels).map(|i| (i/channels%64*2+(i.wrapping_mul(i).wrapping_mul(2_654_435_761)>>28)) as u8).collect();
    for (layout,channels) in [(SampleLayout::Rgb8,3),(SampleLayout::Rgba8,4)] {
        let samples=grain(channels);
        let source=StillImage::from_samples(64,64,layout,samples).unwrap().encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap();
        let outcome=optimizer::process(&source,request).unwrap();
        let lossless=outcome.evaluations.iter().find(|e| e.quality.is_none()).unwrap();
        assert!(lossless.probe_ms.is_some() && lossless.bytes.is_some(),"{layout:?} {lossless:?}");
    }
}

#[test]
fn a_reencoded_jpeg_names_the_information_it_loses() {
    let jpeg=StillImage::from_rgb8(64,64,common::pixels(64,64)).unwrap().encode(Format::Jpeg,EncodingMode::Quality(Quality::new(98.0).unwrap()),Effort::Fast).unwrap();
    let segment=|marker: u8,payload: &[u8]| [&[0xff,marker][..],&(payload.len() as u16+2).to_be_bytes(),payload].concat();
    let source=[&jpeg[..2],&segment(0xfe,b"grandma, 1962"),&segment(0xed,b"Photoshop 3.0\x008BIM\x04\x04"),
        &segment(0xe1,b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta/>"),&segment(0xe1,&[&b"http://ns.adobe.com/xmp/extension/\0"[..],&[b'0'; 32],&4u32.to_be_bytes(),&0u32.to_be_bytes(),b"more"].concat()),
        &segment(0xe4,b"vendor"),&segment(0xe4,b"vendor"),&segment(0xee,b"Adobe\0d\0\0\0\0\x01"),&jpeg[2..]].concat();
    let lost=["APP4 segment","IPTC and Photoshop data","comment","extended XMP"].map(|name| format!("metadata loss: JPEG {name}"));
    let request=Request { fidelity:Fidelity::Score(ScoreTarget::new(30.0).unwrap()),effort:Effort::Fast,..Request::default() };
    let outcome=optimizer::process(&source,request).unwrap();
    assert!(!outcome.unchanged);assert_eq!(outcome.warnings,lost);
    let outcome=optimizer::process(&source,Request { max_dimension:std::num::NonZeroU32::new(32),operation:Operation::Convert(Format::Webp),..request }).unwrap();
    assert_eq!(outcome.warnings,lost);
    assert!(optimizer::process(&source,Request { metadata:MetadataPolicy::Strip,..request }).unwrap().warnings.is_empty());
    let outcome=optimizer::process(&source,Request { fidelity:Fidelity::Lossless,..request }).unwrap();
    assert!(outcome.unchanged && outcome.warnings.is_empty());
    assert!(optimizer::process(&jpeg,request).unwrap().warnings.is_empty());
}

fn png_chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut chunk = (data.len() as u32).to_be_bytes().to_vec();
    chunk.extend_from_slice(kind); chunk.extend_from_slice(data);
    let crc = crc32fast::hash(&chunk[4..]); chunk.extend_from_slice(&crc.to_be_bytes());
    chunk
}

/// A WebP in the extended layout, with the frame chunk of `simple`.
fn extended_webp(simple: &[u8], (width, height): (u32, u32), flags: u8, metadata: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let chunk = |kind: &[u8; 4], data: &[u8]| [kind.as_slice(), &(data.len() as u32).to_le_bytes(), data, &[0][..data.len() % 2]].concat();
    let header = [&[flags, 0, 0, 0], &(width - 1).to_le_bytes()[..3], &(height - 1).to_le_bytes()[..3]].concat();
    let body = [b"WEBP".to_vec(), chunk(b"VP8X", &header), simple[12..].to_vec(), metadata.iter().flat_map(|(kind, data)| chunk(kind, data)).collect()].concat();
    [b"RIFF".as_slice(), &(body.len() as u32).to_le_bytes(), &body].concat()
}

/// Several programs copy the start of JPEG's EXIF segment into other formats, where nothing else looks for it.
#[test]
fn exif_with_the_prefix_of_a_jpeg_segment_reaches_every_format_without_it() {
    let tiff = b"II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x01\0\0\0\0\0\0\0";
    let prefixed = [b"Exif\0\0".as_slice(), tiff].concat();
    let image = StillImage::from_rgb8(48, 32, common::pixels(48, 32)).unwrap();
    let quality = Fidelity::Quality(Quality::new(80.0).unwrap());
    let encode = |format, mode| image.encode(format, mode, Effort::Fast).unwrap();
    let png = encode(Format::Png, EncodingMode::Lossless);
    // libavif skips the prefix by its offset, which is six here. Other writers store zero.
    let mut avif = libavif_sys::encode(48, 32, &common::pixels(48, 32), 8, 80, 1, Some(&prefixed)).unwrap();
    let offset = avif.windows(10).position(|part| part == b"\0\0\0\x06Exif\0\0").unwrap();
    avif[offset + 3] = 0;
    for source in [
        [&png[..33], &png_chunk(b"eXIf", &prefixed), &png[33..]].concat(),
        extended_webp(&encode(Format::Webp, EncodingMode::Lossless), (48, 32), 8, &[(b"EXIF", &prefixed)]),
        avif,
    ] {
        let from = Format::sniff(&source).unwrap();
        for format in [Format::Jpeg, Format::Png, Format::Webp, Format::Avif] {
            if from == format && format == Format::Png { continue; }
            let fidelity = if format == Format::Png { Fidelity::Lossless } else { quality };
            let output = optimizer::process(&source, Request { operation: Operation::Convert(format), fidelity, effort: Effort::Fast, ..Request::default() })
                .unwrap_or_else(|error| panic!("{from:?} to {format:?}: {error}"));
            assert!(output.bytes.windows(tiff.len()).any(|part| part == tiff), "{from:?} to {format:?}");
            assert_eq!(output.bytes.windows(prefixed.len()).any(|part| part == prefixed), format == Format::Jpeg, "{from:?} to {format:?}");
        }
    }
}

/// Windows, Photoshop and ImageMagick write gAMA and cHRM into nearly every PNG. Next to sRGB, or when they only state
/// sRGB's primaries, they say nothing that another format would lose.
#[test]
fn redundant_png_color_chunks_do_not_keep_an_image_from_other_formats() {
    let image = StillImage::from_rgb8(48, 32, common::pixels(48, 32)).unwrap();
    let png = image.encode(Format::Png, EncodingMode::Lossless, Effort::Fast).unwrap();
    let primaries = |values: [u32; 8]| png_chunk(b"cHRM", &values.map(u32::to_be_bytes).concat());
    let srgb = primaries([31270, 32900, 64000, 33000, 30000, 60000, 15000, 6000]);
    let wide = primaries([31270, 32900, 68000, 32000, 26500, 69000, 15000, 6000]);
    let gamma = png_chunk(b"gAMA", &45455u32.to_be_bytes());
    let (declared, cicp) = (png_chunk(b"sRGB", &[0]), png_chunk(b"cICP", &[1, 13, 0, 1]));
    let request = Request { effort: Effort::Fast, ..Request::default() };
    let with = |chunks: &[&Vec<u8>]| [&png[..33], &chunks.iter().flat_map(|chunk| chunk.iter().copied()).collect::<Vec<_>>(), &png[33..]].concat();
    for chunks in [vec![&srgb], vec![&declared, &gamma], vec![&declared, &gamma, &srgb], vec![&gamma, &wide, &declared], vec![&cicp, &gamma, &srgb]] {
        let source = with(&chunks);
        for (format, fidelity) in [(Format::Webp, Fidelity::Lossless), (Format::Jpeg, request.fidelity), (Format::Webp, request.fidelity), (Format::Avif, request.fidelity)] {
            let output = optimizer::process(&source, Request { operation: Operation::Convert(format), fidelity, ..request }).unwrap();
            assert_eq!(output.format, format);
            if matches!(fidelity, Fidelity::Lossless) { assert_eq!(StillImage::decode(&output.bytes).unwrap().samples(), image.samples()); }
        }
    }
    // Without a stronger signal they are the only word on what the samples mean.
    for chunks in [vec![&gamma], vec![&wide], vec![&gamma, &srgb]] {
        for fidelity in [Fidelity::Lossless, Fidelity::Quality(Quality::new(80.0).unwrap())] {
            let error = optimizer::process(&with(&chunks), Request { operation: Operation::Convert(Format::Webp), fidelity, ..request }).err().unwrap();
            assert!(error.to_string().contains("color signaling"), "{error}");
        }
    }
}
