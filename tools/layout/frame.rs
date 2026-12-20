//! Takes the bytes out of a function's frame that nothing in it uses.
//!
//! Rattle's optimizer moves a variable whose address was taken into registers, but the variable's place on the stack stays: 8 bytes for each, and those of all variables
//! that are in scope at once lie side by side, over all functions that were inlined. So more than half of the room for objects in our frames was for nothing,
//! and functions that call themselves needed twice the stack that clang's do.
//!
//! The machine code alone doesn't say which bytes these are: an object may be larger than what the function itself names of it. So a map comes with the program, from a
//! compiler that is Rattle's own except that it says what it takes in each frame (tools/frames/make.sh). With the objects known, the code tells the rest: an object
//! whose address it takes stays, and of all others stays what some instruction reads or writes. A map only fits the same input, and all that the code names has to agree
//! with it, or the function stays as it is.
//!
//! All positions here count from where `rsp` is as the function starts, so those in the frame are negative.

use crate::code::{Change, Function, Next, length};
use crate::object::Relocation;
use crate::polish::{Instruction, Kind, NONE, RSP, read};
use std::collections::{BTreeMap, HashMap};

const RBP: u8 = 5;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Object {
    from: i32,
    to: i32,
    /// It lies at a multiple of 16.
    is_aligned: bool,
}

/// What the compiler says of a function's frame.
#[derive(Clone)]
pub struct Map {
    /// How far the function lowers `rsp`.
    size: i32,
    /// Where the room for objects starts and ends. What the function hands to those that it calls lies below, and above are single values, and registers that it saves.
    room: (i32, i32),
    /// Those that the code may name.
    objects: Vec<Object>,
    /// An address may lie outside of the object that it is for, or be made of another object's, so all objects have to stay as far from each other as they are.
    is_outside: bool,
}

impl Map {
    /// Reads the lines of tools/frames/taken.rs, by the function's id.
    pub fn read_all(text: &str) -> HashMap<u64, Map> {
        let number = |word: &str| i32::from_str_radix(word, 16).ok();
        let one = |line: &str| {
            let words: Vec<&str> = line.split(' ').collect();
            let ["f", id, size, start, area, all, mark @ ..] = &words[..] else {
                return None;
            };
            let (size, start, area) = (number(size)?, number(start)?, number(area)?);
            let mut objects = Vec::new();
            for word in all.split('.').filter(|it| !it.is_empty()) {
                let (from, to) = word.trim_end_matches('+').split_once('-')?;
                objects.push(Object { from: start + number(from)? - size, to: start + number(to)? - size, is_aligned: word.ends_with('+') });
            }
            let id = u64::from_str_radix(id, 16).ok()?;
            Some((id, Map { size, room: (start - size, start + area - size), objects, is_outside: !mark.is_empty() }))
        };
        text.lines().filter_map(one).collect()
    }

    /// For two functions with the same code, of which one goes. Nothing, if they don't even have the same frame.
    pub fn join(mut self, other: &Map) -> Option<Map> {
        if self.size != other.size || self.room != other.room {
            return None;
        }
        self.objects.extend(&other.objects);
        self.objects.sort();
        self.objects.dedup();
        self.is_outside |= other.is_outside;
        Some(self)
    }
}

/// The bytes that go, from the lowest, each time from and to.
struct Gone(Vec<(i32, i32)>);

impl Gone {
    fn total(&self) -> i32 {
        self.0.iter().map(|it| it.1 - it.0).sum()
    }

    /// Where a position is after this, or nothing if it is one that goes. What lies right behind an object may be that object's end, and so it stays there.
    fn moved(&self, at: i32) -> Option<i32> {
        if self.0.iter().any(|it| it.0 < at && at < it.1) { None } else { Some(self.moved_up(at)) }
    }

    /// The same for each position. One that goes is where what was above it is now.
    fn moved_up(&self, at: i32) -> i32 {
        let up = self.0.iter().find(|it| it.0 < at && at < it.1).map_or(at, |it| it.1);
        up + self.0.iter().filter(|it| it.0 >= up).map(|it| it.1 - it.0).sum::<i32>()
    }
}

