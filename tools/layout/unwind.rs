//! Says for each instruction of a finished program where the caller's frame is, in the form that C++ compilers use (DWARF's call frame information, sections `.eh_frame` and `.eh_frame_hdr`).
//! With it `backtrace()`, which V8's report of a crash calls, gdb and perf find the callers of our functions. Rattle writes none of it.
//!
//! It follows each function's machine code along its jumps from what is so at the start of all functions: the return address is where rsp points, and rbx, rbp and r12 to r15 have what the
//! caller had in them. At the end of each way this must be so again, which shows that nothing was misunderstood on it. What isn't as it should be is counted as odd.
//!
//! The tables lie behind the program in a segment of their own. No byte that was there before changes but in the lists of segments and sections and the notes, and nobody reads the tables while all goes
//! well. Those of the C library and the other libraries go there, too, since readers expect one table for a program.

use crate::code::{self, FILL, Flow, Instruction, loads_row};
use crate::object::{word32, word64};
use std::collections::HashMap;
use std::ops::Range;

const RAX: u8 = 0;
const RCX: u8 = 1;
const RDX: u8 = 2;
const RBX: u8 = 3;
const RSP: u8 = 4;
const RBP: u8 = 5;
const NONE: u8 = 16;
/// What a function has to give back as it was, and the numbers that DWARF has for these registers.
const SAVED: [u8; 6] = [RBX, RBP, 12, 13, 14, 15];
const NUMBERS: [u8; 6] = [3, 6, 12, 13, 14, 15];
const RETURN: u8 = 16;
/// So many bytes below rsp belong to the function, also when a signal comes.
const BELOW: i32 = 128;

/// A place on the stack, or that a register has: counted from the place above the return address (`Frame`), or from where rsp was right after it was rounded or moved
/// to another stack (`Round`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Place {
    Unknown,
    Frame(i32),
    Round(i32),
}

impl Place {
    fn plus(self, more: i32) -> Place {
        match self {
            Place::Unknown => Place::Unknown,
            Place::Frame(at) => Place::Frame(at + more),
            Place::Round(at) => Place::Round(at + more),
        }
    }
}

/// What is known before an instruction.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct State {
    /// What rsp is.
    stack: Place,
    /// What rbp is, if that is a place on the stack.
    base: Place,
    /// While the stack is being rounded, or left for another one: a register that has what rsp was before, and what that is.
    copy: (u8, i32),
    /// Where the new frame has this, and what it is.
    old: Option<(i32, i32)>,
    /// A bit for each register of `SAVED` that has what the caller had in it.
    has: u8,
    /// Where on the stack that is.
    kept: [Place; 6],
}

const START: State = State { stack: Place::Frame(-8), base: Place::Unknown, copy: (NONE, 0), old: None, has: 63, kept: [Place::Unknown; 6] };

/// How to find the place above the return address.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    /// So far above this register, by DWARF's number.
    Above(u8, i32),
    /// So far above what is in memory so far above rsp.
    AboveOld(i32, i32),
    None,
}

/// An instruction without its prefixes: the bits of the registers' numbers, the operation (with 0x0F and such before it as `map`), and where the byte with the registers is.
struct Form<'a> {
    code: &'a [u8],
    rex: u8,
    map: u8,
    op: u8,
    at: usize,
    /// Its registers by that byte. `second` is `NONE` for memory.
    first: u8,
    second: u8,
    /// The third register of those with a VEX prefix.
    third: u8,
    /// Whether it has the prefix F3, or F2.
    has_repeat: bool,
    has_other_repeat: bool,
    /// Whether it has the prefix 66: two bytes in place of four.
    is_short: bool,
    /// How long its vectors are.
    width: i32,
}

/// `map` of the instructions with a VEX prefix, plus which.
const VEX: u8 = 16;

