//! Takes instructions out of finished machine code that the compiler's own last steps leave in. For each function that runs:
//!
//! - `lea r, [rip + static]`, `mov x, [r]` becomes `mov x, [rip + static]`. Rattle takes the address of each static into a register first.
//! - `mov r, [m]`, `add x, r` becomes `add x, [m]`.
//! - What nobody reads goes, with the two halves of a register apart: a pointer that V8 decompresses only to compare or to shift its low half needs no base.
//! - `mov r, [start + 4]` of 32 bits and `shl r, 32` become `mov r, [start]`, for the starts of V8's heaps, whose low half is 0. `DecompressTagged` (port/src/common/ptr-compr-inl.rs) makes a pointer of two
//!   halves, since that is how the compiler gets to know this.
//! - A call of a C function through its word in `rt::direct` (`lea r, [rip + word]`, `lea r10, [r + 8]`, `mov r, [r10 - 8]`, `call r`) becomes `call [rip + word]`. Such a function doesn't
//!   look for a descriptor in r10.
//! - `lea rsp, [rsp + n]` and `mov r, 0` become `add rsp, n` and `xor r, r` where nobody waits for the flags, and masks before a shift go if the shift drops the same bits.
//!
//! All that is known comes from the code of the function itself. An instruction that isn't known here reads everything and stays as it is, and so does what it reads.
//! A call reads all registers in which arguments travel, a return all in which results do (WIDE_RESULT in Rattle's abi/ffi/adapters/src/code.rt).

use crate::code::{Change, Function, Next};
use crate::object::{NEAR, Relocation, Symbol};

/// The field of a relocation that is a whole `lea`.
const ADDRESS: u8 = 5;

/// No register.
pub const NONE: u8 = 16;
pub const RAX: u8 = 0;
pub const RSP: u8 = 4;

/// What is live: a bit for the low half of each register, one for the high half, and one for the flags.
const FLAGS: u64 = 1 << 32;
const ALL: u64 = (1 << 33) - 1;

const fn low(register: u8) -> u64 {
    if register < NONE { 1 << register } else { 0 }
}

const fn both(register: u8) -> u64 {
    if register < NONE { 0x10001 << register } else { 0 }
}

/// rcx, rdx, rsi, rdi, r8, r9, and r10, which has the descriptor of what is called.
const ARGUMENTS: u64 = C_ARGUMENTS | both(10) | both(11);
const C_ARGUMENTS: u64 = both(1) | both(2) | both(6) | both(7) | both(8) | both(9);
const RESULTS: u64 = both(0) | both(1) | both(2) | both(6) | both(7) | both(8) | both(9);
/// rbx, rbp, r12 and r13 live through calls. rsp, r14 and r15 are the stack, the thread and the stack's end.
const SAVED: u64 = both(3) | both(5) | both(12) | both(13) | both(4) | both(14) | both(15);
const SCRATCH: u64 = RESULTS | both(10) | both(11);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// It may do anything.
    Other,
    Nothing,
    /// `to` becomes `from`, or what is in memory.
    Move,
    Constant,
    /// `to` becomes the low bits of `from` or of memory, made longer.
    Extend,
    Address,
    /// add, or, adc, sbb, and, sub, xor, by the number that x86 gives them.
    Math(u8),
    Compare,
    Test,
    /// `bt`, which changes only one of the flags.
    Look,
    /// rol, ror, rcl, rcr, shl, shr, _, sar.
    Shift(u8),
    /// not, neg, inc, dec: 2, 3, 0, 1.
    Single(u8),
    Multiply,
    Choose,
    Set,
    /// It writes memory, and reads `from`.
    Store,
    /// The same, and perhaps it reads the flags or writes them.
    Update,
    /// `to` becomes something of all of `from`, or of memory.
    Compute,
    Push,
    Pop,
    Call,
    /// A jump out of the function, or by a table.
    Leave,
    Return,
    Trap,
    /// Of the registers here only those of an address.
    Vector,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Memory {
    pub base: u8,
    pub index: u8,
    scale: u8,
    pub offset: i32,
    pub is_static: bool,
}

#[derive(Clone, Copy)]
pub struct Instruction {
    start: u32,
    end: u32,
    pub kind: Kind,
    /// Bytes of the operation: 1, 2, 4 or 8.
    pub width: u8,
    pub to: u8,
    pub from: u8,
    pub memory: Option<Memory>,
    pub constant: i64,
    pub has_constant: bool,
    /// Where the byte with the registers is, counted from the start, and how many bytes of a constant are at the end.
    pub form: u8,
    tail: u8,
    /// Its relocation, counted from 1.
    row: u32,
}

fn is_near(value: i64) -> bool {
    (-128..128).contains(&value)
}