/// Why a function keeps its frame.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Refusal {
    /// It calls a place within itself, or changes `rsp` in a way that isn't known.
    Unknown,
    /// Its frame isn't the map's.
    Other,
    /// It takes the address of what is no object.
    Used,
    /// `rbp` may be the frame's second base there or not.
    Base,
}

/// What `rbp` is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Base {
    /// This place in the frame.
    At(i32),
    Other,
    /// It depends on the way.
    Either,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct State {
    /// How far `rsp` is below where it was.
    depth: i32,
    base: Base,
}

/// The general registers that an instruction names, apart from those of an address. It may say so of a vector register as well.
fn names(own: &[u8], register: u8) -> bool {
    let byte = |i: usize| own.get(i).copied().unwrap_or(0);
    let mut i = 0;
    while matches!(byte(i), 0x66 | 0xF2 | 0xF3 | 0xF0 | 0x2E | 0x3E | 0x64 | 0x65) {
        i += 1;
    }
    let mut rex = 0;
    if byte(i) & 0xF0 == 0x40 {
        rex = byte(i);
        i += 1;
    }
    let op = byte(i);
    i += 1;
    let mut third = NONE;
    // Some have a part of their number where others have a register.
    let is_number = matches!(op, 0x80..=0x83 | 0xC0 | 0xC1 | 0xC6 | 0xC7 | 0xD0..=0xD3 | 0xF6 | 0xF7 | 0xFE | 0xFF) || op == 0x0F && matches!(byte(i), 0x18 | 0x1F | 0xAE | 0xBA | 0xC7);
    if op == 0xC5 || op == 0xC4 {
        // The bits are the other way round here.
        let high = if op == 0xC5 { !byte(i) >> 5 & 4 } else { !byte(i) >> 5 & 7 };
        let table = if op == 0xC5 { 1 } else { byte(i) & 31 };
        i += if op == 0xC5 { 0 } else { 1 };
        rex = high;
        if table > 1 {
            third = !byte(i) >> 3 & 15;
        }
        i += 2;
    } else if op == 0x0F {
        let op = byte(i);
        i += 1;
        match op {
            0x38 | 0x3A => i += 1,
            0xC8..=0xCF => return op & 7 | (rex & 1) << 3 == register,
            _ => {}
        }
    } else if matches!(op, 0x50..=0x5F | 0x90..=0x97 | 0xB0..=0xBF) {
        return op & 7 | (rex & 1) << 3 == register;
    }
    let form = byte(i);
    let first = if is_number { NONE } else { form >> 3 & 7 | (rex & 4) << 1 };
    let second = if form >> 6 == 3 { form & 7 | (rex & 1) << 3 } else { NONE };
    first == register || second == register || third == register
}

fn writes(it: &Instruction) -> bool {
    matches!(
        it.kind,
        Kind::Move | Kind::Constant | Kind::Extend | Kind::Address | Kind::Math(_) | Kind::Shift(_) | Kind::Single(_) | Kind::Multiply | Kind::Choose | Kind::Set | Kind::Compute | Kind::Pop
    )
}

/// How much an instruction lowers `rsp`, if it is one that only does that.
fn lowers(it: &Instruction) -> Option<i32> {
    match it.kind {
        Kind::Push if it.memory.is_none() => Some(8),
        Kind::Pop if it.memory.is_none() && it.to != RSP => Some(-8),
        Kind::Address if it.to == RSP => match it.memory {
            Some(memory) if memory.base == RSP && memory.index == NONE && it.width == 8 => Some(-memory.offset),
            _ => None,
        },
        Kind::Math(number @ (0 | 5)) if it.to == RSP && it.has_constant && it.memory.is_none() && it.width == 8 => {
            Some(if number == 0 { -it.constant as i32 } else { it.constant as i32 })
        }
        _ => None,
    }
}

