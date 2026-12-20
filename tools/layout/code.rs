//! A function's machine code as blocks, and back.

use crate::object::{NEAR, Relocation, Symbol, word32};

/// What an instruction does to the order of execution. `to` is where it may go, as an offset in the function.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Flow {
    On,
    Call,
    Jump,
    Branch(u8),
    Stop,
    /// A jump to an address in a register or in memory.
    Away,
}

struct Instruction {
    len: usize,
    flow: Flow,
    /// The bytes of the distance at the end of a jump or a call, or 0.
    distance: usize,
    /// Where in the instruction a distance to data is, or 0.
    data: usize,
}

/// Reads one instruction of those that a compiler writes for x86-64-v3.
fn instruction(code: &[u8], at: usize) -> Option<Instruction> {
    let byte = |i: usize| code.get(i).copied().unwrap_or(0xF4);
    let (mut i, mut is_short, mut is_wide) = (at, false, false);
    while matches!(byte(i), 0x66 | 0xF2 | 0xF3 | 0xF0 | 0x2E | 0x3E | 0x64 | 0x65) {
        is_short |= byte(i) == 0x66;
        i += 1;
    }
    if byte(i) & 0xF0 == 0x40 {
        is_wide = byte(i) & 8 != 0;
        i += 1;
    }
    let word = if is_short { 2 } else { 4 };
    let (mut has_mod, mut constant, mut flow, mut distance) = (true, 0, Flow::On, 0);
    // Whether the constant is there only if the middle of the next byte is 0 or 1.
    let mut is_group = false;
    let op = byte(i);
    i += 1;
    if op == 0xC5 || op == 0xC4 {
        let table = if op == 0xC5 { 1 } else { byte(i) & 31 };
        i += if op == 0xC5 { 1 } else { 2 };
        let op = byte(i);
        i += 1;
        has_mod = !(table == 1 && op == 0x77);
        constant = match (table, op) {
            (3, _) | (1, 0x70..=0x73 | 0xC2 | 0xC4..=0xC6) => 1,
            (1 | 2, _) => 0,
            _ => return None,
        };
    } else if op == 0x0F {
        let op = byte(i);
        i += 1;
        match op {
            0x38 => i += 1,
            0x3A => {
                i += 1;
                constant = 1;
            }
            0x0B => (has_mod, flow) = (false, Flow::Stop),
            0x05 | 0x31 | 0x77 | 0xA2 | 0xC8..=0xCF => has_mod = false,
            0x80..=0x8F => (has_mod, flow, distance) = (false, Flow::Branch(op & 15), 4),
            0x70..=0x73 | 0xA4 | 0xAC | 0xBA | 0xC2 | 0xC4..=0xC6 => constant = 1,
            0x10..=0x1F | 0x28..=0x2F | 0x40..=0x6F | 0x74..=0x76 | 0x7C..=0x7F | 0x90..=0x9F | 0xA3 | 0xA5 | 0xAB | 0xAD..=0xB9
            | 0xBB..=0xC1 | 0xC3 | 0xC7 | 0xD0..=0xFE => {}
            _ => return None,
        }
    } else {
        match op {
            0x00..=0x3F if op & 7 < 4 => {}
            0x00..=0x3F if op & 7 == 4 => (has_mod, constant) = (false, 1),
            0x00..=0x3F if op & 7 == 5 => (has_mod, constant) = (false, word),
            0x50..=0x5F | 0x90..=0x99 | 0xA4..=0xA7 | 0xAA..=0xAF => has_mod = false,
            0x63 | 0x84..=0x8F | 0xD0..=0xD3 | 0xD8..=0xDF | 0xFE => {}
            0x68 => (has_mod, constant) = (false, word),
            0x6A | 0xA8 | 0xB0..=0xB7 => (has_mod, constant) = (false, 1),
            0x69 | 0x81 | 0xC7 => constant = word,
            0x6B | 0x80 | 0x83 | 0xC0 | 0xC1 | 0xC6 => constant = 1,
            0x70..=0x7F => (has_mod, flow, distance) = (false, Flow::Branch(op & 15), 1),
            0xA9 => (has_mod, constant) = (false, word),
            0xB8..=0xBF => (has_mod, constant) = (false, if is_wide { 8 } else { word }),
            0xC3 | 0xCC | 0xF4 => (has_mod, flow) = (false, Flow::Stop),
            0xE8 => (has_mod, flow, distance) = (false, Flow::Call, 4),
            0xE9 => (has_mod, flow, distance) = (false, Flow::Jump, 4),
            0xEB => (has_mod, flow, distance) = (false, Flow::Jump, 1),
            0xF6 => (constant, is_group) = (1, true),
            0xF7 => (constant, is_group) = (word, true),
            0xFF => {
                if byte(i) >> 3 & 7 == 4 {
                    flow = Flow::Away;
                }
            }
            _ => return None,
        }
    }
    let mut data = 0;
    if has_mod {
        let (kind, low) = (byte(i) >> 6, byte(i) & 7);
        if is_group && byte(i) >> 3 & 7 > 1 {
            constant = 0;
        }
        i += 1;
        if kind != 3 {
            let mut has_base = true;
            if low == 4 {
                has_base = kind != 0 || byte(i) & 7 != 5;
                i += 1;
            } else if low == 5 && kind == 0 {
                data = i - at;
                has_base = false;
            }
            i += match kind {
                1 => 1,
                0 if has_base => 0,
                _ => 4,
            };
        }
    }
    i += constant + distance;
    if i > code.len() { None } else { Some(Instruction { len: i - at, flow, distance, data }) }
}