impl<'a> Form<'a> {
    fn new(code: &'a [u8]) -> Form<'a> {
        let byte = |i: usize| code.get(i).copied().unwrap_or(0);
        let (mut i, mut has_repeat, mut has_other_repeat, mut is_short, mut width) = (0, false, false, false, 16);
        while matches!(byte(i), 0x66 | 0x67 | 0xF2 | 0xF3 | 0xF0 | 0x2E | 0x3E | 0x64 | 0x65) {
            has_repeat |= byte(i) == 0xF3;
            has_other_repeat |= byte(i) == 0xF2;
            is_short |= byte(i) == 0x66;
            i += 1;
        }
        let mut rex = 0;
        if byte(i) & 0xF0 == 0x40 {
            rex = byte(i);
            i += 1;
        }
        let (mut map, mut op, mut third) = (0, byte(i), NONE);
        i += 1;
        if op == 0x62 {
            // Four bytes before the operation, for the registers of 64 bytes.
            (map, rex) = (VEX + (byte(i) & 7), 0x40 | !byte(i) >> 5 & 7);
            third = !byte(i + 1) >> 3 & 15;
            (has_repeat, has_other_repeat) = (byte(i + 1) & 3 == 2, byte(i + 1) & 3 == 3);
            width = 16 << (byte(i + 2) >> 5 & 3);
            op = byte(i + 3);
            i += 4;
        } else if op == 0xC5 || op == 0xC4 {
            // The bits are the other way round here.
            (map, rex) = if op == 0xC5 { (VEX + 1, 0x40 | !byte(i) >> 5 & 4) } else { (VEX + (byte(i) & 31), 0x40 | !byte(i) >> 5 & 7) };
            i += usize::from(op == 0xC4);
            third = !byte(i) >> 3 & 15;
            (has_repeat, has_other_repeat) = (byte(i) & 3 == 2, byte(i) & 3 == 3);
            width = 16 << (byte(i) >> 2 & 1);
            op = byte(i + 1);
            i += 2;
        } else if op == 0x0F {
            (map, op) = (1, byte(i));
            i += 1;
            if op == 0x38 || op == 0x3A {
                (map, op) = (if op == 0x38 { 2 } else { 3 }, byte(i));
                i += 1;
            }
        }
        let form = byte(i);
        let first = form >> 3 & 7 | (rex & 4) << 1;
        let second = if form >> 6 == 3 { form & 7 | (rex & 1) << 3 } else { NONE };
        Form { code, rex, map, op, at: i, first, second, third, has_repeat, has_other_repeat, is_short, width }
    }

    fn is_wide(&self) -> bool {
        self.rex & 8 != 0
    }

    fn digit(&self) -> u8 {
        self.first & 7
    }

    /// The register that the operation itself names.
    fn own(&self) -> u8 {
        self.op & 7 | (self.rex & 1) << 3
    }

    /// The registers that it writes, but for those that belong to nobody over a call, apart from an instruction's own.
    fn written(&self) -> [u8; 2] {
        // Without a prefix these four are the second bytes of rax, rcx, rdx and rbx.
        let byte_of = |register: u8| if self.rex == 0 && (4..8).contains(&register) { register - 4 } else { register };
        let (first, second, digit) = (self.first, self.second, self.digit());
        let one = match (self.map, self.op) {
            (0, 0x38..=0x3D) => NONE,
            (0, op @ 0x00..=0x3F) => match op & 7 {
                0 => byte_of(second),
                1 => second,
                2 => byte_of(first),
                3 => first,
                _ => RAX,
            },
            (0, 0x63 | 0x69 | 0x6B | 0x8B | 0x8D) => first,
            (0, 0x8A) => byte_of(first),
            (0, 0x80 | 0xF6 | 0xFE) if self.op == 0x80 && digit == 7 || self.op == 0xF6 && !(2..4).contains(&digit) || self.op == 0xFE && digit > 1 => NONE,
            (0, 0x81 | 0x83) if digit == 7 => NONE,
            (0, 0xF7) if !(2..4).contains(&digit) => NONE,
            (0, 0xFF) if digit > 1 => NONE,
            (0, 0x80 | 0x88 | 0xC0 | 0xC6 | 0xD0 | 0xD2 | 0xF6 | 0xFE) => byte_of(second),
            (0, 0x81 | 0x83 | 0x89 | 0x8F | 0xC1 | 0xC7 | 0xD1 | 0xD3 | 0xF7 | 0xFF) => second,
            (0, 0x86) => return [byte_of(first), byte_of(second)],
            (0, 0x87) => return [first, second],
            (0, 0x91..=0x97) => self.own(),
            (0, 0x90) if self.rex & 1 != 0 => self.own(),
            (0, 0xB0..=0xB7) => byte_of(self.own()),
            (0, 0xB8..=0xBF) => self.own(),
            (1, 0x2C | 0x2D | 0x40..=0x50 | 0xAF | 0xB6..=0xB8 | 0xBC..=0xBF | 0xC5 | 0xD7) => first,
            (1, 0x7E) if !self.has_repeat => second,
            (1, 0x90..=0x9F | 0xB0) => byte_of(second),
            (1, 0xBA) if digit < 5 => NONE,
            (1, 0xA4 | 0xA5 | 0xAB | 0xAC | 0xAD | 0xB1 | 0xB3 | 0xBA | 0xBB | 0xC7) => second,
            (1, 0xC0) => return [byte_of(first), byte_of(second)],
            (1, 0xC1) => return [first, second],
            (1, 0xC8..=0xCF) => self.own(),
            (1, 0xA2) => RBX,
            (2, 0xF0) => first,
            (2, 0xF1) if self.code.contains(&0xF2) => first,
            (3, 0x14..=0x17) => second,
            (17, 0x2C | 0x2D | 0x50 | 0x78 | 0x79 | 0x93 | 0xC5 | 0xD7) => first,
            (17, 0x7E) if !self.has_repeat => second,
            (18, 0xF3) => self.third,
            (18, 0xF6) => return [first, self.third],
            (18, 0xF2 | 0xF5 | 0xF7) | (19, 0xF0) => first,
            (19, 0x14..=0x17) => second,
            _ => NONE,
        };
        [one, NONE]
    }

    /// So many bytes it writes to the place that its operand names, if that is one in memory.
    fn stored(&self) -> i32 {
        let digit = self.digit();
        let is_byte = match (self.map, self.op) {
            (0, 0x00..=0x37) if self.op & 7 < 2 => self.op & 1 == 0,
            (0, 0x80 | 0x81 | 0x83) if digit != 7 => self.op == 0x80,
            (0, 0xF6 | 0xF7) if (2..4).contains(&digit) => self.op == 0xF6,
            (0, 0xFE | 0xFF) if digit < 2 => self.op == 0xFE,
            (0, 0x86..=0x89 | 0xC0 | 0xC1 | 0xC6 | 0xC7 | 0xD0..=0xD3) => self.op & 1 == 0,
            (0, 0x8F) => return 8,
            (1, 0x90..=0x9F) => true,
            (1, 0xB0 | 0xB1 | 0xC0 | 0xC1) => self.op & 1 == 0,
            (1, 0xA4 | 0xA5 | 0xAB | 0xAC | 0xAD | 0xB3 | 0xBB | 0xC3) => false,
            (1, 0xBA) if digit > 4 => false,
            (1, 0xC7) if digit == 1 => return if self.is_wide() { 16 } else { 8 },
            (1 | 17, 0x13 | 0x17 | 0xD6) => return 8,
            (1 | 17, 0x7E) if !self.has_repeat => return if self.is_wide() { 8 } else { 4 },
            // One number, or the whole register.
            (1 | 17, 0x11) if self.is_one() => return if self.has_repeat { 4 } else { 8 },
            (1 | 17, 0x11 | 0x29 | 0x2B | 0x7F | 0xE7) | (18, 0x2E | 0x2F | 0x8E) => return self.width,
            (3 | 19, 0x14..=0x17) => return [1, 2, 8, 4][self.op as usize & 3],
            (19, 0x19 | 0x39) => return 16,
            _ => return 0,
        };
        if is_byte { 1 } else if self.is_wide() { 8 } else if self.is_short { 2 } else { 4 }
    }

    /// Whether an operation of vectors is one of the first number in it.
    fn is_one(&self) -> bool {
        self.has_repeat || self.has_other_repeat
    }
}

/// Reads one instruction, also those that only the libraries have.
fn instruction(code: &[u8], at: usize) -> Option<Instruction> {
    let byte = |i: usize| code.get(at + i).copied().unwrap_or(0);
    let plain = |len: usize, flow: Flow| Some(Instruction { len, flow, distance: 0, data: 0 });
    match (byte(0), byte(1), byte(2)) {
        // This stops the program, and nothing else.
        (0x67, 0x0F, 0xB9) => plain(code::instruction(code, at + 1)?.len + 1, Flow::Stop),
        // The linker writes this byte before a call that was longer before.
        (0x67, ..) => {
            let it = code::instruction(code, at + 1)?;
            Some(Instruction { len: it.len + 1, data: if it.data > 0 { it.data + 1 } else { 0 }, ..it })
        }
        (0xC9, ..) => plain(1, Flow::On),
        (0x0F, 0x01, form) if form >> 6 == 3 => plain(3, Flow::On),
        (0x62, prefix, _) => {
            let (map, op, form) = (prefix & 7, byte(4), byte(5));
            let (kind, low) = (form >> 6, form & 7);
            let has_index = kind != 3 && low == 4;
            let far = match kind {
                1 => 1,
                2 => 4,
                0 if low == 5 || has_index && byte(6) & 7 == 5 => 4,
                _ => 0,
            };
            let constant = usize::from(map == 3 || map == 1 && matches!(op, 0x70..=0x73 | 0xC2 | 0xC4..=0xC6));
            plain(6 + usize::from(has_index) + far + constant, Flow::On)
        }
        _ => code::instruction(code, at),
    }
}

fn number_of(register: u8) -> Option<usize> {
    SAVED.iter().position(|it| *it == register)
}

impl State {
    fn way(&self) -> Way {
        const DWARF: [u8; 16] = [0, 2, 1, 3, 7, 6, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15];
        match (self.stack, self.old, self.base) {
            (Place::Frame(at), ..) => Way::Above(DWARF[RSP as usize], -at),
            (Place::Round(at), Some((place, copy)), _) => Way::AboveOld(place - at, -copy),
            (_, _, Place::Frame(at)) => Way::Above(DWARF[RBP as usize], -at),
            _ if self.copy.0 != NONE => Way::Above(DWARF[self.copy.0 as usize], -self.copy.1),
            _ => Way::None,
        }
    }

    /// A register goes to this place on the stack.
    fn store(&mut self, register: u8, at: Place) {
        let own = number_of(register).filter(|i| self.has >> i & 1 != 0).map(|i| (i, self.kept[i]));
        self.overwrite(at, 8);
        if let Some((i, before)) = own {
            // It may be stored again by code that doesn't care what is in it.
            self.kept[i] = if before == Place::Unknown { at } else { before };
        }
    }

