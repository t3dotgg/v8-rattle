//! Rattle's object files, as `rattle object` writes them and `rattle link` reads them. The format is that of
//! compiler/backend/object and compiler/encoding in Rattle.

/// What a definition is known by, as in object/src/symbol.rt. All but the kinds RUNTIME and 4 are of an item, which has the id.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct Symbol {
    pub kind: u8,
    pub more: u8,
    pub id: u64,
}

pub const FUNCTION: u8 = 0;
pub const STATIC: u8 = 1;
/// Something of the runtime, which `more` tells. If that is SYSTEM_CALL, it has an id too.
pub const RUNTIME: u8 = 3;
pub const SYSTEM_CALL: u8 = 9;
pub const THUNK: u8 = 6;
/// What a pointer to a function points to: eight bytes with the address of its thunk.
pub const DESCRIPTOR: u8 = 7;

/// The kinds of a relocation's field that code has (object/src/relocation.rt): the last four bytes of a call or a jump, and
/// all seven of a `lea`.
pub const NEAR: u8 = 0;

/// What a definition of data begins with, after its name.
pub const CONSTANT: u8 = 1;
pub const VARIABLE: u8 = 2;

/// Bytes that the linker fills in. `more` is what some kinds of fields have beside.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Relocation {
    pub offset: u32,
    pub field: u8,
    pub more: u32,
    pub target: Symbol,
}

pub struct Definition<'a> {
    pub symbol: Symbol,
    pub name: &'a [u8],
    pub interface: &'a [u8],
    /// The code and its relocations, or nothing if it is data.
    pub code: Option<(&'a [u8], Vec<Relocation>)>,
    /// How its data starts, and where in `whole` that is.
    pub data: &'a [u8],
    pub data_at: usize,
    /// Where its data has an address, and of what.
    pub pointers: Vec<(usize, Symbol)>,
    /// Data that the program may write to, for the compiler, and that doesn't start as zeros.
    pub is_variable: bool,
    /// Where in `whole` that is said.
    pub contents_at: usize,
    /// All of it as it is in the file.
    pub whole: &'a [u8],
}

/// A file without its listing. Each block has the definitions of one item.
pub struct Object<'a> {
    pub head: &'a [u8],
    pub blocks: Vec<&'a [u8]>,
    pub imports: &'a [u8],
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    /// Where relocations name what they refer to, if somebody asks.
    targets: Option<Vec<(usize, Symbol)>>,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader { bytes, at: 0, targets: None }
    }

    fn take(&mut self, count: usize) -> &'a [u8] {
        self.at += count;
        &self.bytes[self.at - count..self.at]
    }

    fn u8(&mut self) -> u8 {
        self.take(1)[0]
    }

    fn u32(&mut self) -> u32 {
        word32(self.take(4), 0)
    }

    fn u64(&mut self) -> u64 {
        word64(self.take(8), 0)
    }

    fn count(&mut self) -> usize {
        match self.u8() {
            255 => self.u32() as usize,
            few => few as usize,
        }
    }

    fn symbol(&mut self) -> Symbol {
        let kind = self.u8();
        let mut it = Symbol { kind, more: 0, id: 0 };
        if kind == RUNTIME {
            it.more = self.u8();
            if it.more == SYSTEM_CALL {
                it.id = self.u64();
            } else if it.more == 10 {
                it.id = self.u8() as u64;
            }
        } else if kind == 4 {
            it.more = self.u8();
        } else {
            it.id = self.u64();
        }
        it
    }

    fn target(&mut self) -> Symbol {
        let at = self.at;
        let it = self.symbol();
        if let Some(targets) = &mut self.targets {
            targets.push((at, it));
        }
        it
    }

    fn relocation(&mut self) -> Relocation {
        let (offset, field) = (self.u32(), self.u8());
        let more = match field {
            5 => self.u8() as u32,
            6 | 7 => self.u32(),
            _ => 0,
        };
        Relocation { offset, field, more, target: self.target() }
    }

    fn definition(&mut self) -> Definition<'a> {
        let start = self.at;
        let symbol = self.symbol();
        let count = self.count();
        let name = self.take(count);
        let count = self.u32() as usize;
        let interface = self.take(count);
        let (mut code, mut data, mut data_at, mut pointers) = (None, &[][..], 0, Vec::new());
        let contents_at = self.at - start;
        let contents = self.u8();
        match contents {
            0 => {
                let count = self.u32() as usize;
                let bytes = self.take(count);
                let relocations = (0..self.count()).map(|_| self.relocation()).collect();
                code = Some((bytes, relocations));
            }
            1 | 2 => {
                for _ in 0..self.count() {
                    let run = self.u64() as usize;
                    let at = self.at - start;
                    let bytes = &self.take(run + 8)[..run];
                    if data.is_empty() {
                        (data, data_at) = (bytes, at);
                    }
                }
                for _ in 0..self.count() {
                    let place = self.u64() as usize;
                    pointers.push((place, self.target()));
                    self.u64();
                }
                self.u64();
            }
            _ => {
                self.take(16);
            }
        }
        Definition { symbol, name, interface, code, data, data_at, pointers, is_variable: contents == VARIABLE, contents_at, whole: &self.bytes[start..self.at] }
    }
}

