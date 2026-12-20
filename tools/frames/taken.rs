// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What lies in each function's frame. tools/frames/storages.py adds this to the compiler that is only for looking.
//!
//! With FRAMES=FILE, the compiler writes a line there for each function that has a frame, for `layout apply --frames=FILE` (tools/layout/frame.rs):
//! `f ID SIZE START AREA OBJECT.OBJECT.. CALLEE:DEPTH.CALLEE:DEPTH..`, with all numbers in base 16. SIZE is how far the function lowers `rsp`, START where the room for
//! objects begins, from the frame's lowest byte, and AREA how large that is. An object is `FROM-TO` from the start of the room, with a `+` if it lies at a multiple of 16. The
//! room's other bytes are places of variables that have been moved into registers: they stay, but nobody reads their addresses.
//!
//! Lowering gives out the room like a stack: when a variable's scope ends, the next one gets the same place. So while a call runs, only those objects are in scope that lie below
//! what is in use where the source has the call. DEPTH is the most that is in use at any call of CALLEE, a function's ID, or 0 for all that are called through a pointer: no pass
//! turns a call into one of another function, whatever else it does with it. If no callee is there, or not this one, all objects may be in scope.
//!
//! An optimizer may start outside of an object, 16 bytes before it, and add an index from 2 up, or take the address of the first object and add how far another is behind
//! it. The code doesn't say which object that is. So each function is compiled once more with everything `SPREAD` times as far apart, and that code is thrown away.
//! Only numbers that depend on where the objects lie can differ between the two codes. Both are looked at before registers are given out: from there on the compiler only makes
//! places from `rsp` or `rbp` of what are places from `rsp`, and which of the two depends on how far they are apart. The line ends with ` ?` if an address lies outside of all
//! objects then, or if a number differs that isn't part of an address from `rsp`. It ends with ` !` if more than numbers differ, as then nothing is known.
//!
//! The end of an object may be the start of the next. An object has a `<` behind it if the second code has an address that is its end.

use o3_graph::{Callee, Target};
use object::Symbol;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs::File;
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use wide_x64_low::Func;

const SPREAD: u64 = 256;

struct State {
    /// From, to, and whether at a multiple of 16.
    objects: BTreeSet<(u64, u64, bool)>,
    end: u64,
    /// Where each room starts.
    starts: BTreeSet<u64>,
    /// How much was in use at the calls of each callee: by its number in the function, and then by its ID.
    numbered: BTreeMap<u32, u32>,
    called: BTreeMap<u64, u32>,
    /// Whether the next room is for an object that the code may name, and its alignment.
    next: Option<u64>,
    id: u64,
    size: u32,
    outgoing: u32,
    is_spread: bool,
    is_outside: bool,
    is_unlike: bool,
    /// The objects of whose ends the code has addresses.
    ends: BTreeSet<(u64, u64)>,
    /// The instructions of the first code and of the second, one on each line.
    lines: [String; 2],
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        objects: BTreeSet::new(),
        end: 0,
        starts: BTreeSet::new(),
        numbered: BTreeMap::new(),
        called: BTreeMap::new(),
        next: Some(8),
        id: 0,
        size: 0,
        outgoing: 0,
        is_spread: false,
        is_outside: false,
        is_unlike: false,
        ends: BTreeSet::new(),
        lines: [String::new(), String::new()],
    });
}

static OUTPUT: OnceLock<Option<Mutex<File>>> = OnceLock::new();

/// Each time before a function is lowered. If the first plan for its variables doesn't fit, there is another.
pub fn start(id: u64) {
    STATE.with_borrow_mut(|it| {
        if !it.is_spread {
            it.objects.clear();
            it.numbered.clear();
            it.starts.clear();
            it.end = 0;
            it.id = id;
        }
    });
}

/// The code has a call here, while so much of the room is in use.
pub fn call(callee: u32, depth: u32) {
    STATE.with_borrow_mut(|it| {
        if !it.is_spread {
            let most = it.numbered.entry(callee).or_default();
            *most = (*most).max(depth);
        }
    });
}

/// Who has which number.
pub fn callees(all: &[Callee]) {
    STATE.with_borrow_mut(|it| {
        if it.is_spread {
            return;
        }
        it.called.clear();
        for (number, depth) in &it.numbered {
            let id = match all[*number as usize].target {
                Target::Symbol(Symbol::Function(id)) => id.to_bits(),
                Target::Descriptor | Target::Code => 0,
                _ => continue,
            };
            let most = it.called.entry(id).or_default();
            *most = (*most).max(*depth);
        }
    });
}

pub fn next_is_aligned(align: u64) {
    STATE.with_borrow_mut(|it| it.next = Some(align));
}

/// For a variable that has been moved into registers, and for a note to later passes that something has ended there.
pub fn next_is_unused() {
    STATE.with_borrow_mut(|it| it.next = None);
}

/// Notes what is taken, and gives the place that it gets.
pub fn take(start: u64, size: u64) -> u64 {
    STATE.with_borrow_mut(|it| {
        let next = std::mem::replace(&mut it.next, Some(8));
        if it.is_spread {
            return SPREAD * start;
        }
        it.end = it.end.max(start + size);
        it.starts.insert(start);
        if let Some(align) = next {
            it.objects.insert((start, start + size, align >= 16));
        }
        start
    })
}

/// Where a place in the second code is in the first one.
pub fn before_spread(place: u64) -> u64 {
    STATE.with_borrow(|it| match it.starts.range(..=place / SPREAD).next_back() {
        Some(start) if it.is_spread => place - SPREAD * start + start,
        _ => place,
    })
}