    /// So many bytes from this place on get something else. Where a function can't come back any more, as in a loop without an end, nobody needs what the caller had in a register, and the
    /// compiler takes its place for other things.
    fn overwrite(&mut self, at: Place, size: i32) {
        let is_hit = |it: Place| match (at, it) {
            (Place::Frame(at), Place::Frame(it)) | (Place::Round(at), Place::Round(it)) => at < it + 8 && it < at + size,
            _ => false,
        };
        for it in &mut self.kept {
            if is_hit(*it) {
                *it = Place::Unknown;
            }
        }
        if self.old.is_some_and(|(place, _)| is_hit(Place::Round(place))) {
            self.old = None;
        }
    }

    /// While a function runs that is called here, all below rsp is its own.
    fn lose_below(&mut self) {
        let is_below = |it: Place| match (it, self.stack) {
            (Place::Frame(at), Place::Frame(stack)) | (Place::Round(at), Place::Round(stack)) => at < stack,
            _ => false,
        };
        for it in &mut self.kept {
            if is_below(*it) {
                *it = Place::Unknown;
            }
        }
    }

    /// A register gets something else.
    fn write(&mut self, register: u8) {
        if let Some(i) = number_of(register) {
            self.has &= !(1 << i);
        }
        if register == RBP {
            self.base = Place::Unknown;
        }
        if register == RSP {
            (self.stack, self.old) = (Place::Unknown, None);
        }
        if register == self.copy.0 {
            self.copy = (NONE, 0);
        }
    }

    /// A register gets what is at this place.
    fn load(&mut self, register: u8, at: Place) {
        let old = match (self.old, at) {
            (Some((place, copy)), Place::Round(at)) if place == at => Place::Frame(copy),
            _ => Place::Unknown,
        };
        self.write(register);
        if let Some(i) = number_of(register).filter(|i| at != Place::Unknown && self.kept[*i] == at) {
            self.has |= 1 << i;
        }
        if register == RSP {
            self.stack = old;
        }
    }

    /// The place that an instruction's operand names, if that is on the stack.
    fn address(&self, it: &Form) -> Place {
        let byte = |i: usize| it.code.get(i).copied().unwrap_or(0);
        let (kind, low) = (byte(it.at) >> 6, byte(it.at) & 7);
        let (base, i) = match low {
            4 if byte(it.at + 1) & 0x3F == 0x24 && it.rex & 3 == 0 => (self.stack, it.at + 2),
            5 if kind != 0 && it.rex & 1 == 0 => (self.base, it.at + 1),
            _ => return Place::Unknown,
        };
        match kind {
            0 => base,
            1 => base.plus(byte(i) as i8 as i32),
            2 => base.plus(word32(it.code, i) as i32),
            _ => Place::Unknown,
        }
    }

    /// What the instruction changes.
    fn step(&mut self, code: &[u8]) {
        let it = Form::new(code);
        let (first, second, digit) = (it.first, it.second, it.digit());
        let is_register = second != NONE;
        let stored = if is_register { 0 } else { it.stored() };
        if stored > 0 && !(it.map == 0 && it.op == 0x89 && it.is_wide()) {
            self.overwrite(self.address(&it), stored);
        }
        match (it.map, it.op) {
            (0, 0x50..=0x57) => {
                self.stack = self.stack.plus(-8);
                self.store(it.own(), self.stack);
            }
            (0, 0x58..=0x5F) => {
                let at = self.stack;
                self.stack = at.plus(8);
                self.load(it.own(), at);
            }
            (0, 0x68 | 0x6A | 0x9C) => self.stack = self.stack.plus(-8),
            (0, 0xFF) if digit == 6 => self.stack = self.stack.plus(-8),
            (0, 0x8F) if !is_register => self.stack = self.stack.plus(8),
            (0, 0x9D) => self.stack = self.stack.plus(8),
            (0, 0xC9) => {
                let at = self.base;
                self.load(RBP, at);
                (self.stack, self.old) = (at.plus(8), None);
            }
            (0, 0x81 | 0x83) if second == RSP && it.is_wide() => {
                let number = if it.op == 0x83 { code[it.at + 1] as i8 as i32 } else { word32(code, it.at + 1) as i32 };
                self.stack = match (digit, self.stack) {
                    (0, at) => at.plus(number),
                    (5, at) => at.plus(-number),
                    (4, Place::Frame(_)) => Place::Round(0),
                    (7, at) => at,
                    _ => Place::Unknown,
                };
            }
            (0, 0x89 | 0x8B) if it.is_wide() && is_register => {
                let (to, from) = if it.op == 0x89 { (second, first) } else { (first, second) };
                let (stack, base, copy) = (self.stack, self.base, self.copy);
                self.write(to);
                if to == RSP {
                    self.stack = if from == RBP { base } else if from == copy.0 { Place::Frame(copy.1) } else { Place::Unknown };
                } else if to == RBP && from == RSP {
                    self.base = stack;
                } else if let (RSP, Place::Frame(at)) = (from, stack) {
                    self.copy = (to, at);
                }
            }
            (0, 0x89) if it.is_wide() => {
                let at = self.address(&it);
                self.store(first, at);
                if let (true, Place::Round(at)) = (first == self.copy.0, at) {
                    (self.old, self.copy) = (Some((at, self.copy.1)), (NONE, 0));
                }
            }
            (0, 0x8B) if it.is_wide() => self.load(first, self.address(&it)),
            (0, 0x8D) if it.is_wide() && first == RSP => {
                self.stack = self.address(&it);
                if self.stack == Place::Unknown && self.copy.0 != NONE {
                    (self.stack, self.old) = (Place::Round(0), None);
                }
            }
            (0, 0x8D) if it.is_wide() && first == RBP => {
                let at = self.address(&it);
                self.write(RBP);
                self.base = at;
            }
            _ => {
                for register in it.written() {
                    self.write(register);
                }
            }
        }
    }

    /// What holds on both ways to a place, or nothing if they have different frames.
    fn join(&self, other: &State) -> Option<State> {
        let base = if self.base == other.base { self.base } else { Place::Unknown };
        let mut both = State { base, copy: (NONE, 0), has: self.has & other.has, ..*self };
        if (self.stack, self.old) != (other.stack, other.old) {
            // What is above rbp doesn't care how much was pushed below.
            (both.stack, both.old) = (Place::Unknown, None);
        }
        if both.way() == Way::None && self.way() != Way::None {
            return None;
        }
        for i in 0..SAVED.len() {
            if self.kept[i] != other.kept[i] {
                both.kept[i] = Place::Unknown;
            }
        }
        Some(both)
    }

    /// Whether the caller's rsp and registers are as they were.
    fn is_done(&self) -> bool {
        self.stack == START.stack && self.has == START.has
    }
}

/// What a register has, as far as a jump by a table needs it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    Other,
    /// This address of the program.
    Address(u32),
    /// A row of the table at this address: how far from the table a place is.
    Row(u32),
    /// The place that a row means.
    Goal(u32),
}

/// What each register has.
type Registers = [Held; 16];

