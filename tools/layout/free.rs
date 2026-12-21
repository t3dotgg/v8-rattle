//! Frees our code from r14 and r15, so that V8's machine code can call each function of ours as it calls C's.
//!
//! Where a function of Rattle's starts, r14 has to be the distance to this thread's own thread locals and r15 the lowest address of the stack. In V8's machine
//! code both are something else, so rt/native/machine_code.S has stubs that set them, which costs ten instructions, a second call and a line of the cache.
//! But all that functions do with them is a copy of r14 before each use of a thread local (`mov r, r14`), and tests of the stack against r15. Here the copy
//! becomes a load of the thread local `rt_r14`, in which crates/rt has the same number for its stubs, and the tests go (`Function::drop_tests`).
//!
//! Every function has to be free, since it may run below one that machine code called. If all are, `rt::machine_code::FREE` becomes 2, and there are no stubs
//! any more. If one isn't, the program keeps its stubs, and all is right as well: `rt_r14` and r14 are the same there.
//!
//! What the linker writes tests the stack as well, in front of each function of C. `Program` takes that out of the finished program, and all else that is for nothing there.

use crate::code::{Change, Function, HOT, length, names_kept, study};
use crate::object::{Definition, word32, word64, write_code};
use std::collections::HashMap;

/// The end of the name of the variable that says it.
pub const FLAG: &[u8] = b"::machine_code::FREE";

/// `mov to, r14`, in both forms.
fn copy_of_thread(code: &[u8]) -> Option<u8> {
    match code {
        [0x49 | 0x4D, 0x8B, form] if form & 0xC7 == 0xC6 => Some(form >> 3 & 7 | (code[0] & 4) << 1),
        [0x4C | 0x4D, 0x89, form] if form & 0xF8 == 0xF0 => Some(form & 7 | (code[0] & 1) << 3),
        _ => None,
    }
}

/// `mov to, fs:[thread]`
fn load(to: u8, thread: i32) -> [u8; 9] {
    let distance = thread.to_le_bytes();
    [0x64, 0x48 | (to & 8) >> 1, 0x8B, (to & 7) << 3 | 4, 0x25, distance[0], distance[1], distance[2], distance[3]]
}

/// Takes r14 out of a function without tests of the stack. `thread` is where `rt_r14` is, from the thread pointer. Gives the number of its copies, or nothing if
/// it needs one of the two in another way.
pub fn free(function: &mut Function, thread: i32) -> Option<usize> {
    let mut changes = Vec::new();
    for it in &function.blocks {
        let mut at = it.start;
        while at < it.end {
            let end = at + length(&function.code, at as usize) as u32;
            let own = &function.code[at as usize..end as usize];
            if names_kept(own) {
                changes.push(Change::new(at, &load(copy_of_thread(own)?, thread), None));
            }
            at = end;
        }
    }
    if !changes.is_empty() {
        function.replace(&changes);
    }
    Some(changes.len())
}

/// The same for a definition that stays where it is, after `change`, which says whether it did anything. Without `thread`, in a library, r14 and r15 stay what they are, and so do tests for
/// more than `untested` bytes. Gives its new form, or nothing if it is as it was.
pub fn free_definition(it: &Definition, thread: Option<i32>, untested: u32, change: impl FnOnce(&mut Function) -> bool) -> Option<Option<Vec<u8>>> {
    let (code, relocations) = it.code.as_ref()?;
    let mut function = study(code, relocations)?;
    let tests = function.drop_tests(untested);
    let is_changed = change(&mut function);
    let freed = thread.map_or(Some(0), |it| free(&mut function, it))?;
    if tests + freed == 0 && !is_changed {
        return Some(None);
    }
    let order: Vec<u32> = (0..function.blocks.len() as u32).collect();
    let parts = function.arrange([&order, &[], &[], &[]], HOT, None);
    assert!(parts.crossings.is_empty());
    let mut out = Vec::new();
    write_code(it.symbol, it.name, it.interface, &parts.code[HOT], &parts.relocations[HOT], &mut out);
    Some(Some(out))
}

/// A finished program: its bytes, where the segments with code are in it and in memory (offset, address, size), and what is in words of its own that have an address of
/// its own.
pub struct Program {
    pub bytes: Vec<u8>,
    segments: Vec<(usize, u64, usize)>,
    words: HashMap<u64, u64>,
}

/// What the linker puts in front of a function of C, `NAME::adapter`, if that needs no more than words in registers. It writes the arguments to the stack, makes a frame
/// whose address it rounds, and reads them again. But a frame of ours is round already, and C has the same registers for words. So all that it has to do is to bring
/// arguments and results of less than 64 bits into the form that the other side wants.
struct Adapter<'a> {
    function: u64,
    /// The instructions that do it.
    before: Vec<&'a [u8]>,
    after: Vec<&'a [u8]>,
}

/// Bytes that are read from the front.
struct Code<'a>(&'a [u8]);

impl<'a> Code<'a> {
    /// Whether it goes on with these.
    fn skip(&mut self, bytes: &[u8]) -> bool {
        let is_there = self.0.starts_with(bytes);
        if is_there {
            self.0 = &self.0[bytes.len()..];
        }
        is_there
    }