/// Reads an instruction. The code has been read before (`code::instruction`), so it has this length.
pub fn read(code: &[u8], start: u32, end: u32) -> Instruction {
    let own = &code[start as usize..end as usize];
    let byte = |i: usize| own.get(i).copied().unwrap_or(0);
    let mut it = Instruction {
        start, end, kind: Kind::Other, width: 4, to: NONE, from: NONE, memory: None, constant: 0, has_constant: false, form: 0, tail: 0, row: 0,
    };
    let (mut i, mut is_short, mut other) = (0, false, 0u8);
    while matches!(byte(i), 0x66 | 0xF2 | 0xF3 | 0xF0 | 0x2E | 0x3E | 0x64 | 0x65) {
        if byte(i) == 0x66 { is_short = true } else { other = byte(i) }
        i += 1;
    }
    let mut rex = 0;
    if byte(i) & 0xF0 == 0x40 {
        rex = byte(i);
        i += 1;
    }
    it.width = if rex & 8 != 0 { 8 } else if is_short { 2 } else { 4 };
    let op = byte(i);
    i += 1;
    if op == 0xC5 || op == 0xC4 {
        let (table, high) = if op == 0xC5 { (1, byte(i) & 0x80) } else { (byte(i) & 31, byte(i)) };
        // The bits are the other way round here.
        rex = if op == 0xC5 { u8::from(high == 0) << 2 } else { !(high >> 5) & 7 };
        i += if op == 0xC5 { 1 } else { 2 };
        let op = byte(i);
        i += 1;
        if table == 1 && op == 0x77 {
            it.kind = Kind::Nothing;
            return it;
        }
        let is_plain = match table {
            1 => is_plain_vector(op),
            // Not those that gather: their index is a vector.
            2 => op < 0xF0 && !matches!(op, 0x90..=0x93),
            // Not those that compare strings: they write rcx.
            3 => !matches!(op, 0x14..=0x17 | 0x20 | 0x22 | 0x60..=0x63 | 0xF0),
            _ => false,
        };
        it.form = i as u8;
        let rest = read_memory(own, i, rex, &mut it);
        // A constant, or the fourth register.
        it.tail = (own.len() - rest) as u8;
        it.kind = if is_plain { Kind::Vector } else { Kind::Other };
        return it;
    }
    let extended = |number: u8, bit: u8| number | (rex & bit != 0) as u8 * 8;
    if op != 0x0F {
        match op {
            0x50..=0x57 => {
                (it.kind, it.from, it.width) = (Kind::Push, extended(op & 7, 1), 8);
                return it;
            }
            0x58..=0x5F => {
                (it.kind, it.to, it.width) = (Kind::Pop, extended(op & 7, 1), 8);
                return it;
            }
            0x90 if other == 0 => {
                it.kind = Kind::Nothing;
                return it;
            }
            0x98 if it.width != 2 => {
                (it.kind, it.to, it.from) = (Kind::Extend, RAX, RAX);
                return it;
            }
            0x99 if it.width != 2 => {
                (it.kind, it.to, it.from) = (Kind::Compute, 2, RAX);
                return it;
            }
            0xB0..=0xB7 if rex != 0 || op < 0xB4 => {
                (it.kind, it.to, it.width, it.tail) = (Kind::Constant, extended(op & 7, 1), 1, 1);
                (it.constant, it.has_constant) = (constant(own, 1), true);
                return it;
            }
            0xB8..=0xBF => {
                (it.kind, it.to, it.tail) = (Kind::Constant, extended(op & 7, 1), if it.width == 2 { 2 } else { it.width });
                (it.constant, it.has_constant) = (constant(own, it.tail), true);
                return it;
            }
            0xC3 => {
                it.kind = Kind::Return;
                return it;
            }
            0xCC | 0xF4 => {
                it.kind = Kind::Trap;
                return it;
            }
            0xE8 => {
                it.kind = Kind::Call;
                return it;
            }
            0xE9 | 0xEB => {
                it.kind = Kind::Leave;
                return it;
            }
            0x00..=0x3F if op & 7 == 5 => {
                (it.kind, it.to, it.tail) = (math(op >> 3), RAX, if it.width == 2 { 2 } else { 4 });
                (it.constant, it.has_constant) = (constant(own, it.tail), true);
                return it;
            }
            0xA9 => {
                (it.kind, it.to, it.tail) = (Kind::Test, RAX, if it.width == 2 { 2 } else { 4 });
                (it.constant, it.has_constant) = (constant(own, it.tail), true);
                return it;
            }
            0x00..=0x3F if op & 7 < 4 => {}
            0x63 | 0x69 | 0x6B | 0x80 | 0x81 | 0x83..=0x85 | 0x88..=0x8B | 0x8D | 0xC0 | 0xC1 | 0xC6 | 0xC7 | 0xD0..=0xD3 | 0xF6 | 0xF7 | 0xFE | 0xFF => {}
            _ => return it,
        }
    }
    let second = byte(i);
    if op == 0x0F {
        i += 1;
        match second {
            0x0B => {
                it.kind = Kind::Trap;
                return it;
            }
            0xC8..=0xCF => {
                (it.kind, it.to, it.from) = (Kind::Compute, extended(second & 7, 1), extended(second & 7, 1));
                return it;
            }
            0x10..=0x17 | 0x28..=0x2F | 0x40..=0x6F | 0x70..=0x7F | 0x90..=0x9F | 0xA3 | 0xAF | 0xB6..=0xB8 | 0xBA | 0xBC..=0xBF | 0xC2 | 0xC5 | 0xC6 | 0xD0..=0xFE
            | 0x18 | 0x1F => {}
            _ => return it,
        }
    }
    it.form = i as u8;
    let digit = byte(i) >> 3 & 7;
    let is_register = byte(i) >> 6 == 3;
    let first = extended(digit, 4);
    let rest = read_memory(own, i, rex, &mut it);
    let second_register = if is_register { extended(byte(i) & 7, 1) } else { NONE };
    it.tail = (own.len() - rest) as u8;
    if it.tail > 0 {
        (it.constant, it.has_constant) = (constant(own, it.tail), true);
    }
    if other != 0 && op != 0x0F {
        // A lock, another segment, or a loop over memory.
        return it;
    }
    // Without a prefix these four are the second bytes of rax, rcx, rdx and rbx.
    let is_byte = |register: u8| rex == 0 && (4..8).contains(&register);
    if op == 0x0F {
        match second {
            0x40..=0x4F if it.width != 2 => (it.kind, it.to, it.from) = (Kind::Choose, first, second_register),
            0x90..=0x9F if is_register && !is_byte(second_register) => (it.kind, it.to, it.width) = (Kind::Set, second_register, 1),
            0x90..=0x9F if !is_register => (it.kind, it.width) = (Kind::Update, 1),
            0xA3 if is_register => (it.kind, it.to, it.from) = (Kind::Look, second_register, first),
            0xAF if it.width != 2 => (it.kind, it.to, it.from) = (Kind::Multiply, first, second_register),
            0xB6 | 0xBE if it.width != 2 && !is_byte(second_register) => (it.kind, it.to, it.from) = (Kind::Extend, first, second_register),
            0xB7 | 0xBF if it.width != 2 => (it.kind, it.to, it.from) = (Kind::Extend, first, second_register),
            0xB8 | 0xBC | 0xBD if it.width != 2 => (it.kind, it.to, it.from) = (Kind::Compute, first, second_register),
            0xBA if digit == 4 => (it.kind, it.to) = (Kind::Look, second_register),
            0x18 | 0x1F => it.kind = Kind::Vector,
            0x10..=0x17 | 0x28..=0x2F | 0x50..=0x7F | 0xC2 | 0xC5 | 0xC6 | 0xD0..=0xFE if is_plain_vector(second) => it.kind = Kind::Vector,
            _ => {}
        }
        return it;
    }
    match op {
        0x00..=0x3F => {
            it.kind = math(op >> 3);
            if op & 1 == 0 {
                it.width = 1;
                if is_byte(first) || is_byte(second_register) {
                    it.kind = Kind::Other;
                    return it;
                }
            }
            (it.to, it.from) = if op & 2 == 0 { (second_register, first) } else { (first, second_register) };
            if op & 2 == 0 && !is_register {
                if it.kind == Kind::Compare { (it.to, it.from) = (first, NONE) } else { it.kind = Kind::Update }
            }
        }
        0x63 if it.width == 8 => (it.kind, it.to, it.from) = (Kind::Extend, first, second_register),
        0x69 | 0x6B if it.width != 2 => (it.kind, it.to, it.from) = (Kind::Multiply, first, second_register),
        0x80 | 0x81 | 0x83 => {
            it.kind = math(digit);
            if op == 0x80 {
                it.width = 1;
                if is_byte(second_register) {
                    it.kind = Kind::Other;
                    return it;
                }
            }
            it.to = second_register;
            if !is_register && it.kind != Kind::Compare {
                it.kind = Kind::Update;
            }
        }
        0x84 | 0x85 => {
            (it.kind, it.to, it.from) = (Kind::Test, second_register, first);
            if op == 0x84 {
                it.width = 1;
                if is_byte(first) || is_byte(second_register) {
                    it.kind = Kind::Other;
                }
            }
        }
        0x88 | 0x89 => {
            if op == 0x88 {
                it.width = 1;
                if is_byte(first) || is_byte(second_register) {
                    return it;
                }
            }
            (it.kind, it.to, it.from) = (if is_register { Kind::Move } else { Kind::Store }, second_register, first);
        }
        0x8A | 0x8B => {
            if op == 0x8A {
                it.width = 1;
                if is_byte(first) || is_byte(second_register) {
                    return it;
                }
            }
            (it.kind, it.to, it.from) = (Kind::Move, first, second_register);
        }
        0x8D if it.width != 2 && !is_register => (it.kind, it.to) = (Kind::Address, first),
        0xC0 | 0xC1 | 0xD0..=0xD3 => {
            if op & 1 == 0 {
                it.width = 1;
            }
            if op & 1 == 0 && is_byte(second_register) || !is_register || matches!(digit, 2 | 3 | 6) {
                return it;
            }
            (it.kind, it.to) = (Kind::Shift(digit), second_register);
            if op < 0xD0 {
                it.constant &= 63;
            } else if op < 0xD2 {
                (it.constant, it.has_constant) = (1, true);
            } else {
                it.from = 1;
            }
        }
        0xC6 | 0xC7 if digit == 0 => {
            if op == 0xC6 {
                it.width = 1;
                if is_byte(second_register) {
                    return it;
                }
            }
            (it.kind, it.to) = (if is_register { Kind::Constant } else { Kind::Store }, second_register);
        }
        0xF6 | 0xF7 => {
            if op == 0xF6 {
                it.width = 1;
                if is_byte(second_register) {
                    return it;
                }
            }
            match digit {
                0 | 1 => (it.kind, it.to) = (Kind::Test, second_register),
                2 | 3 => (it.kind, it.to) = (if is_register { Kind::Single(digit) } else { Kind::Update }, second_register),
                _ => {}
            }
        }
        0xFE | 0xFF => {
            if op == 0xFE {
                it.width = 1;
                if is_byte(second_register) || digit > 1 {
                    return it;
                }
            }
            match digit {
                0 | 1 => (it.kind, it.to) = (if is_register { Kind::Single(digit) } else { Kind::Update }, second_register),
                2 => (it.kind, it.from, it.width) = (Kind::Call, second_register, 8),
                4 => (it.kind, it.from, it.width) = (Kind::Leave, second_register, 8),
                6 => (it.kind, it.from, it.width) = (Kind::Push, second_register, 8),
                _ => {}
            }
        }
        _ => {}
    }
    it
}

