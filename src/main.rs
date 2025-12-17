use std::fmt;
use std::hash::Hasher;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tracer_macro::{trace, trace_main};

/*
type HashFunction = u64;

#[derive(Copy, Clone, Debug)]
struct Anchor {
    parent_index: usize,
    name: &'static str,
    name_hash: HashFunction,
    time: Duration,
    times_children: Duration,
    hit_count: usize,
}

const fn zeroed_duration() -> Duration {
    unsafe { std::mem::MaybeUninit::<Duration>::zeroed().assume_init() }
}

const fn zeroed_instant() -> Instant {
    unsafe { std::mem::MaybeUninit::<Instant>::zeroed().assume_init() }
}

impl Anchor {
    const fn new() -> Self {
        Self {
            parent_index: 0,
            name_hash: 0,
            name: "",
            time: zeroed_duration(),
            times_children: zeroed_duration(),
            hit_count: 0,
        }
    }
}

#[derive(Debug)]
struct Block {
    hash_fn: HashFunction,
    old_time: Duration,
    begin: Instant,
    parent_index: usize,
    anchor_index: usize,
    name: &'static str,
}
impl Block {
    fn new(name: &'static str) -> Self {
        let mut prof = GLOBAL_PROFILER.lock().unwrap();
            let hash_fn = prof.hash_function(name);
            let anchor_index = prof.anchor_index(hash_fn);
            let parent_index = prof.current_parent();
                prof.set_parent(anchor_index);
            let old_dur = prof.anchor_duration(anchor_index);
            Self {
                hash_fn,
                old_time: old_dur,
                begin: Instant::now(),
                parent_index,
                anchor_index,
    name,
            }
    }
}

impl Drop for Block {
    fn drop(&mut self) {
        let dur = self.begin.elapsed();

        println!("parent_index {}, anchor index {}, dur {:?}", self.parent_index, self.anchor_index, dur);
            let mut prof = GLOBAL_PROFILER.lock().unwrap();
            prof.update_anchor(self.name, &dur, &self.old_time, self.hash_fn, self.parent_index, self.anchor_index);
            prof.set_parent(self.parent_index);
    }
}

const ANCHORS_COUNT: usize = 8;
type Anchors = [Anchor; ANCHORS_COUNT];

struct Profiler {
    anchors: Anchors,
    used: usize,
    current_parent: usize,
    start: Instant,
}

impl Profiler {
    const fn new() -> Self {
        Self {
            anchors: [const { Anchor::new() }; ANCHORS_COUNT],
            used: 0,
            current_parent: 0,
            start: zeroed_instant(),
        }
    }

    fn anchor_duration(&self, idx: usize) -> Duration {
        self.anchors[idx].times_children.clone()
    }

    fn current_parent(&self) -> usize {
        self.current_parent
    }

    fn update_anchor(&mut self, name: &'static str, elapsed: &Duration, old_elapsed: &Duration, hash_fn: HashFunction, parent_index: usize, anchor_index: usize) {
        let mut anchor = &mut self.anchors[anchor_index];
        anchor.name = name;
        anchor.times_children = *elapsed + *old_elapsed;
        anchor.time += *elapsed;
        anchor.hit_count += 1;
        anchor.name_hash = hash_fn;
        anchor.parent_index = parent_index;
    }

    fn set_parent(&mut self, parent: usize) {
        self.current_parent = parent;
    }

    fn set_name(&mut self, parent: usize, name: &'static str) {
        self.anchors[parent].name = name;
    }

    fn hash_function(&mut self, name: &'static str) -> HashFunction {
        let mut hasher = std::hash::DefaultHasher::new();
        hasher.write(name.as_bytes());
        hasher.finish()
    }

    fn anchor_index(&mut self, hash_fn: HashFunction) -> usize {
        let mut start = (hash_fn as usize & (ANCHORS_COUNT - 1));
        start += (start == 0) as usize;
        if hash_fn == self.anchors[start].name_hash || self.anchors[start].name_hash == 0 {
        println!("start: {}", start);
            return start;
        }
        let mut idx = start + 1;
        while hash_fn == self.anchors[start].name_hash
            || self.anchors[start].name_hash == 0 && idx != start
        {
            idx = (idx + 1) & (ANCHORS_COUNT - 1);
            idx += (start == 0) as usize;
        }
        if idx == start {
            panic!("not enough space for new anchor");
        }
        println!("idx: {}", idx);
        return idx;
    }

fn print(&self) {
    for a in &self.anchors {
        println!("a {:?}", a);
    }
}
}

static GLOBAL_PROFILER: Mutex<Profiler> = Mutex::new(Profiler::new());

#[trace]
fn f() {
let sum: u32 = (0..100).sum();
let sum2: u32 = (1..10).sum();
let sum3 = sum + sum2;
    println!("sum f = {sum3}");
    }

#[trace]
fn t() {

let sum: u32 = (0..100).sum();
let sum2: u32 = (1..10).sum();
let sum3 = sum + sum2;
    println!("sum tt = {sum3}");
f();
}
fn main() {
    f();
    f();
    t();
    GLOBAL_PROFILER.lock().unwrap().print();
}
*/

type NameHashFunc = u64;

const fn zeroed_duration() -> Duration {
    unsafe { std::mem::MaybeUninit::<Duration>::zeroed().assume_init() }
}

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
            elapsed_itself: zeroed_duration(),
            elapsed_as_child: zeroed_duration(),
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
    //t2();
    println!("{}", GLOBAL_PROFILER.lock().unwrap());
}