/// How a block goes on. One that falls or branches may go on to `Block::after`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Next {
    Falls,
    Jump(u32),
    Branch(u8, u32),
    /// A return, a trap, or a jump out of the function or by a table.
    Stops,
}

#[derive(Clone, Copy)]
pub struct Block {
    pub start: u32,
    /// Where the jump at its end starts, if it has one within the function.
    pub end: u32,
    pub next: Next,
    /// The block to which it falls, if `next` says that it may fall.
    pub after: u32,
    /// If it goes on to two others and neither comes next: whether the condition is for `after`, which is the likelier one.
    pub is_turned: bool,
    /// The table by which it goes on, counted from 1.
    pub table: u32,
    pub instructions: u32,
    /// How many blocks before it end in a branch.
    pub branches: u32,
}

/// A distance to a place in the function, which isn't a jump between blocks.
#[derive(Clone, Copy)]
struct Reference {
    at: u32,
    /// From here the distance counts.
    from: u32,
    to: Place,
}

/// The table is known by where it was, or by its number once all are known.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Block(u32),
    Table(u32),
    Pool,
}

/// Other bytes for the instruction at `at`, or none. The relocation counts from the start of the new ones.
pub struct Change {
    pub at: u32,
    code: [u8; 24],
    len: u8,
    relocation: Option<Relocation>,
    /// Where the instruction itself is in the new bytes, if it stays.
    inner: Option<u8>,
}

impl Change {
    pub fn none(at: u32) -> Change {
        Change { at, code: [0; 24], len: 0, relocation: None, inner: None }
    }

    /// The instruction `own` with others before it and after it.
    pub fn around(at: u32, before: &[u8], own: &[u8], after: &[u8]) -> Change {
        Change { inner: Some(before.len() as u8), ..Change::new(at, &[before, own, after].concat(), None) }
    }

    pub fn new(at: u32, code: &[u8], relocation: Option<Relocation>) -> Change {
        let mut new = Change { relocation, len: code.len() as u8, ..Change::none(at) };
        new.code[..code.len()].copy_from_slice(code);
        new
    }
}

/// How long the instruction at `at` is.
pub fn length(code: &[u8], at: usize) -> usize {
    instruction(code, at).unwrap().len
}

/// Whether an instruction names r14 or r15. Of one that has them for vectors or numbers, it may say so of xmm14 and xmm15 as well.
pub fn names_kept(code: &[u8]) -> bool {
    let byte = |i: usize| code.get(i).copied().unwrap_or(0);
    let (mut i, mut repeats) = (0, false);
    while matches!(byte(i), 0x66 | 0xF2 | 0xF3 | 0xF0 | 0x2E | 0x3E | 0x64 | 0x65) {
        repeats |= byte(i) == 0xF3;
        i += 1;
    }
    // The fourth bit of the registers: 4 for the first, 2 for an index, 1 for the second or a base.
    let mut rex = 0;
    if byte(i) & 0xF0 == 0x40 {
        rex = byte(i);
        i += 1;
    }
    let op = byte(i);
    i += 1;
    // Whether the first and the second register are for numbers.
    let (first, second);
    if op == 0xC5 || op == 0xC4 {
        // The bits are the other way round here.
        let (table, high) = if op == 0xC5 { (1, !byte(i) >> 5 & 4) } else { (byte(i) & 31, !byte(i) >> 5 & 7) };
        i += if op == 0xC5 { 0 } else { 1 };
        let more = byte(i);
        let op = byte(i + 1);
        i += 2;
        rex = high;
        repeats = more & 3 == 2;
        if (table == 2 && op >= 0xF0) || (table == 3 && op == 0xF0) {
            // `andn`, `shlx` and such have a third one.
            if !more >> 3 & 15 >= 14 {
                return true;
            }
            (first, second) = (true, true);
        } else {
            first = table == 1 && matches!(op, 0x2C | 0x2D | 0x50 | 0xC5 | 0xD7);
            second = (table == 1 && matches!(op, 0x2A | 0x6E | 0xC4)) || (table == 1 && op == 0x7E && !repeats) || (table == 3 && matches!(op, 0x14..=0x17 | 0x20 | 0x22));
            if table == 1 && op == 0x77 {
                return false;
            }
        }
    } else if op == 0x0F {
        let op = byte(i);
        i += 1;
        match op {
            0x05 | 0x0B | 0x31 | 0x77 | 0x80..=0x8F | 0xA2 => return false,
            0xC8..=0xCF => return rex & 1 != 0 && op & 7 >= 6,
            0x38 => {
                (first, second) = (byte(i) >= 0xF0, byte(i) >= 0xF0);
                i += 1;
            }
            0x3A => {
                (first, second) = (false, matches!(byte(i), 0x14..=0x17 | 0x20 | 0x22));
                i += 1;
            }
            0x2C | 0x2D | 0x50 | 0xC5 | 0xD7 => (first, second) = (true, false),
            0x2A | 0x6E | 0xC4 => (first, second) = (false, true),
            0x7E => (first, second) = (false, !repeats),
            0x10..=0x17 | 0x28..=0x2F | 0x51..=0x7F | 0xC2 | 0xC6 | 0xD0..=0xFE => (first, second) = (false, false),
            _ => (first, second) = (true, true),
        }
    } else {
        match op {
            0x50..=0x5F | 0x90..=0x97 | 0xB0..=0xBF => return rex & 1 != 0 && op & 7 >= 6,
            0x00..=0x3F if op & 7 >= 4 => return false,
            0x68 | 0x6A | 0x70..=0x7F | 0x98 | 0x99 | 0xA4..=0xAF | 0xC3 | 0xCC | 0xE8 | 0xE9 | 0xEB | 0xF4 => return false,
            _ => (first, second) = (true, true),
        }
    }
    let form = byte(i);
    let is_kept = |register: u8, bit: u8| register & 7 >= 6 && rex & bit != 0;
    if first && is_kept(form >> 3, 4) {
        return true;
    }
    match (form >> 6, form & 7) {
        (3, _) => second && is_kept(form, 1),
        (0, 5) => false,
        (kind, 4) => is_kept(byte(i + 1) >> 3, 2) || (is_kept(byte(i + 1), 1) && (kind != 0 || byte(i + 1) & 7 != 5)),
        _ => is_kept(form, 1),
    }
}