/// Whether an instruction of SSE's and AVX's first table leaves the other registers alone.
fn is_plain_vector(op: u8) -> bool {
    matches!(op, 0x10..=0x17 | 0x28 | 0x29 | 0x2B | 0x2E | 0x2F | 0x51..=0x6D | 0x6F..=0x76 | 0x7C | 0x7D | 0x7F | 0xC2 | 0xC6 | 0xD0..=0xD6 | 0xD8..=0xF6 | 0xF8..=0xFE)
}

fn math(number: u8) -> Kind {
    if number == 7 { Kind::Compare } else { Kind::Math(number) }
}

fn constant(own: &[u8], tail: u8) -> i64 {
    let at = own.len() - tail as usize;
    match tail {
        1 => own[at] as i8 as i64,
        2 => i16::from_le_bytes([own[at], own[at + 1]]) as i64,
        4 => i32::from_le_bytes([own[at], own[at + 1], own[at + 2], own[at + 3]]) as i64,
        8 => i64::from_le_bytes(own[at..at + 8].try_into().unwrap()),
        _ => 0,
    }
}

/// Reads the address behind the byte at `at`, and gives where the instruction goes on.
fn read_memory(own: &[u8], at: usize, rex: u8, it: &mut Instruction) -> usize {
    let byte = |i: usize| own.get(i).copied().unwrap_or(0);
    let (mode, low) = (byte(at) >> 6, byte(at) & 7);
    if mode == 3 {
        return at + 1;
    }
    let mut memory = Memory { base: low | (rex & 1) << 3, index: NONE, scale: 1, offset: 0, is_static: false };
    let mut i = at + 1;
    if low == 4 {
        let sib = byte(i);
        i += 1;
        let index = sib >> 3 & 7 | (rex & 2) << 2;
        if index != RSP {
            (memory.index, memory.scale) = (index, 1 << (sib >> 6));
        }
        memory.base = sib & 7 | (rex & 1) << 3;
        if sib & 7 == 5 && mode == 0 {
            memory.base = NONE;
        }
    } else if low == 5 && mode == 0 {
        (memory.base, memory.is_static) = (NONE, true);
    }
    match mode {
        1 => {
            memory.offset = byte(i) as i8 as i32;
            i += 1;
        }
        0 if memory.base != NONE => {}
        _ => {
            memory.offset = i32::from_le_bytes([byte(i), byte(i + 1), byte(i + 2), byte(i + 3)]);
            i += 4;
        }
    }
    it.memory = Some(memory);
    i
}

/// What is known of a register's value.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Value {
    /// Nobody has been here yet.
    New,
    Any,
    /// The address of this one of the function's statics.
    Static(u32),
    /// What is in this one of the statics whose low half is 0 and which never change: the starts of V8's heaps.
    Base(u8),
    /// The high half of that, moved down.
    High(u8),
    /// A pointer to the C function whose address is in this static: it points behind that word.
    Pointer(u32),
    /// The address of that function.
    Code(u32),
}

