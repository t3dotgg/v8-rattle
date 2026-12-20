// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What lies in each function's frame. tools/frames/storages.py adds this to the compiler that is only for looking.
//!
//! With FRAMES=FILE, the compiler writes a line there for each function that has a frame, for `layout apply --frames=FILE` (tools/layout/frame.rs):
//! `f ID SIZE START AREA OBJECT.OBJECT..`, with all numbers in base 16. SIZE is how far the function lowers `rsp`, START where the room for objects begins, from the
//! frame's lowest byte, and AREA how large that is. An object is `FROM-TO` from the start of the room, with a `+` if it lies at a multiple of 16. The room's other bytes
//! are places of variables that have been moved into registers: they stay, but nobody reads their addresses.
//!
//! An optimizer may start outside of an object, 16 bytes before it, and add an index from 2 up, or take the address of the first object and add how far another is behind
//! it. The code doesn't say which object that is. So each function is compiled once more with everything `SPREAD` times as far apart, and that code is thrown away.
//! Only numbers that depend on where the objects lie can differ between the two codes. The line ends with ` ?` if an address lies outside of all objects then, or if a number
//! differs that isn't part of an address from `rsp`. It ends with ` !` if more than numbers differ, as then nothing is known.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::{Debug, Write as _};
use std::fs::File;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

const SPREAD: u64 = 256;

struct State {
    /// From, to, and whether at a multiple of 16.
    objects: BTreeSet<(u64, u64, bool)>,
    end: u64,
    /// Whether the next room is for an object that the code may name, and its alignment.
    next: Option<u64>,
    id: u64,
    size: u32,
    outgoing: u32,
    is_spread: bool,
    is_outside: bool,
    is_unlike: bool,
    /// The instructions, one on each line. Those that make the frame are there, but not yet the choice of where that is best.
    lines: String,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        objects: BTreeSet::new(),
        end: 0,
        next: Some(8),
        id: 0,
        size: 0,
        outgoing: 0,
        is_spread: false,
        is_outside: false,
        is_unlike: false,
        lines: String::new(),
    });
}

static OUTPUT: OnceLock<Option<Mutex<File>>> = OnceLock::new();

/// Each time before a function is lowered. If the first plan for its variables doesn't fit, there is another.
pub fn start(id: u64) {
    STATE.with_borrow_mut(|it| {
        if !it.is_spread {
            it.objects.clear();
            it.end = 0;
            it.id = id;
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
        if let Some(align) = next {
            it.objects.insert((start, start + size, align >= 16));
        }
        start
    })
}

pub fn moved(area: u32) -> u32 {
    STATE.with_borrow(|it| if it.is_spread { SPREAD as u32 * area } else { area })
}

/// The machine code goes to this place, from the start of the room for objects.
pub fn named(place: i64) {
    STATE.with_borrow_mut(|it| {
        if it.is_spread {
            let is_in = |from: u64, to: u64| (from * SPREAD) as i64 <= place && place <= (from * SPREAD + (to - from)) as i64;
            it.is_outside |= !it.objects.iter().any(|it| is_in(it.0, it.1));
        }
    });
}

/// How far below `rsp` as it came a call from the body finds it, and the instructions.
pub fn framed<Item: Debug>(size: u32, items: &[Item]) {
    STATE.with_borrow_mut(|it| {
        if !it.is_spread {
            it.size = size;
        }
        if it.objects.is_empty() {
            return;
        }
        let mut lines = String::new();
        for item in items {
            writeln!(lines, "{item:?}").unwrap();
        }
        if !it.is_spread {
            it.lines = lines;
            return;
        }
        let mut others = lines.lines();
        for line in it.lines.lines() {
            match others.next().and_then(|other| differs(line, other)) {
                Some(is_other) => it.is_outside |= is_other,
                None => {
                    it.is_unlike = true;
                    break;
                }
            }
        }
        it.is_unlike |= others.next().is_some();
    });
}

/// Whether two instructions that do the same differ in a number that isn't a place from `rsp`. Nothing if they do something else.
fn differs(line: &str, other: &str) -> Option<bool> {
    if line == other || with_place(line, true) == with_place(other, true) {
        return Some(false);
    }
    (with_place(line, false) == with_place(other, false)).then_some(true)
}

/// The text without the distance of an address from `rsp`, and without how far `rsp` is lowered. Or without all numbers.
fn with_place(line: &str, is_frame: bool) -> String {
    const STACK: &str = "Reg { n: 4 }";
    let start = match line.find(&format!("base: {STACK}")) {
        _ if !is_frame => 0,
        Some(at) => at + line[at..].find("disp: ").unwrap_or(0),
        None if line.contains(STACK) && (line.contains("Add") || line.contains("Sub")) => line.rfind(STACK).unwrap() + STACK.len(),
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
        it.is_spread = !it.objects.is_empty();
        it.is_spread
    });
    if has_objects {
        let is_known = compile().is_ok();
        STATE.with_borrow_mut(|it| {
            it.is_spread = false;
            it.is_unlike |= !is_known;
        });
    }
    STATE.with_borrow(|it| {
        let objects: Vec<String> = it.objects.iter().map(|it| format!("{:x}-{:x}{}", it.0, it.1, if it.2 { "+" } else { "" })).collect();
        let area = it.end.div_ceil(16) * 16;
        let mark = if it.is_unlike { " !" } else if it.is_outside { " ?" } else { "" };
        let line = format!("f {:x} {:x} {:x} {:x} {}{mark}\n", it.id, it.size - 8, 8 * it.outgoing, area, objects.join("."));
        output.lock().unwrap().write_all(line.as_bytes()).expect("can't write FRAMES");
    });
    first
}