fn step(own: &[u8], it: &Instruction, state: &mut State) -> Result<(), Refusal> {
    if let Some(bytes) = lowers(it) {
        state.depth += bytes;
        if it.kind == Kind::Pop && it.to == RBP {
            state.base = Base::Other;
        }
        return Ok(());
    }
    let is_known = it.kind != Kind::Other;
    if if is_known { writes(it) && it.to == RSP } else { names(own, RSP) } {
        return Err(Refusal::Unknown);
    }
    if matches!(it.kind, Kind::Push | Kind::Pop) && it.memory.is_some_and(|it| it.base == RSP) {
        return Err(Refusal::Unknown);
    }
    if is_known && writes(it) && it.to == RBP {
        state.base = match it.memory {
            Some(memory) if it.kind == Kind::Address && memory.base == RSP && memory.index == NONE && it.width == 8 => Base::At(memory.offset - state.depth),
            _ => Base::Other,
        };
    } else if !is_known && names(own, RBP) && state.base != Base::Other {
        state.base = Base::Either;
    }
    Ok(())
}

fn successors(function: &Function, block: usize) -> Vec<u32> {
    let it = &function.blocks[block];
    match it.next {
        Next::Falls => vec![block as u32 + 1],
        Next::Jump(to) => vec![to],
        Next::Branch(_, to) => vec![block as u32 + 1, to],
        Next::Stops if it.table > 0 => function.tables[it.table as usize - 1].1.clone(),
        Next::Stops => Vec::new(),
    }
}

/// What holds where each block starts, or nothing if no way leads there.
fn states(function: &Function) -> Result<Vec<Option<State>>, Refusal> {
    let mut all: Vec<Option<State>> = vec![None; function.blocks.len()];
    all[0] = Some(State { depth: 0, base: Base::Other });
    let mut open = vec![0u32];
    while let Some(number) = open.pop() {
        let mut state = all[number as usize].unwrap();
        let block = &function.blocks[number as usize];
        let mut at = block.start;
        while at < block.end {
            let end = at + length(&function.code, at as usize) as u32;
            let it = read(&function.code, at, end);
            step(&function.code[at as usize..end as usize], &it, &mut state)?;
            at = end;
        }
        for next in successors(function, number as usize) {
            let old = &mut all[next as usize];
            let new = match *old {
                None => state,
                Some(old) if old.depth != state.depth => return Err(Refusal::Unknown),
                Some(old) if old.base != state.base => State { base: Base::Either, ..old },
                Some(old) => old,
            };
            if *old != Some(new) {
                *old = Some(new);
                open.push(next);
            }
        }
    }
    Ok(all)
}

/// What a vector instruction or one that isn't known goes to: how many bytes at most, and whether at a multiple of 16 only.
fn reach(own: &[u8], it: &Instruction) -> Result<(i32, bool), Refusal> {
    let byte = |i: usize| own.get(i).copied().unwrap_or(0);
    let op = byte((it.form as usize).wrapping_sub(1));
    let (mut i, mut prefix) = (0, 0);
    while matches!(byte(i), 0x66 | 0xF2 | 0xF3 | 0xF0 | 0x2E | 0x3E | 0x64 | 0x65) {
        prefix = match byte(i) { 0x66 if prefix == 0 => 1, 0xF3 => 2, 0xF2 => 3, _ => prefix };
        i += 1;
    }
    let is_new = matches!(byte(i), 0xC4 | 0xC5);
    let (mut table, mut whole) = (0, 16);
    if is_new {
        table = if byte(i) == 0xC5 { 1 } else { byte(i + 1) & 31 };
        let last = byte(i + if byte(i) == 0xC5 { 1 } else { 2 });
        prefix = last & 3;
        whole = if last & 4 != 0 { 32 } else { 16 };
    } else {
        i += usize::from(byte(i) & 0xF0 == 0x40);
        if byte(i) == 0x0F {
            table = match byte(i + 1) { 0x38 => 2, 0x3A => 3, _ => 1 };
        }
    }
    let bytes = match (table, op) {
        // They save the state of a processor.
        (0, 0xD9 | 0xDD) | (1, 0xAE | 0xC7) if !is_new => return Err(Refusal::Unknown),
        (1, 0x10 | 0x11 | 0x2A | 0x2C | 0x2D | 0x51..=0x53 | 0x58..=0x5A | 0x5C..=0x5F | 0xC2) if prefix > 1 => 4 * (prefix as i32 - 1),
        (1, 0x12 | 0x13 | 0x16 | 0x17) if prefix < 2 => 8,
        (1, 0x2E | 0x2F | 0x6E | 0xD6) => 8,
        (1, 0x7E) if prefix > 0 => 8,
        (2, 0x20..=0x25 | 0x30..=0x35) => whole / 2,
        (2, 0x18 | 0x19 | 0x58 | 0x59 | 0x78 | 0x79) => 8,
        _ => whole,
    };
    let is_aligned = match (table, op) {
        (1, 0x28 | 0x29 | 0x2B | 0xE7) | (2, 0x2A) => true,
        (1, 0x6F | 0x7F) => prefix == 1,
        (1, 0x10 | 0x11) => false,
        _ => !is_new && bytes == 16,
    };
    Ok((bytes, is_aligned))
}

