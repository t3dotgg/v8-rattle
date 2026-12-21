//! Lays out a program's machine code by how often each block of it ran: the blocks that run lie together in the order in
//! which they do, each function after the one that calls it most, and all other code lies apart from them. It works on the
//! object file of `rattle object`, before the link, so the linker still fills in all addresses. See tools/profile/README.md.
//!
//! layout count OBJECT PROFILE NEW      puts a counter into each block of the functions that ran, by the profile
//! layout plan OBJECT PROFILE COUNTS [STARTS]    prints the best order, as lines of a profile, from the sums of those counters. STARTS are the
//!                                      sums of programs that only start and end: what these run lies together
//! layout apply [--no-fold] [--no-polish[=NUMBER]] [--thread=DISTANCE] [--frames=FILE] [--constants=FILE] OBJECT PROFILE NEW      puts the code into that order
//! layout check NEW PROGRAM             fails unless each part of the code is where `apply` expected it to be, and no variable is among what the program makes read-only
//! layout unwind PROGRAM                adds tables by which debuggers and reports of crashes find the callers (unwind.rs). The last thing that is done to a program
//!
//! Functions with the same code are one before all of this (fold.rs), unless `apply` gets `--no-fold`, and `apply` makes the code that runs
//! shorter (polish.rs), unless it gets `--no-polish`; with a number the functions from there on stay as they are (tools/layout/find.py).
//! With `--frames`, what a compiler has said of the functions' frames for the same input, bytes that nobody uses go out of them (frame.rs), functions that are called run over parts of
//! them (lift.rs), and calls that are the last thing a function does are jumps (last.rs).
//! With `--thread`, where the C library's thread local `rt_r14` is, no function needs r14 or r15 any more (free.rs), and `check` does the
//! rest of that in the finished program.
//!
//! An order has a line for each function that runs, `o SYMBOL SHAPE HOT WARM`: the kind and the id of its symbol, a hash of its code by
//! which a function is known that has changed since, and the numbers of the blocks that run often and of those that run now and then, in
//! their order (or `-`). `+` before a number: a copy of that block, for the one before it. `~`: of the two that it goes on to, the condition
//! is for the one that comes next in the source. Then follow lines `w SYMBOL`, the order of the functions' warm parts.

mod code;
mod constants;
mod fold;
mod frame;
mod free;
mod garbage;
mod last;
mod lift;
mod object;
mod plan;
mod polish;
mod unwind;

use code::{COLD, COPY, Counters, DATA, Function, HOT, NUMBER, PARTS, TURNED, UNTESTED, WARM, study};
use frame::Way;
use constants::Constants;
use object::{
    CONSTANT, Definition, FUNCTION, NEAR, Object, RUNTIME, Relocation, STATIC, SYSTEM_CALL, Symbol, THUNK, block_of, definitions, write_code,
    write_page, write_zeros,
};
use std::collections::{HashMap, HashSet};

/// The room of an item in the text (link/src/section.rt).
fn slot(len: usize) -> u64 {
    (len as u64).div_ceil(16) * 16
}

fn hex(word: &str) -> Option<u64> {
    u64::from_str_radix(word, 16).ok()
}

/// What lies before the counters and after them.
const START: u64 = 1 << 38;
const END: u64 = 1 << 39;

fn counter(number: u64) -> Symbol {
    Symbol { kind: STATIC, more: 0, id: (1 << 40) + number }
}

/// Something that refers to all of these. The linker leaves out each item that `main` doesn't lead to, but this belongs to none, as
/// its symbol is that of a system call. So it stays, and all of these with it.
fn keep_all(targets: impl Iterator<Item = Symbol>) -> Vec<u8> {
    let symbol = Symbol { kind: RUNTIME, more: SYSTEM_CALL, id: u64::from_be_bytes(*b"\0\0layout") };
    let all: Vec<Relocation> = targets.enumerate().map(|(i, target)| Relocation { offset: 4 * i as u32, field: NEAR, more: 0, target }).collect();
    let mut out = Vec::new();
    write_code(symbol, b"layout::keep_all", &[1], &vec![0; 4 * all.len()], &all, &mut out);
    block_of(&[&out])
}

/// Where the variables begin. Rattle's linker has one section for these and for the constants that hold addresses, such as tables of virtual functions, since a program writes the
/// addresses at its start. It keeps the order of the object file. So `apply` puts the variables last, on pages of their own, and the program makes all before them read-only
/// (rt/native/pointers.c), as the linkers of C do (RELRO). Which of the compiler's variables are constants says the source (constants.rs).
const VARIABLES: (Symbol, &[u8]) = (Symbol { kind: STATIC, more: 0, id: (1 << 40) - 1 }, b"layout::variables");

fn is_code(it: &Definition) -> bool {
    it.code.as_ref().is_some_and(|code| !code.0.is_empty())
}

/// Whether it gets counters, as the code of a function that ran by the profile.
fn is_counted(it: &Definition, ran: &HashSet<u64>) -> bool {
    matches!(it.symbol.kind, FUNCTION | THUNK) && is_code(it) && ran.contains(&it.symbol.id)
}