/// What another instruction can take over, so that it doesn't read `register` any more.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fold {
    No,
    /// The address of a static: `[r]` can be `[rip + static]`.
    Place(u32),
    /// The start of a heap: `add x, r` can be `add x, [rip + static]`.
    Base(u8),
    /// The address of a C function: `call r` can be `call [rip + static]`.
    Code(u32),
}

/// How many instructions went, by reason.
#[derive(Default)]
pub struct Sums {
    pub dead: usize,
    pub addresses: usize,
    pub loads: usize,
    pub calls: usize,
    pub masks: usize,
    pub halves: usize,
    pub bytes: i64,
}

struct Pass<'a, 'b> {
    function: &'a Function<'b>,
    all: Vec<Instruction>,
    /// Where each block's instructions start, and an end.
    starts: Vec<usize>,
    statics: Vec<Symbol>,
    bases: &'a [Symbol],
    /// The words of C's functions.
    words: &'a [Symbol],
    values: Vec<[Value; 16]>,
    folds: Vec<Fold>,
}

/// Improves the function, and says whether anything changed. `bases` are the statics with the starts of the heaps, and `words` are those with the addresses of C's functions.
pub fn polish(function: &mut Function, bases: &[Symbol], words: &[Symbol], sums: &mut Sums) -> bool {
    if function.calls_itself_inside() {
        return false;
    }
    let before = function.code.len();
    let mut has_changed = false;
    for _ in 0..4 {
        let mut count = 0;
        for is_first in [true, false] {
            let changes = Pass::new(function, bases, words).run(is_first, sums);
            if !changes.is_empty() {
                function.replace(&changes);
                count += changes.len();
            }
        }
        if count == 0 {
            break;
        }
        has_changed = true;
    }
    sums.bytes += before as i64 - function.code.len() as i64;
    has_changed
}

impl<'a, 'b> Pass<'a, 'b> {
    fn new(function: &'a Function<'b>, bases: &'a [Symbol], words: &'a [Symbol]) -> Self {
        let (mut all, mut starts, mut statics) = (Vec::new(), Vec::new(), Vec::new());
        let mut row = 0;
        for block in &function.blocks {
            starts.push(all.len());
            let mut at = block.start;
            while at < block.end {
                let end = at + crate::code::length(&function.code, at as usize) as u32;
                let mut it = read(&function.code, at, end);
                while row < function.relocations.len() && function.relocations[row].offset < end {
                    // There is never more than one.
                    it.row = row as u32 + 1;
                    row += 1;
                }
                if it.row > 0 && (it.has_constant || !matches!(function.relocations[it.row as usize - 1].field, NEAR | ADDRESS) && !matches!(it.kind, Kind::Call | Kind::Leave)) {
                    it.kind = Kind::Other;
                }
                all.push(it);
                at = end;
            }
        }
        starts.push(all.len());
        for it in &function.relocations {
            if it.field == ADDRESS && !statics.contains(&it.target) {
                statics.push(it.target);
            }
        }
        Pass { function, all, starts, statics, bases, words, values: Vec::new(), folds: Vec::new() }
    }

    fn relocation(&self, it: &Instruction) -> Option<&Relocation> {
        if it.row == 0 { None } else { Some(&self.function.relocations[it.row as usize - 1]) }
    }

    fn successors(&self, block: usize) -> Vec<u32> {
        let it = &self.function.blocks[block];
        match it.next {
            Next::Falls => vec![block as u32 + 1],
            Next::Jump(to) => vec![to],
            Next::Branch(_, to) => vec![to, block as u32 + 1],
            Next::Stops if it.table > 0 => self.function.tables[it.table as usize - 1].1.clone(),
            Next::Stops => Vec::new(),
        }
    }

    /// Which of the heaps' starts it is.
    fn number_of(&self, target: Symbol) -> Option<u8> {
        self.bases.iter().position(|it| *it == target).map(|it| it as u8)
    }

    /// The heap whose start, or the high half of it, is read here.
    fn loads_base(&self, it: &Instruction, values: &[Value; 16]) -> Option<Value> {
        let memory = it.memory?;
        if it.kind != Kind::Move || it.width < 4 || memory.index != NONE {
            return None;
        }
        if memory.is_static {
            let relocation = self.relocation(it).filter(|other| other.field == NEAR && it.width == 8)?;
            return self.number_of(relocation.target).map(Value::Base);
        }
        let Some(Value::Static(number)) = values.get(memory.base as usize) else {
            return None;
        };
        let number = self.number_of(self.statics[*number as usize])?;
        match (it.width, memory.offset) {
            (8, 0) => Some(Value::Base(number)),
            (4, 4) => Some(Value::High(number)),
            _ => None,
        }
    }

    /// The start of a heap after a shift: its high half, or the whole again.
    fn shifts_base(&self, it: &Instruction, values: &[Value; 16]) -> Option<Value> {
        if it.width != 8 || it.from != NONE || it.constant != 32 || it.to >= NONE {
            return None;
        }
        match (it.kind, values[it.to as usize]) {
            (Kind::Shift(5), Value::Base(number)) => Some(Value::High(number)),
            (Kind::Shift(4), Value::High(number)) => Some(Value::Base(number)),
            _ => None,
        }
    }

    /// What it finds on its way from the word of a C function to the function.
    fn follows_word(&self, it: &Instruction, values: &[Value; 16]) -> Option<Value> {
        let memory = it.memory?;
        if it.width != 8 || memory.index != NONE || memory.base == NONE {
            return None;
        }
        match (values[memory.base as usize], it.kind) {
            (Value::Static(number), Kind::Address) if memory.offset == 8 && self.words.contains(&self.statics[number as usize]) => Some(Value::Pointer(number)),
            (Value::Pointer(number), Kind::Move) if memory.offset == -8 => Some(Value::Code(number)),
            _ => None,
        }
    }

    /// Whether it calls a C function by its word.
    fn calls_word(&self, it: &Instruction, fold: Fold) -> bool {
        matches!(fold, Fold::Code(_)) || it.memory.is_some_and(|it| it.is_static) && self.relocation(it).is_some_and(|it| self.words.contains(&it.target))
    }