/// Which of the frame's units of 8 bytes stay.
struct Units<'a> {
    map: &'a Map,
    is_used: Vec<bool>,
    is_aligned: Vec<bool>,
}

impl Units<'_> {
    fn new(map: &Map) -> Units {
        let count = map.size as usize / 8;
        let mut it = Units { map, is_used: vec![false; count], is_aligned: vec![false; count] };
        // Who gets it may read more of that than was written.
        it.keep(-map.size, map.room.0);
        it
    }

    fn keep(&mut self, from: i32, to: i32) {
        let unit = |at: i32| ((at + self.map.size).max(0) as usize / 8).min(self.is_used.len());
        let (first, last) = (unit(from), unit(to + 7));
        self.is_used[first..last].fill(true);
    }

    /// Someone gets this address, or adds an index to it.
    fn take(&mut self, place: i32) -> Result<(), Refusal> {
        if place >= 0 || place < self.map.room.0 {
            return Ok(());
        }
        let map = self.map;
        let mut is_known = false;
        for it in map.objects.iter().filter(|it| map.is_outside || (it.from..=it.to).contains(&place)) {
            is_known = true;
            self.keep(it.from, it.to);
            if it.is_aligned {
                self.is_aligned[(it.from + map.size) as usize / 8] = true;
            }
        }
        if map.is_outside {
            // It may be for any of them, so they all stay as far from each other as they are.
            self.keep(map.objects.iter().map(|it| it.from).min().unwrap_or(0), map.objects.iter().map(|it| it.to).max().unwrap_or(0));
        }
        if is_known { Ok(()) } else { Err(Refusal::Used) }
    }

    /// What goes, so that each thing at a multiple of 16 still is at one, and `rsp` as well.
    fn gone(&self) -> Gone {
        let mut gone: Vec<i32> = Vec::new();
        for i in (0..self.is_used.len()).rev() {
            if !self.is_used[i] {
                gone.push(8 * i as i32 - self.map.size);
            }
            if (self.is_aligned[i] || i == 0) && gone.len() % 2 == 1 {
                gone.pop();
            }
        }
        let mut ranges: Vec<(i32, i32)> = Vec::new();
        for from in gone.into_iter().rev() {
            match ranges.last_mut() {
                Some(last) if last.1 == from => last.1 += 8,
                _ => ranges.push((from, from + 8)),
            }
        }
        Gone(ranges)
    }
}

