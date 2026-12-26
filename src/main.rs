/// Writes a line of diagnostics. `eprintln!` panics when nobody reads them any more, and the photos and the report must
/// not depend on that.
macro_rules! diagnose {
    ($($line:tt)*) => {{ let _ = std::io::Write::write_fmt(&mut std::io::stderr(), format_args!("{}\n", format_args!($($line)*))); }};
}

mod admission;
mod cli;
mod runtime;
mod signals;

#[global_allocator]
static ALLOCATOR: img::allocator::PageReturningAllocator = img::allocator::PageReturningAllocator;

fn main() -> std::process::ExitCode {
    cli::run(std::env::args_os().skip(1))
}