    fn step(&self, it: &Instruction, values: &mut [Value; 16]) {
        let new = match it.kind {
            Kind::Compare | Kind::Test | Kind::Look => return,
            Kind::Call | Kind::Other => {
                for register in 0..16 {
                    if it.kind == Kind::Other || SCRATCH & low(register) != 0 {
                        values[register as usize] = Value::Any;
                    }
                }
                return;
            }
            Kind::Address if it.row == 0 => self.follows_word(it, values).unwrap_or(Value::Any),
            Kind::Address => {
                let relocation = self.relocation(it).filter(|it| it.field == ADDRESS);
                let number = relocation.and_then(|it| self.statics.iter().position(|other| *other == it.target));
                number.map_or(Value::Any, |it| Value::Static(it as u32))
            }
            Kind::Move if it.width == 8 && it.from != NONE => values[it.from as usize],
            Kind::Move => self.loads_base(it, values).or_else(|| self.follows_word(it, values)).unwrap_or(Value::Any),
            Kind::Shift(_) => self.shifts_base(it, values).unwrap_or(Value::Any),
            _ => Value::Any,
        };
        if it.to < NONE {
            values[it.to as usize] = new;
        }
    }

    /// What is in the registers where each block starts.
    fn find_values(&mut self) {
        let count = self.function.blocks.len();
        self.values = vec![[Value::New; 16]; count];
        self.values[0] = [Value::Any; 16];
        let mut waiting: Vec<u32> = vec![0];
        let mut is_waiting = vec![false; count];
        is_waiting[0] = true;
        while let Some(block) = waiting.pop() {
            let block = block as usize;
            is_waiting[block] = false;
            let mut values = self.values[block];
            for k in self.starts[block]..self.starts[block + 1] {
                self.step(&self.all[k], &mut values);
            }
            for next in self.successors(block) {
                let next = next as usize;
                let mut has_changed = false;
                for register in 0..16 {
                    let (old, new) = (self.values[next][register], values[register]);
                    if old != new && old != Value::Any && new != Value::New {
                        self.values[next][register] = if old == Value::New { new } else { Value::Any };
                        has_changed = true;
                    }
                }
                if has_changed && !is_waiting[next] {
                    is_waiting[next] = true;
                    waiting.push(next as u32);
                }
            }
        }
    }

    /// Whether the start of a heap is written here. Then it isn't the same before and after.
    fn writes_base(&self) -> bool {
        (0..self.function.blocks.len()).any(|block| {
            let mut values = self.values[block];
            self.all[self.starts[block]..self.starts[block + 1]].iter().any(|it| {
                let is_own = match it.memory {
                    Some(memory) if memory.is_static => self.relocation(it).is_some_and(|it| self.bases.contains(&it.target)),
                    Some(memory) if memory.base < NONE => match values[memory.base as usize] {
                        Value::Static(number) => self.bases.contains(&self.statics[number as usize]),
                        _ => false,
                    },
                    _ => false,
                };
                self.step(it, &mut values);
                is_own && matches!(it.kind, Kind::Store | Kind::Update)
            })
        })
    }

    /// Which instructions could do without the register that has an address or the heap's start.
    fn find_folds(&mut self) {
        self.folds = vec![Fold::No; self.all.len()];
        let mut uses = vec![(0u32, 0u32); self.statics.len()];
        for block in 0..self.function.blocks.len() {
            let mut values = self.values[block];
            for k in self.starts[block]..self.starts[block + 1] {
                let it = self.all[k];
                if it.kind == Kind::Address && it.row > 0 {
                    let target = self.relocation(&it).unwrap().target;
                    if let Some(number) = self.statics.iter().position(|other| *other == target) {
                        uses[number].1 += 1;
                    }
                }
                self.folds[k] = self.fold_of(&it, &values);
                if let Fold::Place(number) = self.folds[k] {
                    uses[number as usize].0 += 1;
                }
                self.step(&it, &mut values);
            }
        }
        // An address in the instruction is four bytes longer than one in a register.
        for it in &mut self.folds {
            if let Fold::Place(number) = *it {
                let (count, addresses) = uses[number as usize];
                if count > 3 * addresses && !self.bases.contains(&self.statics[number as usize]) {
                    *it = Fold::No;
                }
            }
        }
    }

    fn fold_of(&self, it: &Instruction, values: &[Value; 16]) -> Fold {
        if let Kind::Math(0 | 1) = it.kind {
            if it.width == 8 && it.from < NONE && it.to < NONE && it.from != it.to {
                if let Value::Base(number) = values[it.from as usize] {
                    return Fold::Base(number);
                }
            }
        }
        if let (Kind::Call | Kind::Leave, Some(Value::Code(number))) = (it.kind, values.get(it.from as usize)) {
            return Fold::Code(*number);
        }
        let Some(memory) = it.memory else {
            return Fold::No;
        };
        if memory.base == NONE || memory.index != NONE || matches!(it.kind, Kind::Other | Kind::Address) {
            return Fold::No;
        }
        let Value::Static(number) = values[memory.base as usize] else {
            return Fold::No;
        };
        let is_written = matches!(it.kind, Kind::Move | Kind::Extend | Kind::Compute) && it.width >= 4;
        let is_read = it.from == memory.base || it.to == memory.base && !is_written;
        // The linker knows no distance to a place within a static, or from anywhere but the instruction's end.
        if is_read || memory.offset != 0 || it.tail != 0 {
            return Fold::No;
        }
        Fold::Place(number)
    }