/// What an instruction does to the registers, whose distance to data leads to `data`.
fn note(all: &mut Registers, code: &[u8], data: u32) {
    let it = Form::new(code);
    let held = |register: u8| if register < 16 { all[register as usize] } else { Held::Other };
    let (first, second) = (held(it.first), held(it.second));
    let byte = |i: usize| code.get(it.at + i).copied().unwrap_or(0);
    let new = match (it.map, it.op) {
        (0, 0x8D) if data > 0 => Held::Address(data),
        (0, 0x89) => first,
        (0, 0x8B) => second,
        // `movsxd to, [base + 4 * index]`
        (0, 0x63) if byte(0) & 7 == 4 && byte(1) >> 6 == 2 && (byte(0) >> 6 == 0 || byte(0) >> 6 == 1 && byte(2) == 0) => match held(byte(1) & 7 | (it.rex & 1) << 3) {
            Held::Address(table) => Held::Row(table),
            _ => Held::Other,
        },
        (0, 0x01 | 0x03) => match (first, second) {
            (Held::Address(table), Held::Row(of)) | (Held::Row(of), Held::Address(table)) if table == of => Held::Goal(table),
            _ => Held::Other,
        },
        _ => Held::Other,
    };
    let is_plain = match (it.map, it.op) {
        (0, 0x98 | 0x99 | 0xA4..=0xA7 | 0xAA..=0xAF | 0xE8) => false,
        (0, 0xF6 | 0xF7) => it.digit() < 4,
        (0, 0xFF) => !matches!(it.digit(), 2 | 3),
        (1, op) => !matches!(op, 0x01 | 0x05 | 0x31 | 0xA2 | 0xB0 | 0xB1 | 0xC7),
        _ => true,
    };
    if !is_plain {
        // Some have results in registers that they don't name, and a call leaves nothing in these.
        for register in [0, 1, 2, 6, 7, 8, 9, 10, 11] {
            all[register] = Held::Other;
        }
    }
    for register in it.written().into_iter().chain((it.map == 0 && it.op & 0xF8 == 0x58).then(|| it.own())).filter(|it| *it < 16) {
        all[register as usize] = if it.is_wide() { new } else { Held::Other };
    }
}

/// Who waits for a function to come back.
enum Wait {
    /// What stands behind a call.
    Behind(Work),
    /// A function that ends in a jump to it.
    Caller(u32),
}

#[derive(Clone, Copy)]
struct Work {
    at: u32,
    state: State,
    held: Registers,
    /// Where its function starts.
    of: u32,
}

/// The program as it lies in memory, and what is known before each instruction. All places are addresses.
struct Walk<'a> {
    code: &'a [u8],
    /// Where the code is that Rattle has written. Its data lies behind the functions, that of others in a section of its own.
    own: Range<usize>,
    /// The linkers' ways to functions that are elsewhere, or that are chosen at the start: each is one jump.
    ways: Vec<Range<usize>>,
    /// Where each function starts, and each part of one that lies elsewhere. And where data starts in between: tables for jumps, and constants.
    items: Vec<u32>,
    data: Vec<u32>,
    /// Whether a function starts here.
    starts: Vec<bool>,
    /// For each byte the number of the state, or 0 if no instruction starts there that a function reaches.
    numbers: Vec<u32>,
    states: Vec<State>,
    known: HashMap<State, u32>,
    work: Vec<Work>,
    comes_back: Vec<bool>,
    waiting: HashMap<u32, Vec<Wait>>,
    /// Functions that never come back.
    never: Vec<u32>,
    odd: Vec<(u32, &'static str)>,
    /// Jumps to a function from one that still has a frame: from where, or where the function starts that jumps, and to where. That is all right if it never comes back.
    with_frame: Vec<(u32, u32)>,
}

/// Where a function starts, or a part of one, and its name.
type Item<'a> = (usize, &'a [u8]);

/// The code takes the address of a function's constants to be this far before the first (emit/src/relocate.rt).
const POOL_HEADER: i64 = 16;

/// Finds the data that functions have behind their code: where tables for jumps start, and where constants do. And all data that the libraries' code names.
fn data_in(code: &[u8], own: &Range<usize>, items: &[Item]) -> Vec<u32> {
    let mut data = Vec::new();
    let is_table = |it: &Item| it.1.ends_with(b".tables");
    for (i, item) in items.iter().enumerate().filter(|it| !is_table(it.1)) {
        let whole = items.get(i + 1).map_or(own.end, |it| it.0);
        let is_own = own.contains(&item.0);
        let (mut at, mut end) = (item.0, whole);
        while at < end {
            let Some(it) = instruction(code, at) else {
                break;
            };
            let next = at + it.len;
            if it.data > 0 {
                let place = next as i64 + word32(code, at + it.data) as i32 as i64;
                if !is_own {
                    data.push(place as u32);
                    at = next;
                    continue;
                }
                let is_row = loads_row(code, at, next);
                let first = if is_row { place } else { place + POOL_HEADER };
                let first = usize::try_from(first).unwrap_or(0);
                if own.contains(&first) {
                    let is_own = first > next && first < whole;
                    let owner = &items[items.partition_point(|it| it.0 <= first) - 1];
                    if is_row || first % 16 == 0 && (is_own || is_table(owner)) {
                        data.push(first as u32);
                        if is_own {
                            end = end.min(first);
                        }
                    }
                }
            }
            at = next;
        }
    }
    data.sort_unstable();
    data.dedup();
    data
}

