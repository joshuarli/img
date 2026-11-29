use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::{env, fs};
use webpkit::{Dimensions, Effort, Encoder, ImageRef, PixelLayout};

struct Meter;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grow(size: usize) {
    let live = LIVE.fetch_add(size, Relaxed) + size;
    PEAK.fetch_max(live, Relaxed);
}

unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() { grow(layout.size()); }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() { grow(layout.size()); }
        ptr
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(pointer, layout) };
    }

    unsafe fn realloc(&self, pointer: *mut u8, old: Layout, size: usize) -> *mut u8 {
        let ptr = unsafe { System.realloc(pointer, old, size) };
        if !ptr.is_null() {
            if size >= old.size() {
                grow(size - old.size());
            } else {
                LIVE.fetch_sub(old.size() - size, Relaxed);
            }
        }
        ptr
    }
}

#[global_allocator]
static ALLOCATOR: Meter = Meter;

fn main() {
    let args: Vec<_> = env::args().collect();
    let pam = fs::read(&args[1]).unwrap();
    let marker = b"ENDHDR\n";
    let end = pam.windows(marker.len()).position(|window| window == marker).unwrap();
    let header = std::str::from_utf8(&pam[..end]).unwrap();
    assert!(header.starts_with("P7\n"));
    assert!(header.lines().any(|line| line == "DEPTH 4"));
    assert!(header.lines().any(|line| line == "MAXVAL 255"));
    let dimension = |key| -> u32 {
        header.lines().find_map(|line| line.strip_prefix(key)).unwrap().parse().unwrap()
    };
    let dimensions = Dimensions::new(dimension("WIDTH "), dimension("HEIGHT ")).unwrap();
    let input = ImageRef::new(dimensions, PixelLayout::Rgba8, &pam[end + marker.len()..]).unwrap();
    let output = Encoder::lossless()
        .effort(Effort::level(args[2].parse().unwrap()))
        .encode_ref(input).unwrap();
    fs::write(&args[3], output).unwrap();
    println!("peak_requested_bytes={}", PEAK.load(Relaxed));
}