    /// What is live before it, from what is live after it, and whether nobody reads what it does.
    fn before(&self, it: &Instruction, live: u64, fold: Fold, is_base: bool) -> (u64, bool) {
        let mut memory = 0;
        if let Some(it) = it.memory {
            memory = both(it.index) | if matches!(fold, Fold::Place(_)) { 0 } else { both(it.base) };
        }
        let from = if matches!(fold, Fold::Base(_) | Fold::Code(_)) { NONE } else { it.from };
        let arguments = if self.calls_word(it, fold) { C_ARGUMENTS } else { ARGUMENTS };
        let is_wide = it.width == 8;
        let has_flags = live & FLAGS != 0;
        let (is_low, is_high) = (live & low(it.to) != 0, live & (low(it.to) << 16) != 0);
        let is_read = is_low || is_high;
        // What a write of all of `to` leaves.
        let rest = if it.width >= 4 { live & !both(it.to) } else { live };
        let part = |register: u8, is_all: bool| if is_all { both(register) } else { low(register) };
        match it.kind {
            Kind::Nothing => (live, false),
            Kind::Move | Kind::Constant | Kind::Extend => {
                let is_dead = if it.width >= 4 { !is_read } else { !is_low };
                if is_dead && (it.memory.is_none() || is_base) {
                    return (live, true);
                }
                let mut before = rest | memory;
                if from < NONE {
                    if it.kind == Kind::Move && is_wide {
                        before |= if is_low { low(from) } else { 0 } | if is_high { low(from) << 16 } else { 0 };
                    } else {
                        before |= low(from);
                    }
                }
                (before, false)
            }
            Kind::Address => {
                if !is_read {
                    return (live, true);
                }
                let Some(place) = it.memory else {
                    return (ALL, false);
                };
                let is_all = is_wide && is_high;
                (rest | if place.base < NONE { part(place.base, is_all) } else { 0 } | if place.index < NONE { part(place.index, is_all) } else { 0 }, false)
            }
            Kind::Math(2 | 3) => (live | FLAGS | both(it.to) | both(from) | memory, false),
            Kind::Math(number) => {
                let is_zero = it.from == it.to && it.from < NONE && matches!(number, 5 | 6);
                let is_dead = !has_flags && if it.width >= 4 { !is_read } else { !is_low };
                if is_dead && it.memory.is_none() {
                    return (live, true);
                }
                let is_all = is_wide && (is_high || has_flags);
                let own = if is_zero && it.width >= 4 { 0 } else { part(it.to, is_all) | if from < NONE { part(from, is_all) } else { 0 } };
                (rest & !FLAGS | own | memory, false)
            }
            Kind::Compare | Kind::Test => {
                if !has_flags && it.memory.is_none() {
                    return (live, true);
                }
                (live & !FLAGS | part(it.to, is_wide) | if from < NONE { part(from, is_wide) } else { 0 } | memory, false)
            }
            Kind::Shift(number) => {
                if !is_read && !has_flags {
                    return (live, true);
                }
                let is_all = is_wide && (is_high || has_flags || number != 4);
                let kept = if it.from == NONE && number >= 4 && it.constant != 0 { rest & !FLAGS } else { rest };
                (kept | part(it.to, is_all) | if from < NONE { low(from) } else { 0 }, false)
            }
            Kind::Single(number) => {
                if !is_read && !has_flags {
                    return (live, true);
                }
                (if number == 3 { rest & !FLAGS } else { rest } | part(it.to, is_wide), false)
            }
            Kind::Multiply => {
                let is_all = is_wide && (is_high || has_flags);
                let own = if it.has_constant { 0 } else { part(it.to, is_all) };
                (rest & !FLAGS | own | if from < NONE { part(from, is_all) } else { 0 } | memory, false)
            }
            Kind::Choose => {
                if !is_read && it.memory.is_none() {
                    return (live, true);
                }
                let is_all = is_wide && is_high;
                (rest | FLAGS | part(it.to, is_all) | if from < NONE { part(from, is_all) } else { 0 } | memory, false)
            }
            Kind::Set => if is_low { (live | FLAGS, false) } else { (live, true) },
            Kind::Store => (live | both(from) | memory, false),
            Kind::Update => (live | FLAGS | both(from) | memory, false),
            Kind::Look => (live | both(it.to) | both(from) | memory, false),
            Kind::Compute => (rest | both(from) | memory, false),
            Kind::Push => (live | both(from) | memory | both(RSP), false),
            Kind::Pop => (live & !both(it.to) | both(RSP), false),
            Kind::Call => (live & !SCRATCH & !FLAGS | arguments | both(from) | memory | both(RSP) | both(14) | both(15), false),
            Kind::Leave => (live | arguments | SAVED | both(from) | memory, false),
            Kind::Return => (RESULTS | SAVED, false),
            Kind::Trap => (both(RSP), false),
            Kind::Vector => (live | memory, false),
            Kind::Other => (ALL, false),
        }
    }

    /// `or x, r` with the heap's start in `r` changes the high half only.
    fn is_only_high(&self, it: &Instruction, live: u64, values: &[Value; 16]) -> bool {
        let Kind::Math(0 | 1) = it.kind else {
            return false;
        };
        let is_base = match it.memory {
            None => it.from < NONE && it.from != it.to && matches!(values[it.from as usize], Value::Base(_)),
            Some(memory) => {
                let relocation = self.relocation(it).filter(|it| self.bases.contains(&it.target) && it.field == NEAR);
                memory.is_static && relocation.is_some()
            }
        };
        is_base && it.to < NONE && it.width == 8 && live & (FLAGS | low(it.to) << 16) == 0
    }

    fn end_of(&self, block: usize, starts: &[u64]) -> u64 {
        let mut live = 0;
        for next in self.successors(block) {
            live |= starts[next as usize];
        }
        if let Next::Branch(_, _) = self.function.blocks[block].next {
            live |= FLAGS;
        }
        live
    }