impl<'a> Walk<'a> {
    fn new(code: &'a [u8], own: Range<usize>, ways: Vec<Range<usize>>, items: &[Item]) -> Walk<'a> {
        let data = data_in(code, &own, items);
        Walk {
            code, own, ways, items: items.iter().map(|it| it.0 as u32).collect(), data, starts: vec![false; code.len() + 1], numbers: vec![0; code.len() + 1], states: vec![START],
            known: HashMap::new(), work: Vec::new(), comes_back: vec![false; code.len() + 1], waiting: HashMap::new(), never: Vec::new(), odd: Vec::new(), with_frame: Vec::new(),
        }
    }

    fn number(&mut self, state: State) -> u32 {
        let next = self.states.len() as u32;
        let number = *self.known.entry(state).or_insert(next);
        if number == next {
            self.states.push(state);
        }
        number
    }

    fn start(&mut self, at: u32) {
        if !std::mem::replace(&mut self.starts[at as usize], true) {
            self.work.push(Work { at, state: START, held: [Held::Other; 16], of: at });
        }
    }

    fn run(&mut self) {
        while let Some(work) = self.work.pop() {
            self.follow(work);
        }
    }

    fn follow(&mut self, Work { mut at, mut state, mut held, of }: Work) {
        loop {
            let there = self.numbers[at as usize];
            if there != 0 {
                let there = self.states[there as usize];
                let Some(both) = there.join(&state) else {
                    self.odd.push((at, "two ways to it with different frames"));
                    return;
                };
                if both == there {
                    return;
                }
                state = both;
            }
            let Some(it) = instruction(self.code, at as usize) else {
                self.odd.push((at, "an instruction that isn't known"));
                return;
            };
            let end = at + it.len as u32;
            let own = &self.code[at as usize..end as usize];
            let form = Form::new(own);
            if form.map == 0 && (form.op == 0xE8 || form.op == 0xFF && form.digit() == 2) {
                state.lose_below();
            }
            self.numbers[at as usize] = self.number(state);
            state.step(own);
            let data = if it.data > 0 { (end as i64 + word32(own, it.data) as i32 as i64) as u32 } else { 0 };
            // Where C calls a function of ours: `lea r11, [behind]; jmp _enter; behind:`. `_enter` calls the rest as a function.
            if own == [0x4C, 0x8D, 0x1D, 5, 0, 0, 0] && self.code[end as usize] == 0xE9 {
                self.start(data);
            }
            let goal = if it.flow == Flow::Away { Form::new(own).second } else { NONE };
            let goal = if goal == NONE { Held::Other } else { held[goal as usize] };
            note(&mut held, own, data);
            let to = end as i64
                + match it.distance {
                    1 => own[it.len - 1] as i8 as i64,
                    4 => word32(own, it.len - 4) as i32 as i64,
                    _ => 0,
                };
            match it.flow {
                Flow::On => {}
                Flow::Call if self.is_code(to) => {
                    self.start(to as u32);
                    if !self.comes_back[to as usize] {
                        self.waiting.entry(to as u32).or_default().push(Wait::Behind(Work { at: end, state, held, of }));
                        return;
                    }
                }
                Flow::Call => {}
                Flow::Branch(_) => self.go(to, state, held, of),
                Flow::Jump => return self.go(to, state, held, of),
                Flow::Away => {
                    let Held::Goal(table) = goal else {
                        return self.leave(at, state, of);
                    };
                    for to in self.rows(table, of) {
                        self.go(to, state, held, of);
                    }
                    return;
                }
                Flow::Stop => {
                    if own == [0xC3] {
                        self.leave(at, state, of);
                    }
                    return;
                }
            }
            at = end;
        }
    }

    /// Whether there is code that this follows.
    fn is_code(&self, to: i64) -> bool {
        (self.items[0] as i64..self.code.len() as i64).contains(&to) && !self.ways.iter().any(|it| it.contains(&(to as usize)))
    }

    /// Where a table's rows go. It ends before the next data, or with its function. Not all that lies between two functions has a name, but a function's own table leads to its own code.
    fn rows(&self, table: u32, of: u32) -> Vec<i64> {
        let after = |all: &[u32], at: u32| all.get(all.partition_point(|it| *it <= at)).map_or(self.code.len(), |it| *it as usize);
        let (end, own) = if self.own.contains(&(table as usize)) {
            let start = self.items[self.items.partition_point(|it| *it <= table) - 1];
            let is_apart = start == table || self.data.binary_search(&start).is_ok();
            (after(&self.data, table).min(after(&self.items, table)), if is_apart { self.own.start as i64..self.own.end as i64 } else { start as i64..table as i64 })
        } else {
            (after(&self.data, table), of as i64..after(&self.items, of) as i64)
        };
        let rows = (table as usize..end.saturating_sub(3)).step_by(4).map(|at| word32(self.code, at));
        rows.take_while(|row| *row != u32::from_le_bytes([FILL; 4])).map(|row| table as i64 + row as i32 as i64).take_while(|to| own.contains(to)).collect()
    }

    /// A jump.
    fn go(&mut self, to: i64, state: State, held: Registers, of: u32) {
        if !self.is_code(to) {
            return self.leave(of, state, of);
        }
        let to = to as u32;
        if to != of && self.starts[to as usize] {
            // The last call of a function may be a jump.
            if !state.is_done() {
                self.with_frame.push((of, to));
            }
            if self.comes_back[to as usize] {
                self.come_back(of);
            } else {
                self.waiting.entry(to).or_default().push(Wait::Caller(of));
            }
        } else {
            self.work.push(Work { at: to, state, held, of });
        }
    }

    /// For checks: a line for each instruction, with its address and how far below the place above the return address rsp and rbp are, or `?`.
    fn places(&self) -> String {
        let far = |at: Place| if let Place::Frame(at) = at { (-at).to_string() } else { "?".to_string() };
        let known = self.numbers.iter().enumerate().filter(|it| *it.1 != 0).map(|(at, number)| (at, self.states[*number as usize]));
        known.map(|(at, state)| format!("{at:x} {} {}\n", far(state.stack), far(state.base))).collect()
    }

    /// The function comes back to its caller, or goes on to another one that does.
    fn leave(&mut self, at: u32, state: State, of: u32) {
        if !state.is_done() {
            self.odd.push((at, "the function ends here and still has a frame"));
        }
        self.come_back(of);
    }

    fn come_back(&mut self, of: u32) {
        let mut all = vec![of];
        while let Some(of) = all.pop() {
            if self.never.contains(&of) || std::mem::replace(&mut self.comes_back[of as usize], true) {
                continue;
            }
            for it in self.waiting.remove(&of).unwrap_or_default() {
                match it {
                    Wait::Behind(work) => self.work.push(work),
                    Wait::Caller(of) => all.push(of),
                }
            }
        }
    }
}

/// How to find a register of the caller.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Rule {
    Same,
    /// It is so far from the place above the return address.
    At(i32),
    /// It is so far above rsp.
    Near(i32),
    /// On a way that never comes back, nobody keeps it.
    Lost,
}

struct Rules {
    way: Way,
    saved: [Rule; 6],
}

/// A number in seven bits a byte.
fn unsigned(mut number: u32, out: &mut Vec<u8>) {
    while number > 127 {
        out.push(number as u8 | 128);
        number >>= 7;
    }
    out.push(number as u8);
}

fn signed(mut number: i32, out: &mut Vec<u8>) {
    while !(-64..64).contains(&number) {
        out.push(number as u8 | 128);
        number >>= 7;
    }
    out.push(number as u8 & 127);
}

// DWARF's instructions for the tables, and those for finding a place.
const ADVANCE: u8 = 0x40;
const ADVANCE_FAR: u8 = 0x04;
const OFFSET: u8 = 0x80;
const RESTORE: u8 = 0xC0;
const UNDEFINED: u8 = 0x07;
const DEFINE: u8 = 0x0C;
const DEFINE_OFFSET: u8 = 0x0E;
const DEFINE_BY: u8 = 0x0F;
const BY: u8 = 0x10;
const ABOVE_STACK: u8 = 0x77;
const LOAD: u8 = 0x06;
const PLUS: u8 = 0x23;

impl Rules {
    /// Writes what is different before an instruction with this state. What still holds stays as it is.
    fn change(&mut self, state: &State, out: &mut Vec<u8>) {
        let way = state.way();
        let holds = match self.way {
            Way::Above(7, far) => state.stack == Place::Frame(-far),
            Way::Above(6, far) => state.base == Place::Frame(-far),
            old => old == way,
        };
        if !holds {
            if self.way == Way::None {
                out.extend_from_slice(&[OFFSET | RETURN, 1]);
            }
            match (self.way, way) {
                (Way::Above(old, _), Way::Above(new, far)) if old == new => {
                    out.push(DEFINE_OFFSET);
                    unsigned(far as u32, out);
                }
                (_, Way::Above(register, far)) => {
                    out.extend_from_slice(&[DEFINE, register]);
                    unsigned(far as u32, out);
                }
                (_, Way::AboveOld(at, far)) => {
                    let mut place = vec![ABOVE_STACK];
                    signed(at, &mut place);
                    place.extend_from_slice(&[LOAD, PLUS]);
                    unsigned(far as u32, &mut place);
                    out.extend_from_slice(&[DEFINE_BY, place.len() as u8]);
                    out.extend_from_slice(&place);
                }
                (_, Way::None) => out.extend_from_slice(&[UNDEFINED, RETURN]),
            }
            self.way = way;
        }
        for i in 0..SAVED.len() {
            let has = state.has >> i & 1 != 0;
            // Below rsp, only a part belongs to the function.
            let kept = match (state.kept[i], state.stack) {
                (Place::Frame(at), Place::Frame(stack)) => Some(Rule::At(at)).filter(|_| at >= stack - BELOW),
                (Place::Frame(at), _) => Some(Rule::At(at)),
                (Place::Round(at), Place::Round(stack)) => Some(Rule::Near(at - stack)).filter(|_| at >= stack - BELOW),
                _ => None,
            };
            if self.saved[i] == Rule::Same && has || Some(self.saved[i]) == kept {
                continue;
            }
            // perf's reader takes a lost rbp for the end of the stack. So it gets a wrong one, which only matters if the caller counts from it.
            let lost = if SAVED[i] == RBP { Rule::Same } else { Rule::Lost };
            let rule = if has { Rule::Same } else { kept.unwrap_or(lost) };
            if self.saved[i] == rule {
                continue;
            }
            self.saved[i] = rule;
            match rule {
                Rule::Same => out.push(RESTORE | NUMBERS[i]),
                Rule::Lost => out.extend_from_slice(&[UNDEFINED, NUMBERS[i]]),
                Rule::At(at) => {
                    out.push(OFFSET | NUMBERS[i]);
                    unsigned((-at / 8) as u32, out);
                }
                Rule::Near(at) => {
                    let mut place = vec![ABOVE_STACK];
                    signed(at, &mut place);
                    out.extend_from_slice(&[BY, NUMBERS[i], place.len() as u8]);
                    out.extend_from_slice(&place);
                }
            }
        }
    }
}