fn study_definition<'a>(it: &'a Definition<'a>) -> Option<Function<'a>> {
    let (code, relocations) = it.code.as_ref()?;
    study(code, relocations)
}

fn read(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn write(path: &str, bytes: &[u8]) {
    std::fs::write(path, bytes).unwrap_or_else(|error| panic!("{path}: {error}"));
}

/// The functions that ran, by the lines `f ID ..` of a profile.
fn ran(profile: &str) -> HashSet<u64> {
    profile.lines().filter_map(|it| hex(it.strip_prefix("f ")?.split(' ').next()?)).collect()
}

fn count(input: &str, profile: &str, output: &str) {
    let (file, profile) = (read(input), String::from_utf8(read(profile)).unwrap());
    let object = Object::read(&file);
    let ran = ran(&profile);
    let (mut blocks, mut first, mut refused) = (Vec::new(), 0u64, 0);
    for block in &object.blocks {
        let all = definitions(block);
        let mut new: Vec<Vec<u8>> = vec![Vec::new(); all.len()];
        let mut has_new = false;
        for (it, new) in all.iter().zip(&mut new).filter(|it| is_counted(it.0, &ran)) {
            let Some(function) = study_definition(it) else {
                refused += 1;
                continue;
            };
            let order: Vec<u32> = (0..function.blocks.len() as u32).collect();
            let parts = function.arrange([&order, &[], &[], &[]], HOT, Some(Counters { first, symbol: counter }));
            assert!(parts.crossings.is_empty());
            first += function.counter_count() as u64;
            write_code(it.symbol, it.name, it.interface, &parts.code[0], &parts.relocations[0], new);
            has_new = true;
        }
        if !has_new {
            blocks.push(block.to_vec());
            continue;
        }
        let whole: Vec<&[u8]> = all.iter().zip(&new).map(|(it, new)| if new.is_empty() { it.whole } else { new }).collect();
        blocks.push(block_of(&whole));
    }
    // Without this, the counters of a function that no longer runs would go with it.
    blocks.push(keep_all([START].into_iter().chain(0..first).chain([END]).map(counter)));
    // Whole pages hold the counters and nothing else.
    let mut extra = |number: u64, name: &str, size: u64| {
        let mut out = Vec::new();
        write_zeros(counter(number), name.as_bytes(), &[1], size, &mut out);
        blocks.push(block_of(&[&out]));
    };
    extra(START, "counters::START", 8192);
    for number in 0..first {
        extra(number, "counter", 16);
    }
    extra(END, "counters::END", 8192);
    write(output, &object.write(&blocks));
    eprintln!("layout: {first} counters; {refused} functions stay as they are, since this doesn't know all of their code");
}

/// A list of blocks as text: runs of neighbors, with dots between them.
fn list(order: &[u32]) -> String {
    if order.is_empty() {
        return "-".to_string();
    }
    let (mut text, mut i) = (String::new(), 0);
    while i < order.len() {
        let start = i;
        while i + 1 < order.len() && order[i] < NUMBER && order[i + 1] == order[i] + 1 {
            i += 1;
        }
        if !text.is_empty() {
            text.push('.');
        }
        for (mark, sign) in [(COPY, '+'), (TURNED, '~')] {
            if order[start] & mark != 0 {
                text.push(sign);
            }
        }
        text.push_str(&format!("{:x}", order[start] & NUMBER));
        if i > start {
            text.push_str(&format!("-{:x}", order[i]));
        }
        i += 1;
    }
    text
}

fn parse_list(text: &str) -> Option<Vec<u32>> {
    let mut order = Vec::new();
    if text == "-" {
        return Some(order);
    }
    for word in text.split('.') {
        let (word, copy) = word.strip_prefix('+').map_or((word, 0), |it| (it, COPY));
        let (word, turned) = word.strip_prefix('~').map_or((word, 0), |it| (it, TURNED));
        let (first, last) = word.split_once('-').unwrap_or((word, word));
        for it in hex(first)?..=hex(last)? {
            order.push(it as u32 | copy | turned);
        }
    }
    Some(order)
}

/// A number that a variable can change, to try others.
fn setting(name: &str, usual: u64) -> u64 {
    std::env::var(name).ok().and_then(|it| it.parse().ok()).unwrap_or(usual)
}

fn plan(input: &str, profile: &str, counts: &str, starts: Option<&str>) {
    let (file, profile) = (read(input), String::from_utf8(read(profile)).unwrap());
    let numbers = |path: &str| {
        let words = read(path);
        (0..words.len() / 8).map(|i| object::word64(&words, 8 * i)).collect::<Vec<u64>>()
    };
    let mut counts = numbers(counts);
    let mut starts = starts.map_or_else(|| vec![0; counts.len()], numbers);
    let object = Object::read(&file);
    let blocks = fold::read_all(&object);
    let ran = ran(&profile);
    // Code that ran more often than `often` is hot, and what ran more often than `ever` is warm. A group of functions stays within
    // `largest` bytes. A block is only hot if its function wasn't entered more than `share` times as often. In place of a jump that
    // ran more often than `dear` come up to `tail` bytes of what it leads to. PERF: a copy makes the hot code longer, which the first iterations pay.
    let (often, ever, largest, share) = (setting("OFTEN", 10_000), setting("EVER", 0), setting("GROUP", 65536), setting("SHARE", u64::MAX));
    let (tail, dear) = (setting("TAIL", 32) as u32, setting("DEAR", 100_000));
    // The first `hottest` bytes are in the caches and in memory anyway, so what is there may stay there, also if a start runs it.
    let hottest = setting("HOTTEST", 1 << 20);

    // Where each function's counters are, as `count` has given them out.
    let (mut first, mut counted, mut rows) = (0, Vec::new(), HashMap::new());
    for it in blocks.iter().flatten().filter(|it| is_counted(it, &ran)) {
        if let Some(function) = study_definition(it) {
            rows.insert(it.symbol, first..first + function.counter_count());
            first += function.counter_count();
            counted.push((it.symbol, function));
        }
    }
    assert!(first == counts.len() && first == starts.len(), "these counts are from another program");
    // One of several functions with the same code stays, and gets the counts of all.
    let runs = |it: Symbol| rows.get(&it).map_or(0, |row| counts[row.start]);
    let same = fold::same(&blocks, |it| usize::MAX - runs(it) as usize);
    for (one, other) in &same {
        if let (Some(from), Some(to)) = (rows.get(one), rows.get(other)) {
            for i in 0..from.len().min(to.len()) {
                counts[to.start + i] += counts[from.start + i];
                starts[to.start + i] += starts[from.start + i];
            }
        }
    }
    let stands_for = |it: Symbol| same.get(&it).copied().unwrap_or(it);

    struct Ran {
        symbol: Symbol,
        line: String,
        /// Whether a start runs something of its hot part, and of its warm part.
        starts: [bool; 2],
    }
    let (mut found, mut numbers) = (Vec::new(), HashMap::new());
    let (mut hot, mut warm, mut all_calls) = (Vec::new(), Vec::new(), [Vec::new(), Vec::new()]);
    let (mut sizes, mut all_sizes, mut most, mut copied) = ([0u64; 2], 0, 0u64, 0);
    for (symbol, function) in counted.iter().filter(|it| !same.contains_key(&it.0)) {
        let (runs, starts) = (&counts[rows[symbol].clone()], &starts[rows[symbol].clone()]);
        let blocks = function.blocks.len();
        let mut is_hot: Vec<bool> = runs[..blocks].iter().map(|it| *it > often && *it > runs[0] / share).collect();
        let has_hot = is_hot.iter().any(|it| *it);
        is_hot[0] = has_hot;
        let mut is_warm: Vec<bool> = (0..blocks).map(|i| !is_hot[i] && (runs[i] > ever || starts[i] > 0)).collect();
        if !has_hot {
            if !is_warm.iter().any(|it| *it) {
                continue;
            }
            is_warm[0] = true;
        }
        let ways = plan::ways(function, runs);
        let mut orders = [&is_hot, &is_warm].map(|it| plan::order_blocks(function, runs, &ways, it));
        orders[0] = plan::copy_tails(function, runs, &orders[0], &is_hot, tail, dear);
        copied += orders[0].iter().filter(|it| **it & COPY != 0).count();
        let mut units = [0, 1].map(|_| plan::Unit { size: 0, heat: 0.0, callers: Vec::new() });
        for (unit, order) in units.iter_mut().zip(&orders) {
            for it in order {
                let number = (it & NUMBER) as usize;
                let block = &function.blocks[number];
                unit.size += (block.end - block.start) as u64 + 2;
                if it & COPY == 0 {
                    unit.heat += runs[number] as f64 * (block.end - block.start) as f64;
                }
            }
        }
        for i in 0..2 {
            sizes[i] += units[i].size;
        }
        all_sizes += function.code.len();
        most = most.max(units[0].size);
        let number = found.len() as u32;
        numbers.insert(*symbol, number);
        let mut block = 0;
        for call in &function.relocations {
            while call.offset >= function.blocks[block].end && block + 1 < blocks {
                block += 1;
            }
            if matches!(call.target.kind, FUNCTION | THUNK) && call.field == object::NEAR && runs[block] > ever {
                all_calls[usize::from(!is_hot[block])].push((number, stands_for(call.target), runs[block]));
            }
        }
        let line = format!("o {:x}{:016x} {:x} {} {}", symbol.kind, symbol.id, function.shape(), list(&orders[0]), list(&orders[1]));
        found.push(Ran { symbol: *symbol, line, starts: [&is_hot, &is_warm].map(|it| (0..blocks).any(|i| it[i] && starts[i] > 0)) });
        let [one, other] = units;
        hot.push(one);
        warm.push(other);
    }
    for (units, calls) in [&mut hot, &mut warm].into_iter().zip(all_calls) {
        for (caller, callee, runs) in calls {
            let Some(callee) = numbers.get(&callee) else {
                continue;
            };
            if units[caller as usize].size == 0 || units[*callee as usize].size == 0 {
                continue;
            }
            let callers = &mut units[*callee as usize].callers;
            match callers.iter_mut().find(|it| it.0 == caller) {
                Some(it) => it.1 += runs,
                None => callers.push((caller, runs)),
            }
        }
    }
    let hot_order = plan::order_functions(&hot, largest);
    let (often_run, seldom_run): (Vec<u32>, Vec<u32>) = hot_order.into_iter().partition(|it| hot[*it as usize].size > 0);
    // PERF: a start reads each page of code from the file or finds it in the system's cache, 16 pages at a time, and that is most of what it waits for.
    // So what it runs lies side by side: the last of the hot code, and behind it the first of the warm code.
    let mut size = 0;
    let (mut at_start, others): (Vec<u32>, Vec<u32>) = often_run.into_iter().partition(|it| {
        size += hot[*it as usize].size;
        size > hottest && found[*it as usize].starts[0]
    });
    let size_of = |list: &[u32], units: &[plan::Unit]| list.iter().map(|it| units[*it as usize].size).sum::<u64>();
    let mut start_sizes = [size_of(&at_start, &hot), 0];
    for number in others.iter().chain(&at_start).chain(&seldom_run) {
        println!("{}", found[*number as usize].line);
    }
    let often_count = others.len() + at_start.len();
    let warm_order = plan::order_functions(&warm, largest).into_iter().filter(|it| warm[*it as usize].size > 0);
    let (first, others): (Vec<u32>, Vec<u32>) = warm_order.partition(|it| found[*it as usize].starts[1]);
    start_sizes[1] = size_of(&first, &warm);
    at_start.extend(&first);
    for number in first.iter().chain(&others) {
        let symbol = found[*number as usize].symbol;
        println!("w {:x}{:016x}", symbol.kind, symbol.id);
    }
    eprintln!(
        "layout: {} functions ran, {often_count} of them often. Of their {all_sizes} bytes, {} are hot and {} warm; the largest has {most} hot ones; {copied} blocks \
         have a copy; {} functions are the same as another; {} parts lie together for a start, {} bytes hot and {} warm",
        found.len(),
        sizes[0],
        sizes[1],
        same.len(),
        at_start.len(),
        start_sizes[0],
        start_sizes[1]
    );
}

/// A definition of code at the start of the new file.
struct Placed<'a> {
    symbol: Symbol,
    name: Vec<u8>,
    interface: &'a [u8],
    code: Vec<u8>,
    relocations: Vec<Relocation>,
    /// Another definition before it with the same address.
    before: Option<&'a [u8]>,
    place: u64,
}