    /// The changes of one round. The first kind lets the addresses of statics and the heap's start go, and what nobody reads. The second needs to know what
    /// is live in the code as it is.
    fn run(mut self, is_first: bool, sums: &mut Sums) -> Vec<Change> {
        self.find_values();
        if self.writes_base() {
            self.bases = &[];
            self.find_values();
        }
        self.find_folds();
        if !is_first {
            self.folds.fill(Fold::No);
        }
        let count = self.function.blocks.len();
        // The values at each instruction, and whether it loads something that is known.
        let mut is_base = vec![false; self.all.len()];
        let mut values_at: Vec<[Value; 16]> = Vec::with_capacity(self.all.len());
        for block in 0..count {
            let mut values = self.values[block];
            for k in self.starts[block]..self.starts[block + 1] {
                is_base[k] = self.loads_base(&self.all[k], &values).is_some() || self.follows_word(&self.all[k], &values).is_some();
                values_at.push(values);
                self.step(&self.all[k], &mut values);
            }
        }

        let mut live_at = vec![0u64; count];
        let mut is_dead = vec![false; self.all.len()];
        let mut after = vec![0u64; self.all.len()];
        loop {
            let mut has_changed = false;
            for block in (0..count).rev() {
                let mut live = self.end_of(block, &live_at);
                for k in (self.starts[block]..self.starts[block + 1]).rev() {
                    let it = &self.all[k];
                    after[k] = live;
                    if self.is_only_high(it, live, &values_at[k]) {
                        is_dead[k] = true;
                        continue;
                    }
                    (live, is_dead[k]) = if it.kind == Kind::Leave && self.function.blocks[block].table > 0 && k + 1 == self.starts[block + 1] {
                        (live | both(it.from) | it.memory.map_or(0, |it| both(it.base) | both(it.index)), false)
                    } else {
                        self.before(it, live, self.folds[k], is_base[k])
                    };
                }
                if live != live_at[block] {
                    live_at[block] = live;
                    has_changed = true;
                }
            }
            if !has_changed {
                break;
            }
        }

        let mut changes: Vec<Change> = Vec::new();
        if !is_first {
            let mut is_changed = is_dead;
            is_changed.fill(false);
            for k in 0..self.all.len() {
                let it = &self.all[k];
                if let (Some(Value::Base(number)), 0) = (self.shifts_base(it, &values_at[k]), after[k] & FLAGS) {
                    let new = [0x48 | (it.to >> 3) << 2, 0x8B, (it.to & 7) << 3 | 5, 0, 0, 0, 0];
                    changes.push(Change::new(it.start, &new, Some(Relocation { offset: 3, field: NEAR, more: 0, target: self.bases[number as usize] })));
                    is_changed[k] = true;
                    sums.halves += 1;
                }
            }
            for block in 0..count {
                self.fold_loads(block, &after, &mut is_changed, &mut changes, sums);
                self.shorten(block, &after, &mut is_changed, &mut changes, sums);
            }
            changes.sort_by_key(|it| it.at);
            return changes;
        }

        // Where a register still has what it had: the instruction that put it there stays.
        let mut kept: Vec<u32> = vec![0xFFFF; count];
        loop {
            let mut has_changed = false;
            for block in 0..count {
                let mut own = kept[block];
                for k in self.starts[block]..self.starts[block + 1] {
                    own = self.kept_after(k, own, &is_dead);
                }
                for next in self.successors(block) {
                    let new = kept[next as usize] & own;
                    has_changed |= new != kept[next as usize];
                    kept[next as usize] = new;
                }
            }
            if !has_changed {
                break;
            }
        }
        for block in 0..count {
            let mut own = kept[block];
            for k in self.starts[block]..self.starts[block + 1] {
                let it = self.all[k];
                if is_dead[k] {
                    changes.push(Change::none(it.start));
                    if it.kind == Kind::Address && it.row > 0 { sums.addresses += 1 } else { sums.dead += 1 }
                } else if self.folds[k] != Fold::No {
                    let register = if let Fold::Place(_) = self.folds[k] { it.memory.unwrap().base } else { it.from };
                    if own & 1 << register == 0 {
                        changes.push(self.with_static(&it, self.folds[k]));
                        sums.calls += usize::from(matches!(self.folds[k], Fold::Code(_)));
                    }
                }
                own = self.kept_after(k, own, &is_dead);
            }
        }
        changes
    }

    fn kept_after(&self, k: usize, own: u32, is_dead: &[bool]) -> u32 {
        let it = &self.all[k];
        if it.to >= NONE || matches!(it.kind, Kind::Compare | Kind::Test | Kind::Look) {
            return own;
        }
        if is_dead[k] { own & !(1 << it.to) } else { own | 1 << it.to }
    }

    /// The instruction with the static itself as its address.
    fn with_static(&self, it: &Instruction, fold: Fold) -> Change {
        let own = &self.function.code[it.start as usize..it.end as usize];
        let mut new = Vec::with_capacity(12);
        let target = match fold {
            Fold::Base(base) => {
                let Kind::Math(number) = it.kind else {
                    unreachable!()
                };
                new.extend_from_slice(&[0x48 | (it.to >> 3) << 2, number << 3 | 3, (it.to & 7) << 3 | 5]);
                self.bases[base as usize]
            }
            Fold::Place(number) => {
                let form = it.form as usize;
                put_head(&own[..form], it.width == 1, &mut new);
                new.push(own[form] & 0x38 | 5);
                self.statics[number as usize]
            }
            Fold::Code(number) => {
                new.extend_from_slice(&[0xFF, if it.kind == Kind::Call { 0x15 } else { 0x25 }]);
                self.statics[number as usize]
            }
            Fold::No => unreachable!(),
        };
        let at = new.len() as u32;
        new.extend_from_slice(&[0; 4]);
        Change::new(it.start, &new, Some(Relocation { offset: at, field: NEAR, more: 0, target }))
    }

    /// `mov r, [m]` and then `add x, r`, within a block.
    fn fold_loads(&self, block: usize, after: &[u64], is_changed: &mut [bool], changes: &mut Vec<Change>, sums: &mut Sums) {
        let end = self.starts[block + 1];
        for k in self.starts[block]..end {
            let load = self.all[k];
            let Some(memory) = load.memory else {
                continue;
            };
            if is_changed[k] || load.kind != Kind::Move || load.width < 4 {
                continue;
            }
            let register = load.to;
            for j in k + 1..end {
                let it = self.all[j];
                let is_here = it.from == register || it.to == register || it.memory.is_some_and(|it| it.base == register || it.index == register);
                if is_here {
                    if !is_changed[j] && it.memory.is_none() && it.width == load.width && after[j] & both(register) == 0 {
                        if let Some(new) = self.with_load(&load, &it) {
                            changes.push(Change::none(load.start));
                            changes.push(new);
                            (is_changed[k], is_changed[j]) = (true, true);
                            sums.loads += 1;
                        }
                    }
                    break;
                }
                // Loads stay in their order: the first may tell that another thread is done.
                let is_free = it.memory.is_none() && !matches!(it.kind, Kind::Other | Kind::Push | Kind::Pop | Kind::Call | Kind::Leave | Kind::Return | Kind::Trap) || it.kind == Kind::Address;
                let is_moved = it.to < NONE && (it.to == memory.base || it.to == memory.index) && !matches!(it.kind, Kind::Compare | Kind::Test | Kind::Look);
                if !is_free || is_moved {
                    break;
                }
            }
        }
    }