/// Addresses in the tables: how far something is from the word that says so, in four bytes.
const NEAR_WORD: u8 = 0x1B;

/// The tables of a program, `.eh_frame`, and where each function's is: its address, and the table's offset.
struct Tables {
    address: u64,
    bytes: Vec<u8>,
    rows: Vec<(u64, u32)>,
    /// Where the part is that all of our functions share.
    common: usize,
}

impl Tables {
    fn word(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    /// Fills up to a multiple of four with nothing, and writes the length of what starts there.
    fn close(&mut self, start: usize) {
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
        let length = (self.bytes.len() - start - 4) as u32;
        self.bytes[start..start + 4].copy_from_slice(&length.to_le_bytes());
    }

    /// Takes over those that are there, from the section at `from`. Gives which addresses have one.
    fn take(&mut self, old: &[u8], from: u64) -> Vec<(u64, u64)> {
        let start = self.bytes.len();
        self.bytes.extend_from_slice(old);
        let more = from.wrapping_sub(self.address + start as u64) as u32;
        let mut covered = Vec::new();
        // For each part that functions share: how the addresses are written, that of a function and that of its handlers, if they have some.
        let mut common: HashMap<usize, (u8, Option<u8>)> = HashMap::new();
        let mut at = 0;
        while at + 4 <= old.len() && word32(old, at) != 0 {
            let end = at + 4 + word32(old, at) as usize;
            let up = word32(old, at + 4) as usize;
            let mut moved = |place: usize, how: u8| {
                let value = word32(old, place);
                assert!(how & 0x7F == NEAR_WORD, "the libraries' tables have addresses in another form ({how:x})");
                if value != 0 {
                    self.bytes[start + place..start + place + 4].copy_from_slice(&value.wrapping_add(more).to_le_bytes());
                }
            };
            if up == 0 {
                let letters = text_at(&old[at + 9..]);
                let has_more = letters.first() == Some(&b'z');
                // Behind the letters: two factors, the return address's number, and the length of what the letters stand for. Each byte but a number's last has its high bit set.
                let mut i = at + 9 + letters.len() + 1;
                for _ in 0..if has_more { 4 } else { 3 } {
                    i += old[i..].iter().position(|it| *it < 128).unwrap() + 1;
                }
                let (mut how, mut handlers) = (0, None);
                for letter in letters.iter().skip(1) {
                    match letter {
                        b'R' => how = old[i],
                        b'L' => handlers = Some(old[i]).filter(|it| *it != 0xFF),
                        b'P' => {
                            moved(i + 1, old[i]);
                            i += 4;
                        }
                        // `S`: the frame of a signal.
                        _ => continue,
                    }
                    i += 1;
                }
                common.insert(at, (how, handlers.filter(|_| has_more)));
            } else {
                let (how, handlers) = common[&(at + 4 - up)];
                moved(at + 8, how);
                if let Some(how) = handlers {
                    moved(at + 17, how);
                }
                let function = (from + at as u64 + 8).wrapping_add(word32(old, at + 8) as i32 as i64 as u64);
                self.rows.push((function, (start + at) as u32));
                covered.push((function, word32(old, at + 12) as u64));
            }
            at = end;
        }
        self.bytes.truncate(start + at);
        covered.sort_unstable();
        covered
    }

    /// Before each function: the return address is right below the place above it, and that is 8 above rsp.
    fn start(&mut self) {
        self.common = self.bytes.len();
        self.word(0);
        self.word(0);
        self.bytes.extend_from_slice(&[1, b'z', b'R', 0, 1, 0x78, RETURN, 1, NEAR_WORD, DEFINE, 7, 8, OFFSET | RETURN, 1]);
        self.close(self.common);
    }

    /// Writes the table of what lies between these two addresses, if anything of it runs.
    fn add(&mut self, walk: &Walk, from: usize, to: usize) {
        let mut rules = Rules { way: Way::Above(7, 8), saved: [Rule::Same; 6] };
        let (mut number, mut at, mut last) = (0, from, None);
        let (mut all, mut changes) = (Vec::new(), Vec::new());
        for i in from..to {
            let own = walk.numbers[i];
            if own == 0 {
                continue;
            }
            last = Some(i);
            if own == number {
                continue;
            }
            number = own;
            changes.clear();
            rules.change(&walk.states[own as usize], &mut changes);
            if changes.is_empty() {
                continue;
            }
            match i - at {
                0 => {}
                far if far < 64 => all.push(ADVANCE | far as u8),
                far if far < 256 => all.extend_from_slice(&[2, far as u8]),
                far if far < 65536 => all.extend_from_slice(&[3, far as u8, (far >> 8) as u8]),
                far => {
                    all.push(ADVANCE_FAR);
                    all.extend_from_slice(&(far as u32).to_le_bytes());
                }
            }
            at = i;
            all.extend_from_slice(&changes);
        }
        if let Some(last) = last {
            // Where nothing ever changes, that is so for the rest, too: the ways of rt_other_stubs.
            let end = if all.is_empty() { to } else { last + instruction(walk.code, last).unwrap().len };
            self.one(from, end, &all);
        }
    }

    /// Writes the table with these changes for what lies between two addresses.
    fn one(&mut self, from: usize, end: usize, changes: &[u8]) {
        let start = self.bytes.len();
        self.word(0);
        self.word((start + 4 - self.common) as u32);
        self.word((from as u64).wrapping_sub(self.address + start as u64 + 8) as u32);
        self.word((end - from) as u32);
        self.bytes.push(0);
        self.bytes.extend_from_slice(changes);
        self.rows.push((from as u64, start as u32));
        self.close(start);
    }

    /// `.eh_frame_hdr`: where the tables are, and a list by address in which readers search.
    fn list(&mut self) -> Vec<u8> {
        self.bytes.extend_from_slice(&[0; 4]);
        self.rows.sort_unstable();
        let address = self.address + self.bytes.len() as u64;
        let mut out = vec![1, NEAR_WORD, 3, 0x3B];
        out.extend_from_slice(&(self.address.wrapping_sub(address + 4) as u32).to_le_bytes());
        out.extend_from_slice(&(self.rows.len() as u32).to_le_bytes());
        for (function, table) in &self.rows {
            out.extend_from_slice(&(function.wrapping_sub(address) as u32).to_le_bytes());
            out.extend_from_slice(&((self.address + *table as u64).wrapping_sub(address) as u32).to_le_bytes());
        }
        out
    }
}

struct Section<'a> {
    /// Where its header is in the file.
    header: usize,
    kind: u32,
    is_code: bool,
    name: &'a [u8],
    address: u64,
    offset: usize,
    size: usize,
    /// Nothing for what has only zeros, which the file doesn't have.
    bytes: &'a [u8],
}