pub struct Function<'a> {
    pub code: Vec<u8>,
    pub relocations: Vec<Relocation>,
    pub blocks: Vec<Block>,
    references: Vec<Reference>,
    /// Where each table for jumps was, and the blocks of its rows.
    pub tables: Vec<(u32, Vec<u32>)>,
    /// The function's constants.
    pool: &'a [u8],
}

/// The code takes the address of its constants to be this far before the first (emit/src/relocate.rt).
const POOL_HEADER: u32 = 16;

/// Between the code and the constants.
pub const FILL: u8 = 0xCC;

/// A function gets this much stack without a test. Below each stack lies 1 MiB that nobody can read or write: Rattle's guard
/// (`STACK_GUARD_BYTES` in its `limits`), and Linux's gap below the first thread's. A call writes the return address, so
/// `rsp` is above the guard wherever a function starts, and too deep a stack ends in a fault there, never beyond.
/// native/kernel.c gives that fault the text of the trap to which the test goes.
pub const UNTESTED: u32 = 64 << 10;

/// Whether the instruction at `at` loads a row of the table whose address the one before it, `lea`, has put into a register:
/// `movsxd to, [base + 4 * index]`.
fn loads_row(code: &[u8], lea: usize, at: usize) -> bool {
    let byte = |i: usize| code.get(i).copied().unwrap_or(0);
    let base = byte(lea + 2) >> 3 & 7 | (byte(lea) & 4) << 1;
    let (prefix, sib) = (byte(at), byte(at + 3));
    let has_no_offset = byte(at + 2) >> 6 == 0 || (byte(at + 2) >> 6 == 1 && byte(at + 4) == 0);
    byte(lea + 1) == 0x8D && prefix & 0xF8 == 0x48 && byte(at + 1) == 0x63 && byte(at + 2) & 7 == 4 && has_no_offset && sib >> 6 == 2
        && sib & 7 | (prefix & 1) << 3 == base
}

/// Whether the jump at `at` goes to what the instruction before it has loaded into its register, `mov to, [..]` and `jmp to`. So it calls a function by a pointer
/// as the last thing. One by a table adds the table's address in between.
fn is_last_call(code: &[u8], at: usize) -> bool {
    let (load, jump) = code.split_at(at);
    let (high, form) = if jump[0] == 0x41 { (1, jump.get(2)) } else { (0, jump.get(1)) };
    let is_load = load.len() > 2 && load[0] & 0xF8 == 0x48 && load[1] == 0x8B && load[2] >> 6 != 3;
    is_load && form.is_some_and(|it| it >> 6 == 3 && (it & 7 | high << 3) == (load[2] >> 3 & 7 | (load[0] & 4) << 1))
}

/// Cuts the code into blocks, or gives `None` if it has something that this doesn't know.
pub fn study<'a>(code: &'a [u8], relocations: &'a [Relocation]) -> Option<Function<'a>> {
    cut(code, relocations, false).or_else(|| cut(code, relocations, true))
}