    /// `it` with the load's address in the place of the register that the load fills.
    fn with_load(&self, load: &Instruction, it: &Instruction) -> Option<Change> {
        let register = load.to;
        let (op, other, constant) = match it.kind {
            Kind::Math(number) if it.from == register && it.to != register && it.to < NONE && number != 2 && number != 3 => (number << 3 | 3, it.to, None),
            // The same the other way round would leave the result in the wrong register.
            Kind::Compare if it.has_constant && it.to == register => {
                (if is_near(it.constant) { 0x83 } else { 0x81 }, 7, Some(it.constant))
            }
            Kind::Compare if it.from == register && it.to != register => (0x3B, it.to, None),
            Kind::Compare if it.to == register && it.from != register && it.from < NONE => (0x39, it.from, None),
            Kind::Test if it.from == register && it.to == register => (0x83, 7, Some(0)),
            Kind::Test if it.from == register && it.to < NONE => (0x85, it.to, None),
            Kind::Test if it.to == register && it.from < NONE => (0x85, it.from, None),
            _ => return None,
        };
        // The function's own constants have no relocation, and `Function` keeps their distances for instructions that stay.
        if load.memory.unwrap().is_static && (constant.is_some() || load.row == 0) {
            return None;
        }
        let own = &self.function.code[load.start as usize..load.end as usize];
        let form = load.form as usize;
        let old = if own[0] & 0xF0 == 0x40 { own[0] } else { 0 };
        if form != 1 + usize::from(old != 0) {
            return None;
        }
        let rex = old & 0x4B | (other >> 3) << 2;
        let mut new = Vec::with_capacity(16);
        if rex & 15 != 0 {
            new.push(0x40 | rex);
        }
        new.push(op);
        let start = new.len();
        new.push(own[form] & 0xC7 | (other & 7) << 3);
        new.extend_from_slice(&own[form + 1..]);
        match constant {
            Some(value) if is_near(value) => new.push(value as i8 as u8),
            Some(value) => new.extend_from_slice(&(value as i32).to_le_bytes()),
            None => {}
        }
        let relocation = self.relocation(load).map(|it| Relocation { offset: start as u32 + 1, ..*it });
        Some(Change::new(it.start, &new, relocation))
    }

    fn shorten(&self, block: usize, after: &[u64], is_changed: &mut [bool], changes: &mut Vec<Change>, sums: &mut Sums) {
        // Bits that may be set in each register.
        let mut bits = [u64::MAX; 16];
        for k in self.starts[block]..self.starts[block + 1] {
            let it = self.all[k];
            let is_free = after[k] & FLAGS == 0;
            if !is_changed[k] {
                let new: Option<Vec<u8>> = match it.kind {
                    Kind::Address if it.to == RSP && is_free && it.width == 8 => it.memory.filter(|it| it.base == RSP && it.index == NONE).map(|it| move_stack(it.offset)),
                    Kind::Constant if it.constant == 0 && it.row == 0 && is_free && it.width >= 4 => {
                        let number = it.to & 7;
                        let form = 0xC0 | number << 3 | number;
                        Some(if it.to < 8 { vec![0x31, form] } else { vec![0x45, 0x31, form] })
                    }
                    Kind::Math(4) if it.has_constant && it.to < NONE && it.width >= 4 && it.memory.is_none() => {
                        let mask = if it.width == 4 { it.constant as u32 as u64 } else { it.constant as u64 };
                        let possible = if it.width == 4 { bits[it.to as usize] & 0xFFFF_FFFF } else { bits[it.to as usize] };
                        let next = self.all.get(k + 1).filter(|_| k + 1 < self.starts[block + 1] && !is_changed[k + 1]);
                        let is_shifted = next.is_some_and(|next| {
                            next.kind == Kind::Shift(5) && next.from == NONE && next.to == it.to && next.width == it.width && next.constant > 0
                                && possible >> next.constant & !(mask >> next.constant) == 0
                        });
                        // `and` of 32 bits clears the high half.
                        let is_same = is_free && possible & !mask == 0 && (it.width == 8 || bits[it.to as usize] <= 0xFFFF_FFFF);
                        if is_same || is_shifted {
                            sums.masks += 1;
                            Some(Vec::new())
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                if let Some(new) = new {
                    if new.len() < (it.end - it.start) as usize {
                        changes.push(Change::new(it.start, &new, None));
                        is_changed[k] = true;
                    }
                }
            }
            if it.to < NONE && !matches!(it.kind, Kind::Compare | Kind::Test | Kind::Look) {
                let old = bits[it.to as usize];
                let width = if it.width == 4 { 0xFFFF_FFFF } else { u64::MAX };
                bits[it.to as usize] = match it.kind {
                    Kind::Extend if it.width >= 4 => self.extended_bits(&it) & width,
                    Kind::Move if it.width == 4 && it.from < NONE => bits[it.from as usize] & width,
                    Kind::Move if it.width == 8 && it.from < NONE => bits[it.from as usize],
                    Kind::Move if it.width == 4 => width,
                    Kind::Constant if it.width == 4 => it.constant as u32 as u64,
                    Kind::Math(4) if it.has_constant && it.width == 4 => old & it.constant as u32 as u64,
                    Kind::Math(4) if it.has_constant && it.width == 8 => old & it.constant as u64,
                    Kind::Shift(5) if it.from == NONE && it.width >= 4 => (old & width) >> it.constant,
                    _ if it.width == 4 => width,
                    _ => u64::MAX,
                };
            }
            if matches!(it.kind, Kind::Call | Kind::Other) {
                bits = [u64::MAX; 16];
            }
        }
    }

    fn extended_bits(&self, it: &Instruction) -> u64 {
        if it.form < 2 {
            return u64::MAX;
        }
        // Two bytes before the registers: 0F, and which one it is.
        let op = self.function.code[it.start as usize + it.form as usize - 1];
        let has_two = self.function.code[it.start as usize + it.form as usize - 2] == 0x0F;
        match op {
            0xB6 if has_two => 0xFF,
            0xB7 if has_two => 0xFFFF,
            _ => u64::MAX,
        }
    }
}

/// `add rsp, n`, or `sub`.
fn move_stack(offset: i32) -> Vec<u8> {
    let (form, count) = if offset < 0 && offset != -128 || offset == 128 { (0xEC, -(offset as i64)) } else { (0xC4, offset as i64) };
    let mut new = vec![0x48, if is_near(count) { 0x83 } else { 0x81 }, form];
    if is_near(count) {
        new.push(count as i8 as u8);
    } else {
        new.extend_from_slice(&(count as i32).to_le_bytes());
    }
    new
}

/// All that comes before an instruction's registers, for an address without any.
fn put_head(head: &[u8], is_byte: bool, new: &mut Vec<u8>) {
    let mut i = 0;
    while matches!(head[i], 0x66 | 0xF2 | 0xF3 | 0xF0 | 0x2E | 0x3E | 0x64 | 0x65) {
        new.push(head[i]);
        i += 1;
    }
    if head[i] & 0xF0 == 0x40 {
        let rex = head[i] & 0x4C;
        if rex != 0x40 || is_byte {
            new.push(rex);
        }
        i += 1;
    } else if head[i] == 0xC4 {
        // VEX has the bits the other way round.
        new.extend_from_slice(&[0xC4, head[i + 1] | 0x60]);
        i += 2;
    }
    new.extend_from_slice(&head[i..]);
}