fn text_at(bytes: &[u8]) -> &[u8] {
    &bytes[..bytes.iter().position(|it| *it == 0).unwrap()]
}

fn sections(file: &[u8]) -> Vec<Section<'_>> {
    let (start, count, names) = (word64(file, 40) as usize, word32(file, 60) as usize & 0xFFFF, word32(file, 60) as usize >> 16);
    let names = word64(file, start + 64 * names + 24) as usize;
    let one = |i: usize| {
        let header = start + 64 * i;
        let (at, size) = (word64(file, header + 24) as usize, word64(file, header + 32) as usize);
        let kind = word32(file, header + 4);
        let bytes = if kind == 8 { &[][..] } else { &file[at..at + size] };
        Section { header, kind, is_code: file[header + 8] & 4 != 0, name: text_at(&file[names + word32(file, header) as usize..]), address: word64(file, header + 16), offset: at, size, bytes }
    };
    (0..count).map(one).collect()
}

/// The functions of C that never come back.
const NEVER: [&[u8]; 16] = [
    b"abort", b"exit", b"_exit", b"_Exit", b"quick_exit", b"pthread_exit", b"__assert_fail", b"__stack_chk_fail", b"longjmp", b"siglongjmp", b"__cxa_throw", b"__cxa_rethrow", b"__cxa_bad_cast",
    b"__cxa_bad_typeid", b"_Unwind_Resume", b"_ZSt9terminatev",
];

/// Adds the tables to a program that is finished otherwise. Gives a line for the build's log.
pub fn add(path: &str) -> String {
    let mut file = std::fs::read(path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let (start, count) = (word64(&file, 32) as usize, word32(&file, 56) as usize & 0xFFFF);
    let mut segments: Vec<Segment> = (0..count).map(|i| Segment::read(&file, start + HEADER * i)).collect();
    let end = segments.iter().filter(|it| it.kind == LOADED).map(|it| it.address + it.room).max().unwrap();
    let address = end.next_multiple_of(4096);
    let Some((tables, list, headers, said)) = tables(&file, &segments, address) else {
        return "unwind: this program has no code of ours, no symbols, or no tables of its libraries, or it has the new ones already".to_string();
    };
    let offset = file.len().next_multiple_of(4096);
    file.resize(offset, 0);
    file.extend_from_slice(&tables);
    file.extend_from_slice(&list);
    let (offset, list_at, whole) = (offset as u64, tables.len() as u64, (file.len() - offset) as u64);
    for it in segments.iter_mut().filter(|it| it.kind == SEARCHED) {
        *it = Segment { offset: offset + list_at, address: address + list_at, size: list.len() as u64, room: list.len() as u64, ..*it };
    }
    segments.push(Segment { kind: LOADED, flags: 4, offset, address, size: whole, room: whole, round: 4096 });
    set_section(&mut file, headers.0, address, offset, list_at);
    set_section(&mut file, headers.1, address + list_at, offset + list_at, list.len() as u64);
    if let Err(why) = write_segments(&mut file, segments, start) {
        return format!("unwind: {why}, so there are no tables");
    }
    name(&mut file);
    std::fs::write(path, &file).unwrap_or_else(|error| panic!("{path}: {error}"));
    said
}

/// The build ID, by which perf and debuggers find what they know of a program. The one that is there is that of the libraries, so all programs with the same libraries had the same.
fn name(file: &mut [u8]) {
    let Some(at) = sections(file).iter().find(|it| it.name == b".note.gnu.build-id").map(|it| it.offset + it.size - 8) else { return };
    let id = file.chunks_exact(8).fold(0, |all: u64, it| (all.rotate_left(5) ^ word64(it, 0)).wrapping_mul(0x517C_C1B7_2722_0A95));
    file[at..at + 8].copy_from_slice(&id.to_le_bytes());
}

fn set_section(file: &mut [u8], header: usize, address: u64, offset: u64, size: u64) {
    for (field, value) in [(16, address), (24, offset), (32, size)] {
        file[header + field..header + field + 8].copy_from_slice(&value.to_le_bytes());
    }
}

/// Puts the list of segments behind the file's header, as in all other programs, since `strip` writes it there whatever stands there. The list that Rattle's linker made lies on a page of its
/// own, which nobody needs then. rt/native/headers.S keeps the room, and its section gets another use: it names Rattle's list of the addresses in variables (tools/pointers.py).
/// That is the only part of the program without a section, and `strip` keeps only what has one. Variables that begin as zeros are nowhere in the file, but `eu-strip` makes it so long that it
/// reaches to where they are said to be, 270 MB: so that is the end of the other variables, as in all other programs.
fn write_segments(file: &mut [u8], mut segments: Vec<Segment>, old: usize) -> Result<(), &'static str> {
    const START: usize = 64;
    let all = sections(file);
    let place = |it: &Section| (it.header, it.address as usize, it.size);
    let (room, room_at, room_size) = all.iter().find(|it| it.name == b".rattle.addresses" && it.kind == NOTE).map(place).ok_or("no room for the list of segments")?;
    // What stands before the room moves to its end: other notes, which nobody finds but by the lists of segments and sections.
    let before: Vec<(usize, usize, usize)> = all.iter().filter(|it| it.address != 0 && it.address < room_at as u64).map(place).collect();
    let first = before.iter().map(|it| it.1).min().unwrap_or(room_at);
    let are_notes = all.iter().all(|it| it.address == 0 || it.address >= room_at as u64 || it.kind == NOTE);
    let holder = segments.iter().position(|it| it.kind == LOADED && it.offset == old as u64).ok_or("the list of segments isn't on a page of its own")?;
    let count = segments.len() - 1;
    if !are_notes || START + HEADER * count > first + room_size {
        return Err("too little room for the list of segments");
    }
    let is_whole = |it: &Segment| it.address == first as u64 && it.address + it.size >= (room_at + room_size) as u64;
    if !segments.iter().filter(|it| it.kind == NOTES).all(is_whole) {
        return Err("the notes are in several segments");
    }
    let zeros: Vec<(usize, usize, usize)> = all.iter().filter(|it| it.name.starts_with(b".rattle.bss")).map(place).collect();
    let addresses = all.iter().find(|it| it.name == b".rattle.rodata").map(|it| it.address).ok_or("no constants of Rattle's")?;
    file.copy_within(first..room_at, first + room_size);
    for (header, at, size) in before {
        set_section(file, header, (at + room_size) as u64, (at + room_size) as u64, size as u64);
    }
    file[old..old + segments[holder].size as usize].fill(0);
    segments.remove(holder);
    let size = (HEADER * count) as u64;
    for it in &mut segments {
        match it.kind {
            HEADERS => *it = Segment { offset: START as u64, address: START as u64, size, room: size, ..*it },
            NOTES => {
                let more = room_size as u64;
                *it = Segment { offset: it.offset + more, address: it.address + more, size: it.size - more, room: it.room - more, ..*it };
            }
            LOADED if (it.address..it.address + it.size).contains(&addresses) => {
                file[room + 4..room + 8].copy_from_slice(&1u32.to_le_bytes());
                set_section(file, room, it.address, it.offset, addresses - it.address);
            }
            _ => {}
        }
    }
    for (header, at, size) in zeros {
        let holder = segments.iter().find(|it| it.kind == LOADED && (it.address..it.address + it.room).contains(&(at as u64))).ok_or("variables without a segment")?;
        set_section(file, header, at as u64, holder.offset + holder.size, size as u64);
    }
    file[START..first + room_size].fill(0);
    for (it, at) in segments.iter().zip((START..).step_by(HEADER)) {
        it.write(file, at);
    }
    file[32..40].copy_from_slice(&(START as u64).to_le_bytes());
    file[56..58].copy_from_slice(&(count as u16).to_le_bytes());
    Ok(())
}