    fn word(&mut self) -> u32 {
        let word = word32(self.0, 0);
        self.0 = &self.0[4..];
        word
    }

    /// `mov [r10 - n], register`, or the other way, with `op`. Gives the register and n.
    fn slot(&mut self, op: u8) -> Option<(u8, u8)> {
        match *self.0 {
            [prefix @ (0x49 | 0x4D), it, form, distance, ..] if it == op && form & 0xC7 == 0x42 => {
                self.0 = &self.0[4..];
                Some((form >> 3 & 7 | (prefix & 4) << 1, distance.wrapping_neg()))
            }
            _ => None,
        }
    }

    /// An instruction that makes a register out of its own low part: `movsxd`, `movzx`, `movsx`, `mov` of 32 bits, or `and r, 1`.
    fn narrow(&mut self) -> Option<&'a [u8]> {
        let start = usize::from(self.0[0] & 0xF0 == 0x40);
        let len = match self.0[start..] {
            [0x63 | 0x8B | 0x89, form, ..] if form >> 6 == 3 => 2,
            [0x0F, 0xB6 | 0xB7 | 0xBE | 0xBF, form, ..] if form >> 6 == 3 => 3,
            [0x83, form, 1, ..] if form & 0xF8 == 0xE0 => 3,
            _ => return None,
        };
        let (own, rest) = self.0.split_at(start + len);
        self.0 = rest;
        Some(own)
    }
}

impl<'a> Adapter<'a> {
    fn read(code: &'a [u8], address: u64) -> Option<Adapter<'a>> {
        let mut it = Code(code);
        let mut slots = [u8::MAX; 256];
        if !it.skip(&[0x4C, 0x8D, 0x54, 0x24, 0x08]) {
            return None;
        }
        while let Some((register, slot)) = it.slot(0x89) {
            slots[slot as usize] = register;
        }
        // `mov [rsp - 8], rbp`, `lea rbp, [rsp - 8]`, `mov rax, -bytes`
        if !(it.skip(&[0x48, 0x89, 0x6C, 0x24, 0xF8]) && it.skip(&[0x48, 0x8D, 0x6C, 0x24, 0xF8]) && it.skip(&[0x48, 0xC7, 0xC0])) {
            return None;
        }
        it.word();
        // `add rax, rsp`, `and rax, -16`, `cmp rax, r15`, `jl _overflow`, `mov rsp, rax`
        if !(it.skip(&[0x48, 0x03, 0xC4]) && it.skip(&[0x48, 0x83, 0xE0, 0xF0]) && it.skip(&[0x49, 0x3B, 0xC7, 0x0F, 0x8C])) {
            return None;
        }
        it.word();
        if !it.skip(&[0x48, 0x8B, 0xE0]) {
            return None;
        }
        while let Some((register, slot)) = it.slot(0x8B) {
            if slots[slot as usize] != register {
                return None;
            }
        }
        let (mut before, mut after) = (Vec::new(), Vec::new());
        while let Some(own) = it.narrow() {
            before.push(own);
        }
        if !it.skip(&[0xE8]) {
            return None;
        }
        let distance = it.word();
        let function = (address + (code.len() - it.0.len()) as u64).wrapping_add(distance as i32 as i64 as u64);
        // `lea r10, [rbp + 16]`, and the result to the stack and back.
        if !it.skip(&[0x4C, 0x8D, 0x55, 0x10]) {
            return None;
        }
        if let Some(to) = it.slot(0x89) {
            if to.0 != 0 || it.slot(0x8B) != Some(to) {
                return None;
            }
        }
        while let Some(own) = it.narrow() {
            after.push(own);
        }
        // `lea rsp, [rbp + 8]`, `mov rbp, [rbp]`, `ret`
        let is_end = it.skip(&[0x48, 0x8D, 0x65, 0x08]) && it.skip(&[0x48, 0x8B, 0x6D, 0x00]) && it.skip(&[0xC3]);
        is_end.then_some(Adapter { function, before, after })
    }

    /// The same at `address`, without what is for nothing.
    fn write(&self, address: u64) -> Vec<u8> {
        let mut new = Vec::new();
        if !self.after.is_empty() {
            new.extend_from_slice(&[0x48, 0x83, 0xEC, 0x08]);
        }
        new.extend(self.before.iter().copied().flatten());
        new.push(if self.after.is_empty() { 0xE9 } else { 0xE8 });
        new.extend_from_slice(&near(address + new.len() as u64 + 4, self.function));
        if !self.after.is_empty() {
            new.extend_from_slice(&[0x48, 0x83, 0xC4, 0x08]);
            new.extend(self.after.iter().copied().flatten());
            new.push(0xC3);
        }
        new
    }
}

/// The distance in a call or a jump that ends at `from`.
fn near(from: u64, to: u64) -> [u8; 4] {
    i32::try_from(to.wrapping_sub(from) as i64).expect("a function of C is too far away").to_le_bytes()
}

impl Program {
    pub fn new(bytes: Vec<u8>) -> Program {
        const LOADED: u32 = 1;
        const EXECUTABLE: u32 = 1;
        let (start, count) = (word64(&bytes, 0x20) as usize, word32(&bytes, 0x38) as usize & 0xFFFF);
        let is_code = |it: &usize| word32(&bytes, *it) == LOADED && word32(&bytes, it + 4) & EXECUTABLE != 0;
        let segments = (0..count).map(|i| start + 56 * i).filter(is_code);
        let segments = segments.map(|it| (word64(&bytes, it + 8) as usize, word64(&bytes, it + 16), word64(&bytes, it + 32) as usize)).collect();
        // The sections with relocations, and of these the ones that add the program's address to a number.
        const RELOCATIONS: u32 = 4;
        const RELATIVE: u64 = 8;
        let (start, count) = (word64(&bytes, 0x28) as usize, word32(&bytes, 0x3C) as usize & 0xFFFF);
        let sections = (0..count).map(|i| start + 64 * i).filter(|it| word32(&bytes, it + 4) == RELOCATIONS);
        let rows = sections.flat_map(|it| (0..word64(&bytes, it + 32) as usize / 24).map(move |i| (it, i))).map(|(it, i)| word64(&bytes, it + 24) as usize + 24 * i);
        let words = rows.filter(|it| word64(&bytes, it + 8) == RELATIVE).map(|it| (word64(&bytes, it), word64(&bytes, it + 16))).collect();
        Program { bytes, segments, words }
    }