/// has_rest: behind the last instruction may be constants that no instruction reads any more. The compiler leaves those of a `match` that it has turned into a table, and
/// then into something better.
fn cut<'a>(code: &'a [u8], relocations: &'a [Relocation], has_rest: bool) -> Option<Function<'a>> {
    const INSIDE: u8 = 0;
    const START: u8 = 1;
    const LEADER: u8 = 2;
    let mut marks = vec![INSIDE; code.len() + 1];
    // Where control flows apart: the instruction's end, the start of its jump, and what it does.
    let mut ends: Vec<(u32, u32, Next)> = Vec::new();
    let mut away = Vec::new();
    let mut references = Vec::new();
    let (mut limit, mut at, mut row) = (code.len(), 0, 0);
    let mut leaders = vec![0u32];
    let (mut tables, mut pool) = (Vec::new(), code.len());
    let mut before = 0;
    let (mut furthest, mut is_over) = (0, false); // of the places that a jump goes to; whether control never comes to `at` from above
    while at < limit {
        if has_rest && is_over && furthest < at && tables.is_empty() && pool == code.len() {
            limit = at;
            break;
        }
        if at + 16 > pool && code[at..pool].iter().all(|it| *it == FILL) {
            limit = at;
            break;
        }
        let it = instruction(code, at)?;
        let end = at + it.len;
        if end > limit {
            return None;
        }
        marks[at] = START;
        let mut is_linked = false;
        while row < relocations.len() && (relocations[row].offset as usize) < end {
            if (relocations[row].offset as usize) < at {
                return None;
            }
            is_linked = true;
            row += 1;
        }
        let to = match it.distance {
            _ if is_linked => 0,
            1 => end as i64 + code[end - 1] as i8 as i64,
            4 => end as i64 + word32(code, end - 4) as i32 as i64,
            _ => 0,
        };
        if to < 0 || to >= limit as i64 {
            return None;
        }
        let to = to as u32;
        if !is_linked {
            furthest = furthest.max(to as usize);
        }
        is_over = matches!(it.flow, Flow::Jump | Flow::Stop | Flow::Away);
        if it.data > 0 && !is_linked {
            let place = end as i64 + word32(code, at + it.data) as i32 as i64;
            let is_table = loads_row(code, at, end);
            let first = if is_table { place } else { place + POOL_HEADER as i64 };
            // Tables come after all code, and then the constants.
            if first < end as i64 || first >= code.len() as i64 || (!is_table && (first % 16 != 0 || ![code.len(), first as usize].contains(&pool))) {
                return None;
            }
            limit = limit.min(first as usize);
            if is_table {
                tables.push(first as u32);
            } else {
                pool = first as usize;
            }
            let to = if is_table { Place::Table(first as u32) } else { Place::Pool };
            references.push(Reference { at: (at + it.data) as u32, from: end as u32, to });
        }
        match it.flow {
            Flow::On => {}
            Flow::Call => {
                if !is_linked {
                    leaders.push(to);
                    references.push(Reference { at: end as u32 - 4, from: end as u32, to: Place::Block(to) });
                }
            }
            Flow::Branch(_) if is_linked => {}
            Flow::Branch(condition) => {
                leaders.extend_from_slice(&[to, end as u32]);
                ends.push((end as u32, at as u32, Next::Branch(condition, to)));
            }
            Flow::Jump if !is_linked => {
                leaders.extend_from_slice(&[to, end as u32]);
                ends.push((end as u32, at as u32, Next::Jump(to)));
            }
            Flow::Jump | Flow::Stop | Flow::Away => {
                if it.flow == Flow::Away && !is_last_call(&code[before..end], at - before) {
                    away.push(end as u32);
                }
                leaders.push(end as u32);
                ends.push((end as u32, end as u32, Next::Stops));
            }
        }
        (before, at) = (at, end);
    }
    if at != limit || row != relocations.len() {
        return None;
    }

    tables.sort_unstable();
    tables.dedup();
    let mut rows = Vec::new();
    for i in 0..tables.len() {
        let start = tables[i];
        let end = if i + 1 < tables.len() { tables[i + 1] } else { pool as u32 };
        let (mut targets, mut at) = (Vec::new(), start);
        while at + 4 <= end && code[at as usize..at as usize + 4] != [FILL; 4] {
            let to = start as i64 + word32(code, at as usize) as i32 as i64;
            if to < 0 || to >= limit as i64 {
                return None;
            }
            targets.push(to as u32);
            at += 4;
        }
        if at + 16 <= end || code[at as usize..end as usize].iter().any(|it| *it != FILL) {
            return None;
        }
        leaders.extend_from_slice(&targets);
        rows.push((start, targets));
    }
    for it in &leaders {
        if marks[*it as usize] == INSIDE && *it as usize != limit {
            return None;
        }
        marks[*it as usize] = LEADER;
    }

    let mut blocks: Vec<Block> = Vec::new();
    let mut numbers = vec![u32::MAX; limit + 1];
    let (mut end, mut table) = (0, 0);
    for at in 0..limit {
        if marks[at] == INSIDE {
            continue;
        }
        if marks[at] == LEADER {
            numbers[at] = blocks.len() as u32;
            let after = blocks.len() as u32 + 1;
            blocks.push(Block { start: at as u32, end: limit as u32, next: Next::Falls, after, is_turned: false, table: 0, instructions: 0, branches: 0 });
        }
        blocks.last_mut()?.instructions += 1;
    }
    for i in 0..blocks.len() {
        let after = if i + 1 < blocks.len() { blocks[i + 1].start } else { limit as u32 };
        blocks[i].end = after;
        if i + 1 == blocks.len() {
            // A call that doesn't come back may be the last.
            blocks[i].next = Next::Stops;
        }
        while table < references.len() && references[table].at < after {
            let it = references[table];
            if let Place::Table(start) = it.to {
                blocks[i].table = rows.iter().position(|row| row.0 == start)? as u32 + 1;
            }
            table += 1;
        }
        if end < ends.len() && ends[end].0 == after {
            let (_, start, next) = ends[end];
            blocks[i].end = start;
            blocks[i].next = match next {
                Next::Jump(to) => Next::Jump(numbers[to as usize]),
                Next::Branch(_, _) if i + 1 == blocks.len() => return None,
                Next::Branch(condition, to) => Next::Branch(condition, numbers[to as usize]),
                other => other,
            };
            end += 1;
        }
    }
    // If there is data after the code, a jump through a register may go by a table that this doesn't know as one.
    // One without anything before its own jump may start where such a jump ended.
    let is_unknown = |it: &Block| it.table == 0 && it.end > it.start && away.binary_search(&it.end).is_ok();
    if end != ends.len() || (limit < code.len() && blocks.iter().any(is_unknown)) {
        return None;
    }
    for i in 1..blocks.len() {
        blocks[i].branches = blocks[i - 1].branches + u32::from(matches!(blocks[i - 1].next, Next::Branch(_, _)));
    }
    for it in &mut references {
        it.to = match it.to {
            Place::Table(start) => Place::Table(rows.iter().position(|row| row.0 == start)? as u32),
            Place::Block(start) => Place::Block(numbers[start as usize]),
            Place::Pool => Place::Pool,
        };
    }
    for row in &mut rows {
        for it in &mut row.1 {
            *it = numbers[*it as usize];
        }
    }
    Some(Function { code: code.to_vec(), relocations: relocations.to_vec(), blocks, references, tables: rows, pool: &code[pool..] })
}

