use std::fmt;
use std::hash::Hasher;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tracer_macro::{trace, trace_main};

type NameHashFunc = u64;

const fn zeroed_instant() -> Instant {
    unsafe { std::mem::MaybeUninit::<Instant>::zeroed().assume_init() }
}

struct TraceBlock {
    parent_idx: Option<usize>,
    idx: usize,
    name_hash: NameHashFunc,
    start_time: Instant,
}

impl TraceBlock {
    fn hash_fn_name(name: &'static str) -> NameHashFunc {
        let mut hasher = std::hash::DefaultHasher::new();
        hasher.write(name.as_bytes());
        hasher.finish()
    }
    fn new(name: &'static str) -> Self {
        let mut profiler = GLOBAL_PROFILER.lock().unwrap();
        let hash_func_name = Self::hash_fn_name(name);
        let record_index = profiler.record_index(hash_func_name);
        let parent_idx = profiler.current_parent;
        profiler.current_parent = Some(record_index);
        let mut record = &mut profiler.records[record_index];
        record.name = name;
        record.name_hash = hash_func_name;
        Self {
            parent_idx,
            idx: record_index,
            name_hash: hash_func_name,
            start_time: Instant::now(),
        }
    }
}

impl Drop for TraceBlock {
    fn drop(&mut self) {
        let elapsed = self.start_time.elapsed();
        let mut profiler = GLOBAL_PROFILER.lock().unwrap();
        let mut record = &mut profiler.records[self.idx];
        if let Some(_) = self.parent_idx {
            record.elapsed_as_child += elapsed;
        } else {
            record.elapsed_itself += elapsed;
        }
        record.hit_count += 1;
        profiler.current_parent = self.parent_idx;
    }
}

#[derive(Debug)]
struct TraceRecord {
    name: &'static str,
    name_hash: NameHashFunc,
    elapsed_itself: Duration,
    elapsed_as_child: Duration,
    hit_count: usize,
}

impl TraceRecord {
    const fn new() -> Self {
        Self {
            name: "",
            name_hash: 0,
            elapsed_itself: Duration::new(0, 0),
            elapsed_as_child: Duration::new(0, 0),
            hit_count: 0,
        }
    }
}

const TRACE_RECORD_COUNT: usize = 8;
type TraceRecords = [TraceRecord; TRACE_RECORD_COUNT];

struct Profiler {
    records: TraceRecords,
    current_parent: Option<usize>,
    start: Instant,
}

impl Profiler {
    const fn new() -> Self {
        Self {
            records: [const { TraceRecord::new() }; TRACE_RECORD_COUNT],
            current_parent: None,
            start: zeroed_instant(),
        }
    }

    fn init(&mut self) {
        self.start = Instant::now();
    }

    fn record_index(&mut self, hash_fn: NameHashFunc) -> usize {
        let mut start = hash_fn as usize & (TRACE_RECORD_COUNT - 1);
        if hash_fn == self.records[start].name_hash || self.records[start].name_hash == 0 {
            return start;
        }
        let mut idx = start + 1;
        while hash_fn == self.records[start].name_hash
            || self.records[start].name_hash == 0 && idx != start
        {
            idx = (idx + 1) & (TRACE_RECORD_COUNT - 1);
        }
        if idx == start {
            panic!("not enough space for new anchor");
        }
        return idx;
    }
}

impl fmt::Display for Profiler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let elapsed = self.start.elapsed();
        write!(f, "Total elapsed - {:?}\n", elapsed)?;
        for record in &self.records {
            if record.hit_count > 0 {
                write!(f, "{:?}", record)?;
            }
        }
        Ok(())
    }
}

static GLOBAL_PROFILER: Mutex<Profiler> = Mutex::new(Profiler::new());

#[trace]
fn tracer_test() -> u32 {
    let s1: u32 = (0..100).sum();
    let s2: u32 = (0..100).sum();
    s1 + s2
}

#[trace]
fn t2() -> u32 {
    tracer_test() + tracer_test()
}

#[trace_main]
fn main() {
    tracer_test();
    t2();
    println!("{}", GLOBAL_PROFILER.lock().unwrap());
}