pub fn moved(area: u32) -> u32 {
    STATE.with_borrow(|it| if it.is_spread { SPREAD as u32 * area } else { area })
}

/// The machine code goes to this place, from the start of the room for objects.
pub fn named(place: i64) {
    STATE.with_borrow_mut(|it| {
        if it.is_spread {
            let start = |from: u64| (from * SPREAD) as i64;
            let end = |from: u64, to: u64| start(from) + (to - from) as i64;
            it.is_outside |= !it.objects.iter().any(|it| (start(it.0)..=end(it.0, it.1)).contains(&place));
            it.ends.extend(it.objects.iter().filter(|it| place == end(it.0, it.1)).map(|it| (it.0, it.1)));
        }
    });
}

/// The code before registers are given out.
pub fn selected(function: &Func) {
    STATE.with_borrow_mut(|it| {
        if it.objects.is_empty() {
            return;
        }
        let mut lines = String::new();
        for block in &function.blocks[..function.nblocks] {
            let first = block.insts.first as usize;
            for inst in &function.insts[first..first + block.insts.len as usize] {
                writeln!(lines, "{inst:?}").unwrap();
            }
            writeln!(lines, "{:?}", block.term).unwrap();
        }
        it.lines[it.is_spread as usize] = lines;
    });
}

/// How far below `rsp` as it came a call from the body finds it.
pub fn framed(size: u32) {
    STATE.with_borrow_mut(|it| if !it.is_spread { it.size = size });
}

/// Whether the second code has other numbers than places from `rsp`, or other instructions.
fn compare(first: &str, second: &str) -> (bool, bool) {
    let (mut is_outside, mut others) = (false, second.lines());
    for line in first.lines() {
        match others.next().and_then(|other| differs(line, other)) {
            Some(is_other) => is_outside |= is_other,
            None => return (is_outside, true),
        }
    }
    (is_outside, others.next().is_some())
}

/// Whether two instructions that do the same differ in a number that isn't a place from `rsp`. Nothing if they do something else.
fn differs(line: &str, other: &str) -> Option<bool> {
    if line == other || with_place(line, true) == with_place(other, true) {
        return Some(false);
    }
    (with_place(line, false) == with_place(other, false)).then_some(true)
}

/// The text without the distance of an address from `rsp`. Or without all numbers.
fn with_place(line: &str, is_frame: bool) -> String {
    const STACK: &str = "Reg { n: 4 }";
    let start = match line.find(&format!("base: {STACK}")) {
        _ if !is_frame => 0,
        Some(at) => at + line[at..].find("disp: ").unwrap_or(0),
        None => line.len(),
    };
    let end = if is_frame && line.contains("base: ") { start + line[start..].find('}').unwrap_or(line.len() - start) } else { line.len() };
    let is_number = |it: char| it.is_ascii_digit() || it == '-';
    format!("{}{}{}", &line[..start], line[start..end].replace(is_number, ""), &line[end..])
}

pub fn finish(outgoing: u32) {
    STATE.with_borrow_mut(|it| if !it.is_spread { it.outgoing = outgoing });
}

/// Compiles a function twice, and gives what the first time made.
pub fn twice<T, E>(mut compile: impl FnMut() -> Result<T, E>) -> Result<T, E> {
    let output = OUTPUT.get_or_init(|| Some(Mutex::new(File::create(std::env::var("FRAMES").ok()?).expect("can't write FRAMES"))));
    STATE.with_borrow_mut(|it| {
        it.objects.clear();
        (it.end, it.size) = (0, 0);
    });
    let first = compile();
    let Some(output) = output else {
        return first;
    };
    if first.is_err() || STATE.with_borrow(|it| it.size <= 8) {
        return first;
    }
    let has_objects = STATE.with_borrow_mut(|it| {
        (it.is_outside, it.is_unlike) = (false, false);
        it.ends.clear();
        it.is_spread = !it.objects.is_empty();
        it.is_spread
    });
    if has_objects {
        let is_known = compile().is_ok();
        STATE.with_borrow_mut(|it| {
            it.is_spread = false;
            let (is_outside, is_unlike) = compare(&it.lines[0], &it.lines[1]);
            it.is_outside |= is_outside;
            it.is_unlike |= is_unlike || !is_known;
        });
    }
    STATE.with_borrow(|it| {
        let end = |object: &(u64, u64, bool)| if it.ends.contains(&(object.0, object.1)) { "<" } else { "" };
        let objects: Vec<String> = it.objects.iter().map(|it| format!("{:x}-{:x}{}{}", it.0, it.1, if it.2 { "+" } else { "" }, end(it))).collect();
        let area = it.end.div_ceil(16) * 16;
        let highest = it.objects.iter().map(|it| it.0).max().unwrap_or(0);
        // All or none of them: two that have the same code are one function later.
        let says_something = !it.objects.is_empty() && it.called.values().any(|it| *it as u64 <= highest);
        let called: Vec<String> = it.called.iter().filter(|_| says_something).map(|it| format!("{:x}:{:x}", it.0, it.1)).collect();
        let mark = if it.is_unlike { " !" } else if it.is_outside { " ?" } else { "" };
        let line = format!("f {:x} {:x} {:x} {:x} {} {}{mark}\n", it.id, it.size - 8, 8 * it.outgoing, area, objects.join("."), called.join("."));
        output.lock().unwrap().write_all(line.as_bytes()).expect("can't write FRAMES");
    });
    first
}
