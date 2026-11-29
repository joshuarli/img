use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs::File,
    path::{Path, PathBuf},
    sync::{Mutex, atomic::{AtomicUsize, Ordering}},
    thread,
    time::Instant,
};

use img::{
    cancellation::Cancellation,
    perceptual::ScoreTarget,
    publication::{Destination, create_parent, publish_cancellable},
    still::{MAX_INPUT_BYTES, describe},
};
use serde_json::{Value, json};

use crate::{
    Result,
    admission::{MemoryBudget, ReservationError, memory_limit, webp_working_reservation},
    codec::Threading,
    optimize, read_source, settings,
    signals::CANCELLED,
};

pub(super) struct Arguments {
    score: ScoreTarget,
    pub(super) mode: Threading,
    jobs: usize,
    output: PathBuf,
    inputs: Vec<PathBuf>,
}

impl Arguments {
    pub(super) fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Self> {
        let (Some(score), Some(mode), Some(jobs), Some(output)) =
            (args.next(), args.next(), args.next(), args.next())
        else {
            return Err("expected score, threading mode, job count, output directory and inputs".into());
        };
        let (score, mode) = settings(&score, &mode)?;
        let jobs: usize = jobs.to_str().ok_or("jobs must be UTF-8")?.parse()?;
        let inputs: Vec<_> = args.map(PathBuf::from).collect();
        if jobs == 0 || inputs.is_empty() {
            return Err("batch requires a positive job count and at least one input".into());
        }
        let output = PathBuf::from(output);
        let mut names = BTreeSet::new();
        for input in &inputs {
            let name = input.file_stem().ok_or("input must have a file stem")?;
            if !names.insert(name) {
                return Err(format!("more than one input would write {}", name.to_string_lossy()).into());
            }
        }
        if inputs.iter().chain(std::iter::once(&output)).any(|path| path.to_str().is_none()) {
            return Err("batch JSON requires UTF-8 paths".into());
        }
        Ok(Self { score, mode, jobs, output, inputs })
    }

    pub(super) fn run(self) -> Result<()> {
        let Self { score, mode, jobs, output, inputs } = self;
        let cpu = thread::available_parallelism().map_or(1, usize::from);
        let workers = jobs.min(cpu).min(inputs.len());
        let memory = memory_limit()?;
        let budget = MemoryBudget::new(memory, &CANCELLED);
        let next = AtomicUsize::new(0);
        let slots = Mutex::new(vec![None; inputs.len()]);
        thread::scope(|scope| -> std::io::Result<()> {
            for _ in 0..workers {
                thread::Builder::new().name("reference-image".into()).spawn_scoped(scope, || {
                    while !CANCELLED.load(Ordering::Relaxed) {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(input) = inputs.get(index) else { break; };
                        let mut name = input.file_stem().unwrap().to_os_string();
                        name.push(".optimized.webp");
                        let destination = output.join(name);
                        let result = execute(input, &destination, score, mode, &budget);
                        slots.lock().unwrap_or_else(|error| error.into_inner())[index] = Some(result);
                    }
                })?;
            }
            Ok(())
        })?;
        let mut results = Vec::new();
        let mut failures = Vec::new();
        for record in slots.into_inner().unwrap_or_else(|error| error.into_inner()).into_iter().flatten() {
            match record {
                Ok(record) => results.push(record),
                Err(record) => failures.push(record),
            }
        }
        println!("{}", json!({
            "schemaVersion": 1, "results": results, "failures": failures, "memoryBudgetBytes": memory,
        }));
        if failures.is_empty() {
            Ok(())
        } else {
            Err("some reference jobs failed".into())
        }
    }
}

fn execute(
    input: &Path,
    output: &Path,
    score: ScoreTarget,
    mode: Threading,
    budget: &MemoryBudget,
) -> std::result::Result<Value, Value> {
    let start = Instant::now();
    let failure = |kind, message| json!({"input": input, "output": output, "kind": kind, "message": message});
    let admission_failure = |needed| move |error| match error {
        ReservationError::Limit(total) => failure(
            "input.limit", format!("image working reservation {needed} exceeds memory budget {total}"),
        ),
        ReservationError::Cancelled => failure("input.cancelled", "batch cancelled".into()),
    };
    let admission = budget.admission();
    if CANCELLED.load(Ordering::Relaxed) {
        return Err(admission_failure(0)(ReservationError::Cancelled));
    }
    let source = File::open(input).map_err(|error| failure("input.io", error.to_string()))?;
    let declared = source.metadata().map_or(0, |metadata| metadata.len()).min(MAX_INPUT_BYTES);
    let mut reserved = budget.reserve(declared).map_err(admission_failure(declared))?;
    let bytes = read_source(source).map_err(|error| failure("input.decode", error.to_string()))?;
    let len = bytes.len() as u64;
    reserved.grow(len).map_err(admission_failure(len))?;
    let header = describe(&bytes).map_err(|error| failure("input.decode", error.to_string()))?;
    let working = webp_working_reservation(&header, bytes.len());
    reserved.grow(working).map_err(admission_failure(working))?;
    drop(admission);

    let winner = optimize(&bytes, score, mode).map_err(|error| failure("input.score", error.to_string()))?;
    let optimized = winner.as_deref().unwrap_or(&bytes);
    if CANCELLED.load(Ordering::Relaxed) {
        return Err(admission_failure(0)(ReservationError::Cancelled));
    }
    create_parent(output).map_err(|error| failure("output.path", error.to_string()))?;
    publish_cancellable(
        optimized, Destination::New(output), None, &Cancellation::from_static(&CANCELLED),
    )
        .map_err(|error| failure("output.publish", error.to_string()))?;
    Ok(json!({
        "input": input, "output": output, "format": "webp",
        "inputBytes": len, "outputBytes": optimized.len(),
        "status": if winner.is_some() { "written" } else { "unchanged" },
        "elapsedMs": start.elapsed().as_secs_f64() * 1000.0,
    }))
}