    /// The code from `address` to the end of its segment.
    fn code(&mut self, address: u64) -> Option<&mut [u8]> {
        let (offset, start, size) = *self.segments.iter().find(|it| address.wrapping_sub(it.1) < it.2 as u64)?;
        Some(&mut self.bytes[offset + (address - start) as usize..offset + size])
    }

    /// Where a function of C is, by what the linker calls: the address in r11, 8 in `eax`, as if there were numbers in vectors, and a jump. That goes to
    /// `jmp [word]` in the image (build.py). A word that the C library fills in by the processor stays.
    fn behind_stub(&mut self, address: u64) -> u64 {
        let next = |at: u64, distance: u32| at.wrapping_add(distance as i32 as i64 as u64);
        let mut it = Code(self.code(address).expect("a call of what isn't code"));
        if !it.skip(&[0x4C, 0x8D, 0x1D]) {
            return address;
        }
        let end = next(address + 7, it.word());
        if !it.skip(&[0x41, 0xBA]) {
            return address;
        }
        let target = end.wrapping_sub(it.word() as u64);
        if !it.skip(&[0x4D, 0x2B, 0xDA, 0xB8, 0x08, 0, 0, 0, 0x41, 0xFF, 0xE3]) {
            return address;
        }
        let Some(code) = self.code(target) else { return address };
        let mut it = Code(code);
        if !it.skip(&[0xFF, 0x25]) {
            return target;
        }
        let word = next(target + 6, it.word());
        self.words.get(&word).copied().unwrap_or(target)
    }

    /// Shortens the adapter at `address`. Gives the address of the function if one can call that in its place.
    pub fn shorten(&mut self, address: u64) -> Option<Option<u64>> {
        let code = self.code(address)?.to_vec();
        let mut it = Adapter::read(&code, address)?;
        it.function = self.behind_stub(it.function);
        let new = it.write(address);
        self.code(address)?[..new.len()].copy_from_slice(&new);
        Some((it.before.is_empty() && it.after.is_empty()).then_some(it.function))
    }

    /// Lets the call or the jump whose distance is at `at` go to `to`, if it goes to `from`.
    pub fn turn(&mut self, at: u64, from: u64, to: u64) -> bool {
        let Some(code) = self.code(at) else { return false };
        let is_right = code[..4] == near(at + 4, from);
        if is_right {
            code[..4].copy_from_slice(&near(at + 4, to));
        }
        is_right
    }

    /// Takes out the tests of the stack: `cmp rax, r15` or `cmp rsp, r15`, and `jl` to `overflow`. Gives their number.
    pub fn drop_tests(&mut self, overflow: u64) -> usize {
        const NOTHING: [u8; 9] = [0x66, 0x0F, 0x1F, 0x84, 0, 0, 0, 0, 0];
        let Some((offset, address, size)) = self.segments.iter().copied().find(|it| overflow.wrapping_sub(it.1) < it.2 as u64) else { return 0 };
        let code = &mut self.bytes[offset..offset + size];
        let mut found = 0;
        for at in 0..code.len().saturating_sub(8) {
            let is_test = code[at] == 0x49 && code[at + 1] == 0x3B && matches!(code[at + 2], 0xC7 | 0xE7) && code[at + 3] == 0x0F && code[at + 4] == 0x8C;
            if is_test && address + at as u64 + 9 + word32(code, at + 5) as i32 as i64 as u64 == overflow {
                code[at..at + 9].copy_from_slice(&NOTHING);
                found += 1;
            }
        }
        found
    }
}