/// What a line of the order says.
struct Line {
    shape: u32,
    hot: Vec<u32>,
    warm: Vec<u32>,
    /// Its place among the warm parts.
    rank: usize,
}

/// The symbol of a function's part that isn't its first.
fn part_symbol(of: Symbol, part: usize) -> Symbol {
    // The linker takes what has the same id as one item, so it keeps the cold part with the function. A thunk with code of its own has its function's id.
    let id = if part == COLD && of.kind == FUNCTION { of.id } else { (of.id ^ part as u64 ^ (of.kind as u64) << 8).wrapping_mul(0x9E37_79B9_7F4A_7C15) };
    Symbol { kind: STATIC, more: 0, id }
}

/// Functions that need r14 or r15.
#[derive(Default)]
struct Kept {
    count: usize,
    names: Vec<String>,
}

impl Kept {
    fn add(&mut self, it: &Definition) {
        self.count += 1;
        if self.count <= 5 {
            self.names.push(String::from_utf8_lossy(it.name).to_string());
        }
    }
}

fn apply(input: &str, profile: &str, output: &str, is_folded: bool, polished: usize, thread: Option<i32>, mut maps: HashMap<u64, frame::Map>, way: fn(lift::Circles) -> Way, constants: &Constants) {
    let (file, profile) = (read(input), String::from_utf8(read(profile)).unwrap());
    let object = Object::read(&file);
    let mut wanted: HashMap<(u8, u64), usize> = HashMap::new();
    let mut lines: Vec<Line> = Vec::new();
    let mut warm_count = 0;
    for line in profile.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        let symbol = |it: &str| Some((it.as_bytes()[0] - b'0', hex(&it[1..])?));
        match words[..] {
            ["o", name, shape, hot, warm] => {
                if let (Some(name), Some(shape), Some(hot), Some(warm)) = (symbol(name), hex(shape), parse_list(hot), parse_list(warm)) {
                    wanted.insert(name, lines.len());
                    lines.push(Line { shape: shape as u32, hot, warm, rank: usize::MAX });
                }
            }
            ["w", name] => {
                if let Some(line) = symbol(name).and_then(|it| wanted.get(&it)) {
                    lines[*line].rank = warm_count;
                    warm_count += 1;
                }
            }
            _ => {}
        }
    }

    let mut all_blocks = fold::read_all(&object);
    let known: HashSet<_> = all_blocks.iter().flatten().filter(|it| is_code(it)).map(|it| (it.symbol.kind, it.symbol.id)).collect();
    let missing = wanted.keys().filter(|it| !known.contains(it)).count();
    let mut folded = 0;
    let new_blocks: Vec<Vec<u8>>;
    let (mut sources_of_blocks, mut size) = (object.blocks.clone(), 0);
    if is_folded {
        let same = fold::same(&all_blocks, |it| wanted.get(&(it.kind, it.id)).copied().unwrap_or(usize::MAX));
        (folded, size) = (same.len(), fold::size(&all_blocks, &same));
        for (callee, _) in maps.values_mut().flat_map(|it| &mut it.calls) {
            *callee = same.get(&Symbol { kind: FUNCTION, more: 0, id: *callee }).map_or(*callee, |it| it.id);
        }
        for (one, other) in same.iter().filter(|it| it.0.kind == FUNCTION) {
            let map = maps.remove(&other.id).and_then(|it| it.join(maps.get(&one.id)?));
            maps.extend(map.map(|it| (other.id, it)));
        }
        new_blocks = fold::fold(&object, &all_blocks, &same);
        sources_of_blocks = new_blocks.iter().map(|it| &it[..]).collect();
        all_blocks = sources_of_blocks.iter().map(|it| definitions(it)).collect();
    }
    let blocks = all_blocks;
    let way = if maps.is_empty() { Way::Smaller } else { way(lift::Circles::new(&blocks)) };
    // The definition for each line, by its block and its number there.
    let mut sources = vec![None; lines.len()];
    for (i, all) in blocks.iter().enumerate() {
        for (k, it) in all.iter().enumerate() {
            if let (Some(line), true) = (wanted.get(&(it.symbol.kind, it.symbol.id)), is_code(it)) {
                sources[*line] = Some((i, k));
            }
        }
    }

    // The code in the order of the file: hot code, its tables, warm code, its tables, and the rest.
    const REGIONS: usize = 5;
    let mut regions: [Vec<(usize, Placed)>; REGIONS] = Default::default();
    let mut moved = vec![0u32; blocks.len()];
    let mut crossings = Vec::new();
    let (mut stale, mut unknown, mut tests, mut functions) = (0, 0, 0, 0);
    let mut sums = polish::Sums::default();
    let mut frames = frame::Sums::default();
    let (mut kept, mut copies) = (Kept::default(), 0);
    let untested = if thread.is_some() { u32::MAX } else { UNTESTED };
    // V8's `V8HeapCompressionSchemeImpl<Cage>::base()` promises that the low half of these is 0.
    let is_base = |name: &[u8]| name.ends_with(b"::MainCage_base_") || name.ends_with(b"::TrustedCage_base_");
    let bases: Vec<_> = blocks.iter().flatten().filter(|it| it.symbol.kind == STATIC && is_base(it.name)).map(|it| it.symbol).collect();
    let statics = blocks.iter().flatten().map(|it| (it.symbol, it.name)).chain(object.imported());
    let words: Vec<_> = statics.filter(|it| it.0.kind == STATIC && it.1.starts_with(b"rt::direct::words::")).map(|it| it.0).collect();
    for (number, (line, source)) in lines.iter().zip(&sources).enumerate() {
        let Some((i, k)) = *source else {
            continue;
        };
        let it = &blocks[i][k];
        let mut before = None;
        functions += 1;
        moved[i] |= 1 << k;
        if k > 0 && blocks[i][k - 1].symbol.kind == THUNK && !is_code(&blocks[i][k - 1]) {
            before = Some(blocks[i][k - 1].whole);
            moved[i] |= 1 << (k - 1);
        }
        let (code, relocations) = it.code.as_ref().unwrap();
        let has_hot = !line.hot.is_empty();
        let Some(mut function) = study_definition(it) else {
            unknown += 1;
            kept.add(it);
            let (symbol, name, interface) = (it.symbol, it.name.to_vec(), it.interface);
            let (region, rank) = if has_hot { (0, number) } else { (2, line.rank) };
            regions[region].push((rank, Placed { symbol, name, interface, code: code.to_vec(), relocations: relocations.clone(), before, place: 0 }));
            continue;
        };
        let all: Vec<u32> = (0..function.blocks.len() as u32).collect();
        let (mut hot, mut warm) = (&line.hot[..], &line.warm[..]);
        if function.shape() != line.shape {
            // The compiler's own order, without a cut.
            stale += 1;
            (hot, warm) = if has_hot { (&all[..], &all[..0]) } else { (&all[..0], &all[..]) };
        }
        let mut is_placed = vec![false; function.blocks.len()];
        for it in hot.iter().chain(warm).filter(|it| **it & COPY == 0) {
            is_placed[(it & NUMBER) as usize] = true;
        }
        let rest: Vec<u32> = all.iter().copied().filter(|it| !is_placed[*it as usize]).collect();
        tests += function.drop_tests(untested);
        if number == polished && number > 0 {
            eprintln!("layout: number {number} is {}", String::from_utf8_lossy(it.name));
        }
        if number < polished {
            polish::polish(&mut function, &bases, &words, &mut sums);
        }
        frames.shrink(&mut function, maps.get(&it.symbol.id).filter(|_| it.symbol.kind == FUNCTION), it.name, &way, it.symbol.id);
        if let Some(thread) = thread {
            match free::free(&mut function, thread) {
                Some(count) => copies += count,
                None => kept.add(it),
            }
        }
        let hot = function.copy_blocks(hot);
        let parts = function.arrange([&hot, &[], warm, &rest], DATA, None);
        let first = if has_hot { HOT } else { WARM };
        let mut places = [None; PARTS];
        for (part, (code, relocations)) in parts.code.into_iter().zip(parts.relocations).enumerate() {
            if code.is_empty() {
                continue;
            }
            let (region, rank) = match part {
                HOT => (0, number),
                DATA => (if has_hot { 1 } else { 3 }, number),
                WARM => (2, line.rank),
                _ => (4, number),
            };
            let mut name = it.name.to_vec();
            let is_first = part == first;
            if !is_first {
                name.extend_from_slice([&b""[..], b".tables", b".warm", b".cold"][part]);
            }
            let symbol = if is_first { it.symbol } else { part_symbol(it.symbol, part) };
            places[part] = Some((region, regions[region].len()));
            let before = if is_first { before } else { None };
            regions[region].push((rank, Placed { symbol, name, interface: it.interface, code, relocations, before, place: 0 }));
        }
        crossings.push((places, parts.crossings));
    }

    // PERF: a function that starts with a line of the cache brings in no bytes of the one before it: 5% fewer misses.
    let line = setting("LINE", 64) as usize;
    for it in &mut regions[0] {
        let len = it.1.code.len().next_multiple_of(line);
        it.1.code.resize(len, code::FILL);
    }
    let mut at = 0;
    let mut sizes = [0u64; REGIONS];
    let mut orders: Vec<Vec<usize>> = Vec::new();
    for (region, size) in regions.iter_mut().zip(&mut sizes) {
        let start = at;
        let mut order: Vec<usize> = (0..region.len()).collect();
        order.sort_by_key(|it| (region[*it].0, *it));
        for i in &order {
            region[*i].1.place = at;
            at += slot(region[*i].1.code.len());
        }
        orders.push(order);
        *size = at - start;
    }
    for (places, crossings) in crossings {
        for it in crossings {
            let (own, other) = (places[it.part].unwrap(), places[it.to.0].unwrap());
            let (from, to) = (regions[own.0][own.1].1.place, regions[other.0][other.1].1.place);
            let distance = to.wrapping_add(it.to.1 as i32 as u64).wrapping_sub(from + it.from as u64);
            let code = &mut regions[own.0][own.1].1.code;
            code[it.at as usize..it.at as usize + 4].copy_from_slice(&(distance as u32).to_le_bytes());
        }
    }

    let mut out = Vec::new();
    let mut symbols = Vec::new();
    for (region, order) in regions.iter().zip(&orders) {
        for i in order {
            let it = &region[*i].1;
            let mut own = Vec::new();
            write_code(it.symbol, &it.name, it.interface, &it.code, &it.relocations, &mut own);
            match it.before {
                Some(before) => out.push(block_of(&[before, &own])),
                None => out.push(block_of(&[&own])),
            }
            symbols.push(it.symbol);
        }
    }
    let first_of_rest = out.len();
    let mut flag = None;
    for (i, all) in blocks.iter().enumerate() {
        let mut new: Vec<Option<Vec<u8>>> = vec![None; all.len()];
        if thread.is_some() || !maps.is_empty() {
            for (k, it) in all.iter().enumerate().filter(|it| moved[i] >> it.0 & 1 == 0) {
                if matches!(it.symbol.kind, FUNCTION | THUNK) && is_code(it) {
                    let map = maps.get(&it.symbol.id).filter(|_| it.symbol.kind == FUNCTION);
                    match free::free_definition(it, thread, untested, |function| frames.shrink(function, map, it.name, &way, it.symbol.id)) {
                        Some(freed) => new[k] = freed,
                        None => kept.add(it),
                    }
                } else if thread.is_some() && it.name.ends_with(free::FLAG) {
                    flag = Some((i, k));
                }
            }
        }
        if moved[i] == 0 && new.iter().all(|it| it.is_none()) {
            out.push(sources_of_blocks[i].to_vec());
            continue;
        }
        let rest: Vec<&[u8]> = all.iter().zip(&new).enumerate().filter(|it| moved[i] >> it.0 & 1 == 0).map(|(_, (it, new))| new.as_deref().unwrap_or(it.whole)).collect();
        out.push(if rest.is_empty() { Vec::new() } else { block_of(&rest) });
    }
    if let (Some((i, k)), 0) = (flag, kept.count) {
        assert!(blocks[i].len() == 1 && moved[i] == 0);
        let mut new = blocks[i][k].whole.to_vec();
        new[blocks[i][k].data_at] = 2;
        out[first_of_rest + i] = block_of(&[&new]);
    }
    let mut variables = vec![Vec::new()];
    write_page(VARIABLES.0, VARIABLES.1, &[1], &mut variables[0]);
    for (i, _) in blocks.iter().enumerate().filter(|it| it.1.iter().any(|it| it.is_variable)) {
        let block = std::mem::take(&mut out[first_of_rest + i]);
        let mut rest = Vec::new();
        for it in definitions(&block) {
            let mut whole = it.whole.to_vec();
            if it.is_variable && !constants.has(it.name) {
                variables.push(whole);
                continue;
            }
            if it.is_variable {
                whole[it.contents_at] = CONSTANT;
            }
            rest.push(whole);
        }
        if !rest.is_empty() {
            out[first_of_rest + i] = block_of(&rest.iter().map(|it| &it[..]).collect::<Vec<_>>());
        }
    }
    out.retain(|it| !it.is_empty());
    out.extend(variables.iter().map(|it| block_of(&[it])));
    // Each place depends on all those before it, so all of them have to stay.
    out.push(keep_all(symbols.into_iter().chain([VARIABLES.0])));
    write(output, &object.write(&out));
    let [hot, hot_tables, warm, warm_tables, cold] = sizes;
    if thread.is_some() {
        eprintln!(
            "layout: {}, {copies} uses of the thread's register in the code that runs",
            match (kept.count, flag) {
                (0, Some(_)) => "machine code calls our functions without stubs".to_string(),
                (count, _) => format!("machine code calls our functions through stubs, since {count} of them need r14 or r15: {}", kept.names.join(", ")),
            }
        );
    }
    if !maps.is_empty() {
        eprintln!("layout: {frames}");
    }
    eprintln!(
        "layout: {functions} functions: {hot} bytes hot, {warm} warm, {cold} cold, {} of tables; {stale} have changed since the profile, {missing} of the profile's are not here; {unknown} have something that this doesn't know; {tests} tests of \
         the stack are gone; {folded} functions were the same as another ({size} bytes); {} addresses of statics, {} loads, {} masks and {} others went into other \
         instructions or were for nothing, {} starts of a heap are one load again, {} calls go to C directly ({} bytes)",
        hot_tables + warm_tables, sums.addresses, sums.loads, sums.masks, sums.dead, sums.halves, sums.calls, sums.bytes
    );
}