pub fn word32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

pub fn word64(bytes: &[u8], at: usize) -> u64 {
    word32(bytes, at) as u64 | (word32(bytes, at + 4) as u64) << 32
}

/// The sum at the end of each part of a file (compiler/encoding/src/checksum.rt).
fn checksum(bytes: &[u8]) -> [u8; 8] {
    fn mix(state: u64, word: u64) -> u64 {
        (state ^ word.wrapping_mul(0xd6b1_4c93_7e25_a8f7)).rotate_left(29).wrapping_mul(STATE)
    }
    const STATE: u64 = 0x8f3a_d52c_69e4_1b7d;
    let mut lanes = [STATE; 4];
    let mut at = 0;
    while at + 32 <= bytes.len() {
        for i in 0..4 {
            lanes[i] = mix(lanes[i], word64(bytes, at + 8 * i));
        }
        at += 32;
    }
    let mut last = [0u8; 32];
    for i in at..bytes.len() {
        last[i - at] = bytes[i];
    }
    let mut sum = bytes.len() as u64;
    for i in 0..4 {
        sum = mix(sum, mix(lanes[i], word64(&last, 8 * i)));
    }
    sum.to_le_bytes()
}

impl<'a> Object<'a> {
    pub fn read(file: &'a [u8]) -> Object<'a> {
        let line = file.iter().position(|it| *it == b'\n').expect("this isn't an object file") + 1;
        assert!(file[..line].starts_with(b"rattle ") && file[..line].ends_with(b" object\n"), "this isn't an object file");
        // The versions of what it was compiled with, and a number with its sum, the limits.
        let first = line + 8 + word64(file, line) as usize + 12;

        // The listing is at the end. Before it are the index, and the index's length.
        let end = file.len() - 24 - word32(file, file.len() - 12) as usize;
        let mut index = Reader::new(&file[..end - 12]);
        index.at = end - 12 - word32(file, end - 12) as usize;
        let start = index.at;
        for _ in 0..index.count() {
            index.symbol();
            let count = index.count();
            index.take(count);
            let count = index.u32() as usize;
            index.take(count);
        }
        let imports = &file[start..index.at];
        let (mut blocks, mut at) = (Vec::new(), first);
        for _ in 0..index.u32() / 8 {
            let length = index.u64() as usize;
            blocks.push(&file[at..at + length]);
            at += length;
        }
        assert!(at == start, "this object file has another form than expected");
        Object { head: &file[..first], blocks, imports }
    }

    /// What other files define, with its name.
    pub fn imported(&self) -> Vec<(Symbol, &'a [u8])> {
        let mut input = Reader::new(self.imports);
        (0..input.count())
            .map(|_| {
                let symbol = input.symbol();
                let count = input.count();
                let name = input.take(count);
                let count = input.u32() as usize;
                input.take(count);
                (symbol, name)
            })
            .collect()
    }

    /// The file for these blocks. It has an empty listing, so `rattle link` takes it only from a pipe.
    pub fn write(&self, blocks: &[Vec<u8>]) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.head.len() + blocks.iter().map(|it| it.len() + 16).sum::<usize>() + (1 << 16));
        out.extend_from_slice(self.head);
        for block in blocks {
            out.extend_from_slice(block);
        }
        let mut index = self.imports.to_vec();
        index.extend_from_slice(&(8 * blocks.len() as u32).to_le_bytes());
        for block in blocks {
            index.extend_from_slice(&(block.len() as u64).to_le_bytes());
        }
        index.extend_from_slice(&(8 * blocks.len() as u32).to_le_bytes());
        for block in blocks {
            index.extend_from_slice(&block[block.len() - 8..]);
        }
        with_checksum(&mut index, 0);
        let length = index.len() as u32;
        out.extend_from_slice(&index);
        for number in [length, 0, 0] {
            let start = out.len();
            out.extend_from_slice(&number.to_le_bytes());
            with_checksum(&mut out, start);
        }
        out
    }
}