/// In an order's list of blocks: the number, whether it is a copy for the block before it, and `Block::is_turned`.
pub const NUMBER: u32 = (1 << 30) - 1;
pub const COPY: u32 = 1 << 30;
pub const TURNED: u32 = 1 << 31;

/// The parts of a function: the blocks that run often, the tables and constants, the blocks that run now and then, and those that never do.
pub const PARTS: usize = 4;
pub const HOT: usize = 0;
pub const DATA: usize = 1;
pub const WARM: usize = 2;
pub const COLD: usize = 3;

/// What a function becomes: its parts, and the distances between them, which are filled in when all have a place.
pub struct Parts {
    pub code: [Vec<u8>; PARTS],
    pub relocations: [Vec<Relocation>; PARTS],
    pub crossings: Vec<Crossing>,
}

/// Where a function's tables and constants go.
struct DataPlaces {
    part: usize,
    tables: Vec<u32>,
    pool: u32,
}

/// The four bytes at `at` in one part are the distance from `from` there to a place in another part.
pub struct Crossing {
    pub part: usize,
    pub at: u32,
    pub from: u32,
    pub to: (usize, u32),
}

/// One of the jumps after a block's own code.
#[derive(Clone, Copy)]
struct Jump {
    /// The condition, or `ALWAYS`.
    condition: u8,
    to: u32,
    is_long: bool,
    /// The counter that comes after it, counted from 1.
    counter: u32,
}

const ALWAYS: u8 = 16;

impl Jump {
    fn len(&self) -> u32 {
        match (self.is_long, self.condition == ALWAYS) {
            (false, _) => 2,
            (true, true) => 5,
            (true, false) => 6,
        }
    }
}

/// Counts a run of the block in memory. It needs no register and changes no flag: `rax` waits below the red zone.
const COUNT: [u8; 34] = [
    0x48, 0x89, 0x84, 0x24, 0x78, 0xff, 0xff, 0xff, 0x48, 0x8b, 5, 0, 0, 0, 0, 0x48, 0x8d, 0x40, 1, 0x48, 0x89, 5, 0, 0, 0, 0,
    0x48, 0x8b, 0x84, 0x24, 0x78, 0xff, 0xff, 0xff,
];

/// Where a function's counters are. Each block has one, and then each branch one for the way that doesn't jump.
#[derive(Clone, Copy)]
pub struct Counters {
    pub first: u64,
    pub symbol: fn(u64) -> Symbol,
}

fn write_counter(counters: Counters, number: u32, code: &mut Vec<u8>, relocations: &mut Vec<Relocation>) {
    let target = (counters.symbol)(counters.first + number as u64);
    for offset in [11, 22] {
        relocations.push(Relocation { offset: code.len() as u32 + offset, field: NEAR, more: 0, target });
    }
    code.extend_from_slice(&COUNT);
}