/// Goes through all instructions that some way leads to, with what holds before each.
fn walk(function: &Function, states: &[Option<State>], mut visit: impl FnMut(u32, u32, &Instruction, State, State) -> Result<(), Refusal>) -> Result<(), Refusal> {
    for (block, start) in function.blocks.iter().zip(states) {
        let Some(mut state) = *start else {
            continue;
        };
        let mut at = block.start;
        while at < block.end {
            let end = at + length(&function.code, at as usize) as u32;
            let it = read(&function.code, at, end);
            let before = state;
            step(&function.code[at as usize..end as usize], &it, &mut state)?;
            visit(at, end, &it, before, state)?;
            at = end;
        }
    }
    Ok(())
}

/// As a number and not as the base of an address, `rbp` can only be the address of something.
fn is_number(own: &[u8], it: &Instruction) -> bool {
    let is_new = it.kind == Kind::Address && it.to == RBP || writes(it) && it.to == RBP && it.from != RBP;
    lowers(it).is_none() && !is_new && it.kind != Kind::Vector && names(own, RBP)
}

fn units<'a>(function: &Function, map: &'a Map, states: &[Option<State>]) -> Result<Units<'a>, Refusal> {
    let mut units = Units::new(map);
    let mut deepest = 0;
    walk(function, states, |at, end, it, before, after| {
        let own = &function.code[at as usize..end as usize];
        deepest = deepest.max(after.depth);
        if let Some(bytes) = lowers(it) {
            if matches!(it.kind, Kind::Push | Kind::Pop) {
                let top = -before.depth.max(after.depth);
                units.keep(top, top + bytes.abs());
            }
            return Ok(());
        }
        if let (Base::At(place), true) = (before.base, is_number(own, it)) {
            units.take(place)?;
        }
        let Some(memory) = it.memory.filter(|it| it.base == RSP || it.base == RBP && before.base != Base::Other) else {
            return Ok(());
        };
        let base = match before.base {
            _ if memory.base == RSP => -before.depth,
            Base::At(place) => place,
            _ => return Err(Refusal::Base),
        };
        let place = base + memory.offset;
        if it.kind == Kind::Address || memory.index != NONE {
            return if it.kind == Kind::Address && it.to == RBP && memory.index == NONE { Ok(()) } else { units.take(place) };
        }
        let (bytes, is_aligned) = if matches!(it.kind, Kind::Vector | Kind::Other) { reach(own, it)? } else { (it.width as i32, false) };
        if place < 0 && place + bytes > -map.size {
            units.keep(place, place + bytes);
            if is_aligned {
                units.is_aligned[(place + map.size) as usize / 8] = true;
            }
        }
        Ok(())
    })?;
    if deepest != map.size { Err(Refusal::Other) } else { Ok(units) }
}

/// The instruction with another distance in its address, which counts from `base`.
fn with_distance(own: &[u8], form: usize, base: u8, distance: i32) -> Vec<u8> {
    let (mode, low) = (own[form] >> 6, own[form] & 7);
    let mut address = form + 1;
    let mut new = own[..address].to_vec();
    if low == 4 {
        new.push(own[address]);
        address += 1;
    }
    let old = [0, 1, 4][mode as usize];
    let mode = if distance == 0 && base & 7 != RBP { 0 } else if (-128..128).contains(&distance) { 1 } else { 2 };
    new[form] = own[form] & 0x3F | mode << 6;
    match mode {
        0 => {}
        1 => new.push(distance as u8),
        _ => new.extend_from_slice(&distance.to_le_bytes()),
    }
    new.extend_from_slice(&own[address + old..]);
    new
}

/// What was done and what wasn't.
#[derive(Default)]
pub struct Sums {
    functions: usize,
    bytes: i64,
    refused: BTreeMap<Refusal, (usize, i64)>,
    /// Some that take the address of what is no object.
    names: Vec<String>,
}

impl Sums {
    /// Whether it changed the function.
    pub fn shrink(&mut self, function: &mut Function, map: Option<&Map>, name: &[u8]) -> bool {
        let Some(map) = map else {
            return false;
        };
        match shrink(function, map) {
            Ok(0) => false,
            Ok(bytes) => {
                (self.functions, self.bytes) = (self.functions + 1, self.bytes + bytes as i64);
                true
            }
            Err(why) => {
                let sum = self.refused.entry(why).or_default();
                *sum = (sum.0 + 1, sum.1 + map.size as i64);
                if why == Refusal::Used && self.names.len() < 8 {
                    self.names.push(String::from_utf8_lossy(name).to_string());
                }
                false
            }
        }
    }
}