fn with_checksum(out: &mut Vec<u8>, start: usize) {
    let sum = checksum(&out[start..]);
    out.extend_from_slice(&sum);
}

pub fn definitions<'a>(block: &'a [u8]) -> Vec<Definition<'a>> {
    let mut input = Reader::new(block);
    (0..input.count()).map(|_| input.definition()).collect()
}

/// Where in the block each relocation names its target, and what that is.
pub fn targets(block: &[u8]) -> Vec<(usize, Symbol)> {
    let mut input = Reader::new(block);
    input.targets = Some(Vec::new());
    for _ in 0..input.count() {
        input.definition();
    }
    input.targets.unwrap()
}

fn write_count(count: usize, out: &mut Vec<u8>) {
    if count < 255 {
        out.push(count as u8);
    } else {
        out.push(255);
        out.extend_from_slice(&(count as u32).to_le_bytes());
    }
}

fn write_symbol(it: Symbol, out: &mut Vec<u8>) {
    out.push(it.kind);
    if it.kind == RUNTIME || it.kind == 4 {
        out.push(it.more);
        if it.kind == RUNTIME && it.more == SYSTEM_CALL {
            out.extend_from_slice(&it.id.to_le_bytes());
        } else if it.kind == RUNTIME && it.more == 10 {
            out.push(it.id as u8);
        }
    } else {
        out.extend_from_slice(&it.id.to_le_bytes());
    }
}

fn write_declaration(symbol: Symbol, name: &[u8], interface: &[u8], out: &mut Vec<u8>) {
    write_symbol(symbol, out);
    write_count(name.len(), out);
    out.extend_from_slice(name);
    out.extend_from_slice(&(interface.len() as u32).to_le_bytes());
    out.extend_from_slice(interface);
}

/// Writes a definition of code.
pub fn write_code(symbol: Symbol, name: &[u8], interface: &[u8], code: &[u8], relocations: &[Relocation], out: &mut Vec<u8>) {
    write_declaration(symbol, name, interface, out);
    out.push(0);
    out.extend_from_slice(&(code.len() as u32).to_le_bytes());
    out.extend_from_slice(code);
    write_count(relocations.len(), out);
    for it in relocations {
        out.extend_from_slice(&it.offset.to_le_bytes());
        out.push(it.field);
        match it.field {
            5 => out.push(it.more as u8),
            6 | 7 => out.extend_from_slice(&it.more.to_le_bytes()),
            _ => {}
        }
        write_symbol(it.target, out);
    }
}

/// Writes a definition of zeros.
pub fn write_zeros(symbol: Symbol, name: &[u8], interface: &[u8], size: u64, out: &mut Vec<u8>) {
    write_declaration(symbol, name, interface, out);
    out.push(3);
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&1u64.to_le_bytes());
}

/// Writes a definition of a variable that has a word at the start of a page.
pub fn write_page(symbol: Symbol, name: &[u8], interface: &[u8], out: &mut Vec<u8>) {
    write_declaration(symbol, name, interface, out);
    out.push(VARIABLE);
    // One run of eight bytes without zeros behind it, and no addresses.
    out.push(1);
    out.extend_from_slice(&8u64.to_le_bytes());
    out.extend_from_slice(&1u64.to_le_bytes());
    out.extend_from_slice(&0u64.to_le_bytes());
    out.push(0);
    out.extend_from_slice(&4096u64.to_le_bytes());
}

/// A block with these definitions, each as it is in a file.
pub fn block_of(definitions: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(definitions.iter().map(|it| it.len()).sum::<usize>() + 16);
    write_count(definitions.len(), &mut out);
    for it in definitions {
        out.extend_from_slice(it);
    }
    with_checksum(&mut out, 0);
    out
}