impl<'a> Function<'a> {
    /// Changes instructions of the blocks. `new` gets where one starts and ends. It pushes other bytes for it, or none, and
    /// says so, or leaves it as it is. A distance in the new bytes has to be as far from their end as in the old ones.
    fn edit(&mut self, mut new: impl FnMut(&Function, u32, u32, &mut Vec<u8>) -> bool) {
        let mut code = Vec::with_capacity(self.code.len() + 64);
        let mut blocks = self.blocks.clone();
        let (mut relocations, mut references) = (Vec::with_capacity(self.relocations.len()), Vec::with_capacity(self.references.len()));
        let (mut row, mut other) = (0, 0);
        for number in 0..self.blocks.len() {
            let it = self.blocks[number];
            blocks[number].start = code.len() as u32;
            let mut at = it.start;
            while at < it.end {
                let end = at + instruction(&self.code, at as usize).unwrap().len as u32;
                let start = code.len();
                if !new(self, at, end, &mut code) {
                    code.extend_from_slice(&self.code[at as usize..end as usize]);
                }
                let is_gone = code.len() == start;
                while row < self.relocations.len() && self.relocations[row].offset < end {
                    let it = self.relocations[row];
                    if !is_gone {
                        relocations.push(Relocation { offset: code.len() as u32 - (end - it.offset), ..it });
                    }
                    row += 1;
                }
                while other < self.references.len() && self.references[other].at < end {
                    let it = self.references[other];
                    assert!(!is_gone);
                    references.push(Reference { at: code.len() as u32 - (end - it.at), from: code.len() as u32, ..it });
                    other += 1;
                }
                at = end;
            }
            blocks[number].end = code.len() as u32;
        }
        assert!(row == self.relocations.len() && other == self.references.len());
        (self.code, self.blocks, self.relocations, self.references) = (code, blocks, relocations, references);
    }

    /// Whether it calls a place within itself that isn't its start.
    pub fn calls_itself_inside(&self) -> bool {
        self.references.iter().any(|it| matches!(it.to, Place::Block(number) if number != 0))
    }

    /// Puts other instructions into the places of some, which are in the order of the code.
    pub fn replace(&mut self, changes: &[Change]) {
        let mut code = Vec::with_capacity(self.code.len() + 64);
        let (mut relocations, mut references) = (Vec::with_capacity(self.relocations.len()), Vec::with_capacity(self.references.len()));
        let (mut row, mut other, mut next) = (0, 0, 0);
        for number in 0..self.blocks.len() {
            let it = self.blocks[number];
            self.blocks[number].start = code.len() as u32;
            let mut at = it.start;
            while at < it.end {
                let end = at + instruction(&self.code, at as usize).unwrap().len as u32;
                let start = code.len() as u32;
                let change = changes.get(next).filter(|it| it.at == at);
                match change {
                    Some(it) => {
                        code.extend_from_slice(&it.code[..it.len as usize]);
                        if let Some(it) = it.relocation {
                            relocations.push(Relocation { offset: start + it.offset, ..it });
                        }
                        next += 1;
                    }
                    None => code.extend_from_slice(&self.code[at as usize..end as usize]),
                }
                // Where the instruction starts now, if it is still there.
                let own = change.map_or(Some(start), |it| Some(start + it.inner? as u32));
                while row < self.relocations.len() && self.relocations[row].offset < end {
                    let it = self.relocations[row];
                    if let Some(own) = own {
                        relocations.push(Relocation { offset: own + it.offset - at, ..it });
                    }
                    row += 1;
                }
                while other < self.references.len() && self.references[other].at < end {
                    let it = self.references[other];
                    if let Some(own) = own {
                        references.push(Reference { at: own + it.at - at, from: own + end - at, ..it });
                    } else {
                        // Only what goes may have been a distance within the function.
                        assert!(code.len() as u32 == start);
                    }
                    other += 1;
                }
                at = end;
            }
            self.blocks[number].end = code.len() as u32;
        }
        assert!(next == changes.len() && row == self.relocations.len() && other == self.references.len());
        (self.code, self.relocations, self.references) = (code, relocations, references);
    }

    /// Drops the tests of the stack's limit, except those for more than `untested` bytes. Returns how many. Generic code computes the size of what it puts there, so
    /// its tests go only with all others.
    pub fn drop_tests(&mut self, untested: u32) -> usize {
        let mut tests: Vec<(u32, u32)> = Vec::new();
        for it in &self.blocks {
            let mut at = it.start;
            while at < it.end {
                let start = at as usize;
                at += instruction(&self.code, start).unwrap().len as u32;
                let code = &self.code[start..];
                // A small frame has only the last two of these: `lea rax, [rsp - bytes]`, `cmp rax, r15` and `jl`.
                let (bytes, compare) = match code {
                    [0x48, 0x8D, 0x44, 0x24, less, ..] => (0u32.wrapping_sub(*less as i8 as u32), 5),
                    [0x48, 0x8D, 0x84, 0x24, ..] => (0u32.wrapping_sub(word32(code, 4)), 8),
                    _ => (0, 0),
                };
                let left = if compare > 0 { 0xC7 } else { 0xE7 };
                let is_any = untested == u32::MAX && matches!(code, [0x49 | 0x4D, 0x3B, form, 0x0F, 0x8C, ..] if form & 0xC7 == 0xC7);
                if is_any || (bytes <= untested && code[compare..].starts_with(&[0x49, 0x3B, left, 0x0F, 0x8C])) {
                    at = (start + compare) as u32 + 9;
                    tests.push((start as u32, at));
                }
            }
        }
        self.edit(|_, at, _, _| tests.iter().any(|it| it.0 <= at && at < it.1));
        tests.len()
    }