impl std::fmt::Display for Sums {
    fn fmt(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(out, "{} functions have {} bytes less in their frames; not done:", self.functions, self.bytes)?;
        for (why, (functions, bytes)) in &self.refused {
            write!(out, " {why:?} {functions} ({bytes} bytes)")?;
        }
        if !self.names.is_empty() {
            write!(out, "; they take the address of what is no object: {}", self.names.join(", "))?;
        }
        Ok(())
    }
}

/// Takes all bytes out of the function's frame that nothing uses.
pub fn shrink(function: &mut Function, map: &Map) -> Result<i32, Refusal> {
    if function.calls_itself_inside() {
        return Err(Refusal::Unknown);
    }
    let states = states(function)?;
    let units = units(function, map, &states)?;
    let gone = units.gone();
    let total = gone.total();
    if total == 0 {
        return Ok(0);
    }
    // How far all objects move, if they do that together.
    let together = map.is_outside.then(|| map.objects.first().map_or(0, |it| gone.moved_up(it.from) - it.from));
    let mut changes: Vec<Change> = Vec::new();
    let mut row = 0;
    // How deep it is after this, where it was at `depth`.
    let deep = |depth: i32| Some(-gone.moved(-depth)?);
    walk(function, &states, |at, end, it, before, after| {
        while row < function.relocations.len() && function.relocations[row].offset < at {
            row += 1;
        }
        let own = &function.code[at as usize..end as usize];
        let new = if let Some(bytes) = lowers(it) {
            let new = deep(after.depth).ok_or(Refusal::Other)? - deep(before.depth).ok_or(Refusal::Other)?;
            if new == bytes {
                return Ok(());
            }
            // Who waits for the flags isn't known here, so it stays an address.
            match it.kind {
                _ if new == 0 => Vec::new(),
                Kind::Math(_) => math(new),
                _ => with_distance(&[0x48, 0x8D, 0x64, 0x24, 0], 2, RSP, -new),
            }
        } else {
            let Some(memory) = it.memory.filter(|it| it.base == RSP || it.base == RBP && before.base != Base::Other) else {
                return Ok(());
            };
            let (base, new_base) = match before.base {
                _ if memory.base == RSP => (-before.depth, -deep(before.depth).ok_or(Refusal::Other)?),
                Base::At(place) => (place, gone.moved_up(place)),
                _ => return Err(Refusal::Base),
            };
            let place = base + memory.offset;
            let new = if it.kind == Kind::Address && it.to == RBP && memory.index == NONE {
                Some(gone.moved_up(place))
            } else if let (Some(bytes), true) = (together, (it.kind == Kind::Address || memory.index != NONE) && (map.room.0..0).contains(&place)) {
                Some(place + bytes)
            } else {
                gone.moved(place)
            };
            let new = new.ok_or(Refusal::Used)? - new_base;
            if new == memory.offset {
                return Ok(());
            }
            with_distance(own, it.form as usize, memory.base, new)
        };
        let relocation = function.relocations.get(row).filter(|it| it.offset < end).map(|it| Relocation { offset: new.len() as u32 - (end - it.offset), ..*it });
        changes.push(Change::new(at, &new, relocation));
        Ok(())
    })?;
    function.replace(&changes);
    Ok(total)
}

/// `sub rsp, n`, or `add rsp, -n`
fn math(lowered: i32) -> Vec<u8> {
    let (form, by) = if lowered > 0 { (0xEC, lowered) } else { (0xC4, -lowered) };
    let mut code = vec![0x48, if by < 128 { 0x83 } else { 0x81 }, form];
    code.extend_from_slice(&by.to_le_bytes()[..if by < 128 { 1 } else { 4 }]);
    code
}