/// The tables for a place at `address`, the list by address that goes behind them, where the headers of the two sections are, and the line for the log.
fn tables(file: &[u8], segments: &[Segment], address: u64) -> Option<(Vec<u8>, Vec<u8>, (usize, usize), String)> {
    let all = sections(file);
    let find = |name: &str| all.iter().find(|it| it.name == name.as_bytes());
    let (own, symbols, names, old, search) = (find(".rattle.text")?, find(".symtab")?, find(".strtab")?, find(".eh_frame")?, find(".eh_frame_hdr")?);
    let own = own.address as usize..own.address as usize + own.bytes.len();
    if old.address > own.start as u64 {
        return None;
    }
    // As it lies in memory, up to the end of our code. The libraries' code is before that.
    let mut code = vec![0; own.end];
    for it in segments.iter().filter(|it| it.kind == LOADED && it.address < own.end as u64) {
        let (at, size) = (it.address as usize, (it.size as usize).min(own.end - it.address as usize));
        code[at..at + size].copy_from_slice(&file[it.offset as usize..it.offset as usize + size]);
    }

    let mut tables = Tables { address, bytes: Vec::new(), rows: Vec::new(), common: 0 };
    let covered = tables.take(old.bytes, old.address);
    let is_covered = |at: usize| covered[..covered.partition_point(|it| it.0 <= at as u64)].last().is_some_and(|it| at as u64 - it.0 < it.1);
    let mut items: Vec<Item> = Vec::new();
    let item = |it: &[u8]| (word64(it, 8) as usize, text_at(&names.bytes[word32(it, 0) as usize..]));
    let kind = |it: &[u8]| (it[4] & 15, it[4] >> 4);
    items.extend(symbols.bytes.chunks_exact(24).filter(|it| kind(it).0 == 2).map(item));
    // Functions in assembly may have no type. So may places in them.
    let whole: Vec<Range<u64>> = symbols.bytes.chunks_exact(24).filter(|it| kind(it).0 == 2).map(|it| word64(it, 8)..word64(it, 8) + word64(it, 16)).collect();
    let is_code = |at: usize| all.iter().any(|it| it.is_code && (it.address as usize..it.address as usize + it.bytes.len()).contains(&at));
    let untyped = symbols.bytes.chunks_exact(24).filter(|it| kind(it) == (0, 1) && word32(it, 4) >> 16 != 0).map(item);
    items.extend(untyped.filter(|it| is_code(it.0) && !is_covered(it.0) && !whole.iter().any(|own| own.contains(&(it.0 as u64)))));
    let ways: Vec<Range<usize>> = [".rattle.imports", ".iplt", ".plt"].into_iter().filter_map(find).map(|it| it.address as usize..it.address as usize + it.bytes.len()).collect();
    items.retain(|it| (1..own.end).contains(&it.0) && !ways.iter().any(|way| way.contains(&it.0)));
    items.extend(ways.iter().map(|it| (it.start, &b""[..])));
    items.sort_unstable();
    // What stands before a function of C has its name, too.
    let is_never = |name: &[u8]| NEVER.contains(&name.strip_suffix(b"::adapter").map_or(name, |it| it.rsplit(|it| *it == b':').next().unwrap()));
    let never = items.iter().filter(|it| is_never(it.1)).map(|it| it.0 as u32).collect();
    items.dedup_by_key(|it| it.0);
    let mut walk = Walk::new(&code, own.clone(), ways, &items);
    walk.never = never;
    let has_table = |it: &Item| !own.contains(&it.0) && (it.1.is_empty() || is_covered(it.0) || it.1.starts_with(b"Builtins_"));
    for it in &items {
        if has_table(it) {
            walk.starts[it.0] = true;
            walk.comes_back[it.0] = !walk.never.contains(&(it.0 as u32));
        } else if ![&b".warm"[..], b".cold", b".tables", b"layout::keep_all", b"rt_edge"].iter().any(|name| it.1.ends_with(name)) {
            // The parts of a function that aren't its first have names of their own (main.rs), and one item only names all others.
            walk.start(it.0 as u32);
        }
    }
    walk.run();
    if let Ok(path) = std::env::var("PLACES") {
        std::fs::write(&path, walk.places()).unwrap_or_else(|error| panic!("{path}: {error}"));
    }
    let with_frame: Vec<u32> = walk.with_frame.iter().filter(|it| walk.comes_back[it.1 as usize]).map(|it| it.0).collect();
    walk.odd.extend(with_frame.iter().map(|it| (*it, "jumps to another function and still has a frame")));

    let of_libraries = tables.rows.len();
    tables.start();
    for (i, it) in items.iter().enumerate().filter(|it| !has_table(it.1)) {
        tables.add(&walk, it.0, items.get(i + 1).map_or(own.end, |it| it.0));
    }
    for it in &walk.ways {
        tables.one(it.start, it.end, &[]);
    }
    let of_program = tables.rows.len() - of_libraries;
    let list = tables.list();
    let name_of = |at: u32| {
        let i = items.partition_point(|it| it.0 <= at as usize) - 1;
        format!("{at:x} in {}", String::from_utf8_lossy(items[i].1))
    };
    let odd: Vec<String> = walk.odd.iter().take(setting_odd()).map(|(at, why)| format!("; {}: {why}", name_of(*at))).collect();
    let said = format!(
        "unwind: tables for {of_program} functions and parts of functions, and {of_libraries} that had one, {:.1} MB; {} places are odd{}",
        (tables.bytes.len() + list.len()) as f64 / 1e6, walk.odd.len(), odd.join("")
    );
    Some((tables.bytes, list, (old.header, search.header), said))
}

/// How many of the places where something is odd the log names.
fn setting_odd() -> usize {
    std::env::var("ODD").ok().and_then(|it| it.parse().ok()).unwrap_or(5)
}

/// How long an entry of the list of segments is, and the kinds that matter here.
const HEADER: usize = 56;
const LOADED: u32 = 1;
const NOTES: u32 = 4;
const HEADERS: u32 = 6;
const SEARCHED: u32 = 0x6474_E550;
/// The kind of a section with notes.
const NOTE: u32 = 7;

/// A segment of the program, `room` bytes at `address`, of which `size` are in the file at `offset`.
#[derive(Clone, Copy)]
struct Segment {
    kind: u32,
    flags: u32,
    offset: u64,
    address: u64,
    size: u64,
    room: u64,
    round: u64,
}

impl Segment {
    fn read(file: &[u8], at: usize) -> Segment {
        let word = |i: usize| word64(file, at + 8 * i);
        Segment { kind: word32(file, at), flags: word32(file, at + 4), offset: word(1), address: word(2), size: word(4), room: word(5), round: word(6) }
    }

    fn write(&self, file: &mut [u8], at: usize) {
        file[at..at + 4].copy_from_slice(&self.kind.to_le_bytes());
        file[at + 4..at + 8].copy_from_slice(&self.flags.to_le_bytes());
        for (i, word) in [self.offset, self.address, self.address, self.size, self.room, self.round].iter().enumerate() {
            file[at + 8 + 8 * i..at + 16 + 8 * i].copy_from_slice(&word.to_le_bytes());
        }
    }
}