    pub fn counter_count(&self) -> usize {
        self.blocks.len() + self.blocks.last().map_or(0, |it| it.branches as usize)
    }

    /// A number that most changes of the blocks change.
    pub fn shape(&self) -> u32 {
        let mut hash = 0u64;
        for it in &self.blocks {
            let (one, other) = match it.next {
                Next::Falls => (1, 0),
                Next::Jump(to) => (2, to),
                Next::Branch(condition, to) => (3 + condition as u32, to),
                Next::Stops => (0, it.table),
            };
            for word in [it.instructions, one, other] {
                hash = (hash.rotate_left(13) ^ word as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            }
        }
        (hash >> 32) as u32
    }

    /// Makes the copies that an order wants. A copy is for the block before it there, which falls into it where it jumped. Returns the order with
    /// numbers of blocks alone. No other change of the blocks may follow, as a copy shares its code with the first one.
    pub fn copy_blocks(&mut self, order: &[u32]) -> Vec<u32> {
        let mut plain: Vec<u32> = Vec::with_capacity(order.len());
        let originals = self.blocks.clone();
        for it in order {
            let number = it & NUMBER;
            if it & COPY == 0 {
                self.blocks[number as usize].is_turned = it & TURNED != 0;
                plain.push(number);
                continue;
            }
            if matches!(self.blocks[*plain.last().unwrap() as usize].next, Next::Stops) {
                // It has become a jump to another function (last.rs), and that was the end of this one.
                continue;
            }
            let copy = self.blocks.len() as u32;
            self.blocks.push(Block { is_turned: it & TURNED != 0, ..originals[number as usize] });
            let before = &mut self.blocks[*plain.last().unwrap() as usize];
            match &mut before.next {
                Next::Jump(to) if *to == number => *to = copy,
                Next::Branch(_, to) if *to == number && before.is_turned => *to = copy,
                Next::Falls | Next::Branch(_, _) if before.after == number => before.after = copy,
                other => panic!("a copy of {number} after {}, which goes on to {other:?} or {}", plain.last().unwrap(), before.after),
            }
            plain.push(copy);
        }
        plain
    }

    /// Writes the function with its blocks in this order, for each part. The first part with blocks starts with the entry. The tables
    /// and the constants go into the part `data`, which is `DATA`, or `HOT` if they stay behind the code.
    pub fn arrange(&self, orders: [&[u32]; PARTS], data: usize, counters: Option<Counters>) -> Parts {
        // Where each block is: its part, its position in it, and its offset.
        let mut places = vec![(PARTS, 0u32); self.blocks.len()];
        for part in 0..PARTS {
            for number in orders[part] {
                places[*number as usize].0 = part;
            }
        }
        let mut jumps: [Vec<[Option<Jump>; 2]>; PARTS] = Default::default();
        for part in 0..PARTS {
            for (i, number) in orders[part].iter().enumerate() {
                let next = orders[part].get(i + 1).copied();
                jumps[part].push(self.jumps(*number, next, part, &places, counters.is_some()));
            }
        }

        // Jumps start short, and grow until all reach.
        let mut lengths = [0u32; PARTS];
        for part in 0..PARTS {
            loop {
                let mut at = 0;
                for (number, own) in orders[part].iter().zip(&jumps[part]) {
                    places[*number as usize].1 = at;
                    at += self.length(*number, counters.is_some());
                    for it in own.iter().flatten() {
                        at += it.len() + if it.counter > 0 { COUNT.len() as u32 } else { 0 };
                    }
                }
                lengths[part] = at;
                let mut has_grown = false;
                for (number, own) in orders[part].iter().zip(&mut jumps[part]) {
                    let mut at = places[*number as usize].1 + self.length(*number, counters.is_some());
                    for it in own.iter_mut().flatten() {
                        at += it.len();
                        let distance = places[it.to as usize].1 as i64 - at as i64;
                        if !it.is_long && !(-128..128).contains(&distance) {
                            it.is_long = true;
                            has_grown = true;
                        }
                        at += if it.counter > 0 { COUNT.len() as u32 } else { 0 };
                    }
                }
                if !has_grown {
                    break;
                }
            }
        }
        let mut tables = Vec::new();
        for (_, rows) in &self.tables {
            tables.push(lengths[data]);
            lengths[data] += 4 * rows.len() as u32;
        }
        let pool = lengths[data].div_ceil(16) * 16;
        if !self.pool.is_empty() {
            lengths[data] = pool + self.pool.len() as u32;
        }
        let data = DataPlaces { part: data, tables, pool };

        let mut out = Parts { code: Default::default(), relocations: Default::default(), crossings: Vec::new() };
        for part in 0..PARTS {
            out.code[part].reserve(lengths[part] as usize);
            for (number, own) in orders[part].iter().zip(&jumps[part]) {
                self.write_block(*number, own, part, &places, &data, counters, &mut out);
            }
        }
        for ((_, rows), start) in self.tables.iter().zip(&data.tables) {
            for row in rows {
                let at = out.code[data.part].len() as u32;
                out.code[data.part].extend_from_slice(&[0; 4]);
                out.link(data.part, at, *start, places[*row as usize]);
            }
        }
        if !self.pool.is_empty() {
            out.code[data.part].resize(data.pool as usize, FILL);
            out.code[data.part].extend_from_slice(self.pool);
        }
        assert!((0..PARTS).all(|part| out.code[part].len() == lengths[part] as usize));
        out
    }

    /// The length of a block without its jumps.
    fn length(&self, number: u32, is_counted: bool) -> u32 {
        let it = &self.blocks[number as usize];
        it.end - it.start + if is_counted { COUNT.len() as u32 } else { 0 }
    }

    /// The jumps that take the block to where it goes on, if this one comes after it.
    fn jumps(&self, number: u32, next: Option<u32>, part: usize, places: &[(usize, u32)], is_counted: bool) -> [Option<Jump>; 2] {
        let jump = |condition: u8, to: u32| Some(Jump { condition, to, is_long: places[to as usize].0 != part, counter: 0 });
        let after = self.blocks[number as usize].after;
        match self.blocks[number as usize].next {
            Next::Stops => [None, None],
            Next::Falls if next == Some(after) => [None, None],
            Next::Falls => [jump(ALWAYS, after), None],
            Next::Jump(to) if next == Some(to) => [None, None],
            Next::Jump(to) => [jump(ALWAYS, to), None],
            Next::Branch(condition, to) => {
                if is_counted {
                    let counter = self.blocks.len() as u32 + self.blocks[number as usize].branches + 1;
                    let first = jump(condition, to).map(|it| Jump { counter, ..it });
                    return [first, if next == Some(after) { None } else { jump(ALWAYS, after) }];
                }
                let is_here = |block: u32| places[block as usize].0 == part;
                let is_turned = self.blocks[number as usize].is_turned || !is_here(to);
                if next == Some(after) {
                    [jump(condition, to), None]
                } else if next == Some(to) {
                    [jump(condition ^ 1, after), None]
                } else if is_here(after) && is_turned {
                    [jump(condition ^ 1, after), jump(ALWAYS, to)]
                } else {
                    [jump(condition, to), jump(ALWAYS, after)]
                }
            }
        }
    }

    fn write_block(
        &self,
        number: u32,
        jumps: &[Option<Jump>; 2],
        part: usize,
        places: &[(usize, u32)],
        data: &DataPlaces,
        counters: Option<Counters>,
        out: &mut Parts,
    ) {
        let it = &self.blocks[number as usize];
        assert!(places[number as usize] == (part, out.code[part].len() as u32));
        if let Some(counters) = counters {
            write_counter(counters, number, &mut out.code[part], &mut out.relocations[part]);
        }
        let start = out.code[part].len() as u32;
        out.code[part].extend_from_slice(&self.code[it.start as usize..it.end as usize]);
        let first = self.relocations.partition_point(|other| other.offset < it.start);
        for other in &self.relocations[first..] {
            if other.offset >= it.end {
                break;
            }
            out.relocations[part].push(Relocation { offset: other.offset - it.start + start, ..*other });
        }
        let first = self.references.partition_point(|other| other.at < it.start);
        for other in &self.references[first..] {
            if other.at >= it.end {
                break;
            }
            let to = match other.to {
                Place::Block(number) => places[number as usize],
                Place::Table(number) => (data.part, data.tables[number as usize]),
                Place::Pool => (data.part, data.pool.wrapping_sub(POOL_HEADER)),
            };
            out.link(part, other.at - it.start + start, other.from - it.start + start, to);
        }
        for it in jumps.iter().flatten() {
            let to = places[it.to as usize];
            let code = &mut out.code[part];
            if it.is_long {
                if it.condition == ALWAYS {
                    code.push(0xE9);
                } else {
                    code.extend_from_slice(&[0x0F, 0x80 + it.condition]);
                }
                code.extend_from_slice(&[0; 4]);
                let end = code.len() as u32;
                out.link(part, end - 4, end, to);
            } else {
                code.push(if it.condition == ALWAYS { 0xEB } else { 0x70 + it.condition });
                let distance = to.1 as i64 - (code.len() as i64 + 1);
                code.push(distance as i8 as u8);
            }
            if let (Some(counters), true) = (counters, it.counter > 0) {
                write_counter(counters, it.counter - 1, &mut out.code[part], &mut out.relocations[part]);
            }
        }
    }
}

impl Parts {
    /// Fills in a distance, or notes it if it leads to another part.
    fn link(&mut self, part: usize, at: u32, from: u32, to: (usize, u32)) {
        if to.0 == part {
            let distance = to.1.wrapping_sub(from);
            self.code[part][at as usize..at as usize + 4].copy_from_slice(&distance.to_le_bytes());
        } else {
            self.crossings.push(Crossing { part, at, from, to });
        }
    }
}