/// The addresses of an executable's symbols. A few names have more than one.
fn symbols(file: &[u8]) -> HashMap<&[u8], Vec<u64>> {
    let (start, count) = (object::word64(file, 0x28) as usize, object::word32(file, 0x3C) as usize & 0xFFFF);
    let mut found = HashMap::new();
    for i in 0..count {
        let at = start + 64 * i;
        if object::word32(file, at + 4) != 2 {
            continue;
        }
        let (first, size) = (object::word64(file, at + 24) as usize, object::word64(file, at + 32) as usize);
        let names = object::word64(file, start + 64 * object::word32(file, at + 40) as usize + 24) as usize;
        for at in (first..first + size).step_by(24) {
            let name = names + object::word32(file, at) as usize;
            let len = file[name..].iter().position(|it| *it == 0).unwrap();
            found.entry(&file[name..name + len]).or_insert_with(Vec::new).push(object::word64(file, at + 8));
        }
    }
    found
}

fn check(input: &str, path: &str) {
    let (file, program) = (read(input), read(path));
    let object = Object::read(&file);
    let symbols = symbols(&program);
    let (mut at, mut start, mut count) = (0, None, 0);
    let blocks: Vec<Vec<Definition>> = object.blocks.iter().map(|it| definitions(it)).collect();
    let is_apart = |it: &Definition| it.symbol.kind == STATIC && is_code(it);
    let last = blocks.iter().rposition(|all| all.iter().any(is_apart)).map_or(0, |it| it + 1);
    for it in blocks[..last].iter().flatten().filter(|it| is_code(it)) {
        let mut name = it.name.to_vec();
        if it.symbol.kind == THUNK {
            name.extend_from_slice(b".thunk");
        }
        let addresses = symbols.get(&name[..]).map_or(&[][..], |it| it);
        let start = *start.get_or_insert(addresses[0]);
        assert!(addresses.contains(&(start + at)), "{} isn't where it should be", String::from_utf8_lossy(&name));
        at += slot(it.code.as_ref().unwrap().0.len());
        count += 1;
    }
    eprintln!("layout: {count} parts of functions are where they should be");
    // Two things may have one name, and what no code leads to isn't in the program.
    let first = symbols.get(VARIABLES.1).expect("the program doesn't say where its variables are")[0];
    assert!(first % 4096 == 0, "the variables don't begin with a page");
    let mut sorts: HashMap<&[u8], u8> = HashMap::new();
    for it in blocks.iter().flatten().filter(|it| it.symbol.kind == STATIC && it.name.contains(&b':')) {
        *sorts.entry(it.name).or_default() |= if it.is_variable { 1 } else if it.pointers.is_empty() { 2 } else { 4 };
    }
    let (mut constants, mut variables) = (0, 0);
    for (name, sort) in &sorts {
        let addresses = symbols.get(name).map_or(&[][..], |it| it);
        let (count, is_right) = match sort {
            1 => (&mut variables, addresses.iter().all(|it| *it >= first)),
            4 => (&mut constants, addresses.iter().all(|it| *it < first)),
            _ => continue,
        };
        assert!(is_right, "{} is on the wrong side of the first variable", String::from_utf8_lossy(name));
        *count += addresses.len();
    }
    eprintln!("layout: {constants} constants with addresses will be read-only, {variables} variables are behind them");
    let is_free = |it: &Definition| it.name.ends_with(free::FLAG) && it.data.first() == Some(&2);
    if !blocks.iter().flatten().any(is_free) {
        return;
    }
    // Machine code calls our functions, so r15 is anything in them and in what they call.
    let mut new = free::Program::new(program.clone());
    let (mut direct, mut shortened, mut turned) = (HashMap::new(), 0, 0);
    for (name, addresses) in &symbols {
        for address in addresses.iter().filter(|_| name.ends_with(b"::adapter")) {
            if let Some(function) = new.shorten(*address) {
                shortened += 1;
                if let (Some(function), [_]) = (function, &addresses[..]) {
                    direct.insert(*name, (*address, function));
                }
            }
        }
    }
    let imported: HashMap<Symbol, (u64, u64)> = object.imported().into_iter().filter_map(|(symbol, name)| Some((symbol, *direct.get(name)?))).collect();
    let mut at = start.unwrap_or(0);
    for it in blocks[..last].iter().flatten() {
        if let Some((code, relocations)) = it.code.as_ref().filter(|it| !it.0.is_empty()) {
            for call in relocations.iter().filter(|it| it.field == NEAR) {
                if let Some((adapter, function)) = imported.get(&call.target) {
                    turned += usize::from(new.turn(at + call.offset as u64, *adapter, *function));
                }
            }
            at += slot(code.len());
        }
    }
    let overflow = symbols.get(&b"_overflow"[..]).expect("no function _overflow")[0];
    let tests = new.drop_tests(overflow);
    write(path, &new.bytes);
    eprintln!("layout: of the linker's adapters for functions of C {shortened} do only what they have to, {turned} calls need none, and {tests} tests of the stack are gone");
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let words: Vec<&str> = arguments.iter().skip(1).map(|it| it.as_str()).collect();
    let is_there = |option: &str| words.contains(&option);
    let polished = words.iter().find_map(|it| it.strip_prefix("--no-polish")).map_or(usize::MAX, |it| it.strip_prefix('=').map_or(0, |it| it.parse().unwrap()));
    let thread = words.iter().find_map(|it| it.strip_prefix("--thread=")).map(|it| it.parse().unwrap());
    let frames = words.iter().find_map(|it| it.strip_prefix("--frames="));
    let maps = || frames.map_or_else(HashMap::new, |it| frame::Map::read_all(&String::from_utf8(read(it)).unwrap()));
    let constants = words.iter().find_map(|it| it.strip_prefix("--constants=")).map_or_else(Constants::default, |it| Constants::read(&String::from_utf8(read(it)).unwrap()));
    let way: fn(lift::Circles) -> Way = match () {
        _ if is_there("--garbage") => Way::Garbage,
        _ if is_there("--no-lift") => |_| Way::Smaller,
        _ if is_there("--no-jumps") => |it| Way::Lifted(it, false),
        _ => |it| Way::Lifted(it, true),
    };
    let rest: Vec<&str> = words.iter().copied().filter(|it| !it.starts_with("--")).collect();
    match rest[..] {
        ["count", input, profile, output] => count(input, profile, output),
        ["plan", input, profile, counts] => plan(input, profile, counts, None),
        ["plan", input, profile, counts, starts] => plan(input, profile, counts, Some(starts)),
        ["apply", input, profile, output] => apply(input, profile, output, !is_there("--no-fold"), polished, thread, maps(), way, &constants),
        ["check", input, program] => check(input, program),
        ["unwind", program] => eprintln!("{}", unwind::add(program)),
        _ => {
            eprintln!("usage: layout count|apply [--no-fold] [--no-polish[=NUMBER]] [--thread=DISTANCE] [--frames=FILE [--no-lift | --no-jumps | --garbage]] [--constants=FILE] OBJECT PROFILE NEW, layout plan OBJECT PROFILE COUNTS [STARTS], layout check NEW PROGRAM, layout unwind PROGRAM");
            std::process::exit(2);
        }
    }
}
