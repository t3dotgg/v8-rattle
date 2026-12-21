//! The two borders between machine code that V8 makes and our functions.
//!
//! **Machine code calls us.** `stub(address)` gives the address that machine code calls in place of a plain `fn`'s: V8's
//! `ExternalReference::Redirect`. The same function always has the same stub, and `function_of_stub` goes back (`UnwrapRedirection`).
//! ```
//! let add = stub(fn_address(runtime_add as unsafe fn(i32, *mut usize, *mut Isolate) -> usize));
//! let sine = stub(fn_address_with(sin as unsafe fn(f64) -> f64, Signature::FLOATS));
//! ```
//! A stub has to know where C has the arguments. The function's type says it, and only the place that makes a number of the function has its
//! type. So `fn_address_with` tells the signature there, if the arguments aren't just some words.
//!
//! **We call machine code.** `call_machine_code` is V8's `GeneratedCode::Call`.
//! ```
//! let result: usize = unsafe { call_machine_code(entry, (root, new_target, target, receiver, argc, args)) };
//! ```
//! A stub finds this thread's thread locals only after a `call_machine_code` or a `prepare_thread` on the same thread. That is always so
//! in a function that machine code calls. A thread that may only run a signal handler needs `prepare_thread`.
//!
//! **Price** (Zen 5): a call from machine code costs 0 to 3 cycles more than a call of a C function, one with more than six arguments 7,
//! and one with a signature of its own 21. `call_machine_code` takes about 12 cycles with words, and 34 with floats.
//!
//! **In a finished program** machine code calls the functions themselves (`direct`), since tools/layout has made them such that they are C functions as well, and
//! `stub` gives their own addresses. Only a function with a signature of its own has a stub there.
//!
//! In rustc's build there is little to do, since its functions take arguments as C's do.

use crate::border::{INTERPRETED, code_of_foreign, is_plain};
use crate::fn_address;
use core::mem::transmute;
use core::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

// The same numbers are in native/machine_code.S.
const SHORT_STUBS: usize = 4096;
const WORD_STUBS: usize = 4096;
const FLOAT_STUBS: usize = 64;
const OTHER_STUBS: usize = 1024;
const SHORT_STUB_SIZE: usize = 48;
const WORD_STUB_SIZE: usize = 80;
const FLOAT_STUB_SIZE: usize = 64;
const OTHER_STUB_SIZE: usize = 16;

/// What `native/machine_code.S` tells of itself.
#[repr(C)]
struct Places {
    short_stubs: usize,
    word_stubs: usize,
    float_stubs: usize,
    other_stubs: usize,
    functions: *mut AtomicUsize,
    others: *mut Other,
    enter: usize,
    plain_to_c: usize,
    narrow_to_c: usize,
}

#[repr(C)]
struct Other {
    function: AtomicUsize,
    count: AtomicUsize,
    floats: AtomicU64,
}

unsafe extern "C" {
    safe fn rt_stub_places() -> *const Places;
    safe fn rt_prepare_thread(is_free: bool);
    fn rt_enter_any(call: *mut AnyCall);
}

/// 1, or 2 if none of our functions needs r14, r15 or r10 for what a stub puts into them. The compiler makes a 1 of this, and tools/layout/free.rs a 2.
static FREE: AtomicUsize = AtomicUsize::new(1);

#[inline]
fn is_free() -> bool {
    FREE.load(Ordering::Relaxed) == 2
}

fn places() -> &'static Places {
    static KNOWN: AtomicUsize = AtomicUsize::new(0);
    let mut known = KNOWN.load(Ordering::Relaxed);
    if known == 0 {
        known = unsafe { transmute::<*const Places, usize>(rt_stub_places()) };
        KNOWN.store(known, Ordering::Relaxed);
    }
    unsafe { &*(known as *const Places) }
}

/// What a plain call runs first, if the function behind the pointer is one of C and doesn't find its arguments (border.rs).
pub(crate) fn way_to_c(signature: Signature) -> Option<usize> {
    if signature.floats != 0 || signature.narrow >> (6 * 4) != 0 {
        return Some(places().plain_to_c);
    }
    (signature.narrow != 0).then(|| places().narrow_to_c)
}

/// What a function of C takes and gives. A float is an `f32` or an `f64`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Signature {
    count: u8,
    /// A bit for each argument that is a float, and `GIVES_FLOAT`.
    floats: u64,
    narrow: u64,
}

const GIVES_FLOAT: u64 = 1 << 63;
/// Tells a general stub's signature from the others with the same arguments.
const GENERAL: u64 = 1 << 62;
const ANY_COUNT: u8 = 255;

impl Signature {
    /// At most ten numbers and pointers, and one or two words back, or nothing. V8 doesn't say how many arguments there are, and
    /// the stub needn't know.
    pub const WORDS: Signature = Signature { count: ANY_COUNT, floats: 0, narrow: 0 };
    /// The same for at most six, which is a little faster. A seventh would be garbage. V8 hands four functions with more to machine code:
    /// `re_match_for_call_from_js`, `re_experimental_match_for_call_from_js`, `wasm_suspend_wasmfx_stack` and `wasm_switch_wasmfx_stack`.
    pub const SIX_WORDS: Signature = Signature { count: 6, floats: 0, narrow: 0 };
    /// One or two floats, and a word or a float back: V8's `BUILTIN_FP_CALL`, `BUILTIN_FP_FP_CALL`, `BUILTIN_COMPARE_CALL` and
    /// `BUILTIN_INT_FP_CALL`.
    pub const FLOATS: Signature = Signature { count: ANY_COUNT, floats: 3 | GIVES_FLOAT, narrow: 0 };
    /// A function with `...`, which gets the address of its arguments. A stub can't find them, since C has floats elsewhere.
    pub const VARIADIC: Signature = Signature { count: 0, floats: !0, narrow: 0 };

    /// `count` arguments, of which those with a bit in `floats` are floats (only the first 62 can be). V8's `EncodedCSignature` has the same numbers.
    /// From the seventeenth on, all have to be of 8 bytes. If it is none of the above, a call takes about 60 cycles more.
    pub const fn new(count: usize, floats: u64, gives_float: bool) -> Signature {
        assert!(count < ANY_COUNT as usize && floats & GIVES_FLOAT == 0);
        Signature { count: count as u8, floats: floats | if gives_float { GIVES_FLOAT } else { 0 }, narrow: 0 }
    }

    /// The same with numbers of 8 or 16 bits among the first 16 arguments. C's compilers count on the caller to fill the register above such a number, and
    /// ours don't, so this is for functions of C that we call. `narrow` has four bits for each argument: 1 for an `i8`, 2 for a `u8` or a `bool`, 3 for an
    /// `i16`, 4 for a `u16`.
    pub const fn narrow(self, narrow: u64) -> Signature {
        Signature { count: self.count, floats: self.floats, narrow }
    }

    /// The same by the stub that can do everything, also where another would do. Only tests need that.
    pub const fn general(count: usize, floats: u64, gives_float: bool) -> Signature {
        let it = Self::new(count, floats, gives_float);
        Signature { count: it.count, floats: it.floats | GENERAL, narrow: 0 }
    }

    /// That of the quickest stub which will do.
    pub const fn simplest(self) -> Signature {
        match (self.count, self.floats) {
            (ANY_COUNT, floats) => Signature { count: ANY_COUNT, floats, narrow: 0 },
            (0..=6, 0) => Self::SIX_WORDS,
            (7..=10, 0) => Self::WORDS,
            (1, 1 | 0x8000_0000_0000_0001) | (2, 3 | 0x8000_0000_0000_0003) => Self::FLOATS,
            _ => Signature { count: self.count, floats: self.floats | GENERAL, narrow: 0 },
        }
    }

    /// As native/machine_code.S reads them: how many arguments, a bit for each float (bit 63: it gives one), and which are narrow.
    pub(crate) fn numbers(self) -> [u64; 3] {
        [if self.count == ANY_COUNT { 10 } else { self.count as u64 }, self.floats, self.narrow]
    }
}

/// Numbers of stubs by address, which readers find without a lock. Each entry has the address in its low 48 bits and the number above.
/// Every start of d8 makes some 1,500 stubs, which a hash spreads over all pages of a table: 8 of the small one, 32 of the large one, which takes over
/// when the small one is three quarters full.
struct Table {
    small: [AtomicU64; 4096],
    large: [AtomicU64; 16384],
    count: AtomicUsize,
}

impl Table {
    const fn new() -> Table {
        Table { small: [const { AtomicU64::new(0) }; 4096], large: [const { AtomicU64::new(0) }; 16384], count: AtomicUsize::new(0) }
    }

    fn entries(&self) -> &[AtomicU64] {
        if self.count.load(Ordering::Acquire) < self.small.len() / 4 * 3 { &self.small } else { &self.large }
    }

    /// The first number with this address that will do.
    fn find(&self, address: usize, will_do: impl Fn(usize) -> bool) -> Option<usize> {
        let entries = self.entries();
        let mut at = first_entry(address, entries);
        loop {
            let entry = entries[at].load(Ordering::Acquire);
            if entry == 0 {
                return None;
            }
            let number = (entry >> 48) as usize;
            if entry << 16 >> 16 == address as u64 && will_do(number) {
                return Some(number);
            }
            at = (at + 1) & (entries.len() - 1);
        }
    }

    /// The caller has the lock. Who still looks into the small table when the large one takes over finds what was there, and asks again with the lock
    /// for anything else.
    fn add(&self, address: usize, number: usize) {
        put(self.entries(), (number as u64) << 48 | address as u64);
        let count = self.count.load(Ordering::Relaxed) + 1;
        if count == self.small.len() / 4 * 3 {
            for entry in &self.small {
                let entry = entry.load(Ordering::Relaxed);
                if entry != 0 {
                    put(&self.large, entry);
                }
            }
        }
        self.count.store(count, Ordering::Release);
    }
}

fn put(entries: &[AtomicU64], entry: u64) {
    let mut at = first_entry((entry << 16 >> 16) as usize, entries);
    while entries[at].load(Ordering::Relaxed) != 0 {
        at = (at + 1) & (entries.len() - 1);
    }
    entries[at].store(entry, Ordering::Release);
}

fn first_entry(address: usize, entries: &[AtomicU64]) -> usize {
    (address as u64 >> 3).wrapping_mul(0x9E37_79B9_7F4A_7C15) as usize >> (64 - entries.len().ilog2())
}

/// By the function's address.
static STUBS: Table = Table::new();
static LOCK: AtomicBool = AtomicBool::new(false);
/// For each stub's number the address that machine code has in its place, or 0 if it is the stub's.
static DIRECT: [AtomicUsize; FIRST_OTHER] = [const { AtomicUsize::new(0) }; FIRST_OTHER];
/// The numbers of those, by the address in `DIRECT`.
static NUMBERS: Table = Table::new();
static SHORT_TAKEN: AtomicUsize = AtomicUsize::new(0);
static WORDS_TAKEN: AtomicUsize = AtomicUsize::new(0);
static FLOATS_TAKEN: AtomicUsize = AtomicUsize::new(0);
static OTHERS_TAKEN: AtomicUsize = AtomicUsize::new(0);

/// What machine code calls in place of the function with this address, which `fn_address` or `fn_address_with` gave. An address of code stays as it
/// is, and so does 0.
pub fn stub(address: usize) -> usize {
    if INTERPRETED {
        return address;
    }
    if let Some(code) = code_of_foreign(address) {
        return code;
    }
    if !is_plain(address) {
        return address;
    }
    match STUBS.find(address, |_| true) {
        Some(number) => stub_at(number),
        None => stub_with(address, Signature::SIX_WORDS),
    }
}

/// `fn_address` for a function that has other arguments than at most six words.
pub fn fn_address_with<P: Copy>(function: P, signature: Signature) -> usize {
    let address = fn_address(function);
    stub_with(address, signature);
    address
}

unsafe fn called_with_dots() {
    crate::gap::<()>("machine code that calls a function with `...`");
}

/// For a function whose arguments are all words. 0 stays 0.
#[inline]
pub fn stub_for(address: usize) -> usize {
    stub_with(address, Signature::WORDS)
}

/// `address` is that of a plain `fn` with this signature.
pub fn stub_with(address: usize, signature: Signature) -> usize {
    if address == 0 || INTERPRETED {
        return address;
    }
    debug_assert!(address >> 48 == 0);
    let signature = if cfg!(feature = "rattle") { signature.simplest() } else { for_rustc(signature) };
    let find = || STUBS.find(address, |number| signature_of(number) == signature);
    // V8's compilers ask for the same stubs again and again, so an answer that exists needs no lock.
    if let Some(number) = find() {
        return stub_at(number);
    }
    while LOCK.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
        core::hint::spin_loop();
    }
    let number = find().unwrap_or_else(|| {
        let number = make(address, signature);
        STUBS.add(address, number);
        number
    });
    LOCK.store(false, Ordering::Release);
    stub_at(number)
}

// Numbers of stubs: first those for six words, then those for ten, for floats, and all others.
const FIRST_WORD: usize = SHORT_STUBS;
const FIRST_FLOAT: usize = FIRST_WORD + WORD_STUBS;
const FIRST_OTHER: usize = FIRST_FLOAT + FLOAT_STUBS;

fn signature_of(number: usize) -> Signature {
    if number < FIRST_WORD {
        return Signature::SIX_WORDS;
    }
    if number < FIRST_FLOAT {
        return Signature::WORDS;
    }
    if number < FIRST_OTHER {
        return Signature::FLOATS;
    }
    let other = unsafe { &*places().others.add(number - FIRST_OTHER) };
    Signature { count: other.count.load(Ordering::Relaxed) as u8, floats: other.floats.load(Ordering::Relaxed), narrow: 0 }
}

fn stub_at(number: usize) -> usize {
    if number < FIRST_OTHER {
        let code = DIRECT[number].load(Ordering::Relaxed);
        if code != 0 {
            return code;
        }
    }
    let places = places();
    if number < FIRST_WORD {
        return places.short_stubs + number * SHORT_STUB_SIZE;
    }
    if number < FIRST_FLOAT {
        return places.word_stubs + (number - FIRST_WORD) * WORD_STUB_SIZE;
    }
    if number < FIRST_OTHER {
        return places.float_stubs + (number - FIRST_FLOAT) * FLOAT_STUB_SIZE;
    }
    places.other_stubs + (number - FIRST_OTHER) * OTHER_STUB_SIZE
}

/// The opposite, or `None` for any other address.
fn number_at(stub: usize) -> Option<usize> {
    let places = places();
    for (start, first, count, size) in [
        (places.short_stubs, 0, SHORT_STUBS, SHORT_STUB_SIZE),
        (places.word_stubs, FIRST_WORD, WORD_STUBS, WORD_STUB_SIZE),
        (places.float_stubs, FIRST_FLOAT, FLOAT_STUBS, FLOAT_STUB_SIZE),
        (places.other_stubs, FIRST_OTHER, OTHER_STUBS, OTHER_STUB_SIZE),
    ] {
        let from_start = stub.wrapping_sub(start);
        if from_start < count * size {
            return Some(first + from_start / size);
        }
    }
    if is_free() { NUMBERS.find(stub, |_| true) } else { None }
}

/// The address at which machine code can call a function itself. Only in a finished program.
fn direct(function: usize, signature: Signature) -> Option<usize> {
    if !cfg!(feature = "rattle") || !is_free() {
        return None;
    }
    let code = unsafe { *(function as *const usize).sub(1) };
    match signature {
        // The words from the seventh on are where a stub would copy them.
        Signature::SIX_WORDS | Signature::WORDS => Some(code),
        Signature::FLOATS => unsafe { behind_adapter(code as *const u8) },
        _ => None,
    }
}

/// What the adapter for a function pointer calls if all that it does is to bring one or two floats from where Rattle has words to where C and Rattle have floats:
/// `movq xmm0, rdi`, `movq xmm1, rsi`, `call`, and `movq rax, xmm0` if a float comes back.
unsafe fn behind_adapter(code: *const u8) -> Option<usize> {
    // rbp to the frame, `lea rbp, [rsp - 8]`, `lea rsp, [rbp - n]`
    const FRAME: [u8; 12] = [0x48, 0x89, 0x6C, 0x24, 0xF8, 0x48, 0x8D, 0x6C, 0x24, 0xF8, 0x48, 0x8D];
    const FIRST: [u8; 5] = [0x66, 0x48, 0x0F, 0x6E, 0xC7];
    const SECOND: [u8; 5] = [0x66, 0x48, 0x0F, 0x6E, 0xCE];
    let has = |at: usize, bytes: &[u8]| (0..bytes.len()).all(|i| *code.add(at + i) == bytes[i]);
    if !has(0, &FRAME) {
        return None;
    }
    let mut at = match *code.add(FRAME.len()) {
        0x65 => FRAME.len() + 2,
        0xA5 => FRAME.len() + 5,
        _ => return None,
    };
    if !has(at, &FIRST) {
        return None;
    }
    at += FIRST.len();
    if has(at, &SECOND) {
        at += SECOND.len();
    }
    if *code.add(at) != 0xE8 {
        return None;
    }
    let distance = code.add(at + 1).cast::<i32>().read_unaligned();
    Some((code as usize).wrapping_add(at + 5).wrapping_add_signed(distance as isize))
}

/// The word that tells a stub its function.
fn function_cell(number: usize) -> &'static AtomicUsize {
    let places = places();
    if number < FIRST_OTHER {
        unsafe { &*places.functions.add(number) }
    } else {
        unsafe { &(*places.others.add(number - FIRST_OTHER)).function }
    }
}

/// Takes the next stub for this signature. The caller has the lock.
fn make(address: usize, signature: Signature) -> usize {
    let address = if signature == Signature::VARIADIC { fn_address(called_with_dots as unsafe fn()) } else { address };
    let function = if cfg!(feature = "rattle") { address } else { rustc_record(address) };
    let number = match signature {
        Signature::SIX_WORDS => take(&SHORT_TAKEN, SHORT_STUBS),
        Signature::WORDS => FIRST_WORD + take(&WORDS_TAKEN, WORD_STUBS),
        Signature::FLOATS => FIRST_FLOAT + take(&FLOATS_TAKEN, FLOAT_STUBS),
        _ => {
            let index = take(&OTHERS_TAKEN, OTHER_STUBS);
            let other = unsafe { &*places().others.add(index) };
            other.count.store(signature.count as usize, Ordering::Relaxed);
            other.floats.store(signature.floats, Ordering::Relaxed);
            FIRST_OTHER + index
        }
    };
    function_cell(number).store(function, Ordering::Relaxed);
    if let Some(code) = direct(address, signature) {
        // Of two functions with the same code the second keeps its stub, so that `function_of_stub` can tell them apart.
        match NUMBERS.find(code, |_| true) {
            Some(other) if function_cell(other).load(Ordering::Relaxed) != function => {}
            Some(_) => DIRECT[number].store(code, Ordering::Relaxed),
            None => {
                DIRECT[number].store(code, Ordering::Relaxed);
                NUMBERS.add(code, number);
            }
        }
    }
    number
}

fn take(taken: &AtomicUsize, count: usize) -> usize {
    let index = taken.fetch_add(1, Ordering::Relaxed);
    assert!(index < count, "all {count} stubs of one kind are in use: raise the number in machine_code.rs and native/machine_code.S");
    index
}

/// In rustc's convention floats are where C has them, so the stub for words does for them too, up to ten arguments.
fn for_rustc(signature: Signature) -> Signature {
    if signature == Signature::VARIADIC {
        return signature;
    }
    assert!(signature.count == ANY_COUNT || signature.count <= 10, "too many arguments for rustc's build");
    Signature::WORDS
}

/// rustc's pointers are the code's address, and the stubs want Rattle's kind: a pointer with that address before it.
fn rustc_record(address: usize) -> usize {
    let record = Box::into_raw(Box::new([address, 0]));
    unsafe { (&raw mut (*record)[1]) as usize }
}

/// The function that a stub calls. Any other address stays as it is.
pub fn function_of_stub(stub: usize) -> usize {
    if INTERPRETED {
        return stub;
    }
    let Some(number) = number_at(stub) else { return stub };
    let function = function_cell(number).load(Ordering::Relaxed);
    if cfg!(feature = "rattle") { function } else { unsafe { *(function as *const usize).sub(1) } }
}

/// The machine code of a function, whose name the symbol table has. `function` is a plain `fn`, a stub or already code. A signal handler may ask.
pub fn code_of(function: usize) -> usize {
    let function = function_of_stub(function);
    if let Some(code) = code_of_foreign(function) {
        return code;
    }
    if !cfg!(feature = "rattle") || INTERPRETED || !is_plain(function) {
        return function;
    }
    unsafe { *(function as *const usize).sub(1) }
}

/// For a thread where a signal handler may run before any machine code did. Rattle's runtime has to have set r14 on the way here: for `main`, and for an
/// `extern "C" fn` in C's calls. The first thread of a program also finds the functions of `direct`.
pub fn prepare_thread() {
    if !INTERPRETED {
        rt_prepare_thread(is_free());
    }
    #[cfg(feature = "heap")]
    crate::heap::prepare();
    crate::direct::prepare();
    // By rustc: Rust's library gives the first thread a stack of its own for signals, so that it can say that the other one is full. It is too small for V8's profiler, which takes
    // the thread's stack if there is no other. A sanitizer has a larger one.
    #[cfg(not(any(feature = "rattle", feature = "interpret", sanitizer)))]
    unsafe {
        crate::libc::sigaltstack(&crate::libc::stack_t { ss_sp: core::ptr::null_mut(), ss_flags: crate::libc::SS_DISABLE, ss_size: 0 }, core::ptr::null_mut());
    }
}

/// What fits in a register.
pub trait Word: Copy {
    const IS_FLOAT: bool = false;
    fn to_word(self) -> u64;
    fn from_word(word: u64) -> Self;
}

macro_rules! words {
    ($($t:ty)*) => {$(
        impl Word for $t {
            #[inline(always)]
            fn to_word(self) -> u64 {
                self as u64
            }
            #[inline(always)]
            fn from_word(word: u64) -> Self {
                word as $t
            }
        }
    )*};
}
words!(u8 i8 u16 i16 u32 i32 u64 i64 usize isize);

impl Word for bool {
    #[inline(always)]
    fn to_word(self) -> u64 {
        self as u64
    }
    #[inline(always)]
    fn from_word(word: u64) -> Self {
        word as u8 != 0
    }
}
impl Word for f32 {
    const IS_FLOAT: bool = true;
    #[inline(always)]
    fn to_word(self) -> u64 {
        self.to_bits() as u64
    }
    #[inline(always)]
    fn from_word(word: u64) -> Self {
        f32::from_bits(word as u32)
    }
}
impl Word for f64 {
    const IS_FLOAT: bool = true;
    #[inline(always)]
    fn to_word(self) -> u64 {
        self.to_bits()
    }
    #[inline(always)]
    fn from_word(word: u64) -> Self {
        f64::from_bits(word)
    }
}
impl<T> Word for *mut T {
    #[inline(always)]
    fn to_word(self) -> u64 {
        self as usize as u64
    }
    #[inline(always)]
    fn from_word(word: u64) -> Self {
        word as usize as *mut T
    }
}
impl<T> Word for *const T {
    #[inline(always)]
    fn to_word(self) -> u64 {
        self as usize as u64
    }
    #[inline(always)]
    fn from_word(word: u64) -> Self {
        word as usize as *const T
    }
}

/// What machine code gives back: nothing, a word, or two.
pub trait MachineResult {
    const COMES_AS_FLOAT: bool = false;
    fn from_words(first: u64, second: u64) -> Self;
}
impl<T: Word> MachineResult for T {
    const COMES_AS_FLOAT: bool = T::IS_FLOAT;
    #[inline(always)]
    fn from_words(first: u64, _: u64) -> Self {
        T::from_word(first)
    }
}
impl MachineResult for () {
    #[inline(always)]
    fn from_words(_: u64, _: u64) -> Self {}
}
/// rax and rdx, as for a struct of two words.
impl<A: Word, B: Word> MachineResult for (A, B) {
    #[inline(always)]
    fn from_words(first: u64, second: u64) -> Self {
        (A::from_word(first), B::from_word(second))
    }
}

/// The arguments of a call, as a tuple.
pub trait Arguments {
    const COUNT: usize;
    /// A bit for each that is a float.
    fn floats() -> u64;
    /// Calls code that takes only words and gives words.
    unsafe fn call_with_words(self, code: usize) -> (u64, u64);
    unsafe fn call_with_any(self, code: usize) -> AnyCall;
}

/// native/machine_code.S reads and fills it.
#[repr(C)]
pub struct AnyCall {
    code: usize,
    words: *const u64,
    count: usize,
    floats: u64,
    pub first: u64,
    pub second: u64,
    pub float: u64,
}

#[repr(C)]
struct Pair {
    first: u64,
    second: u64,
}

macro_rules! arguments {
    ($($name:ident $index:tt),*) => {
        impl<$($name: Word),*> Arguments for ($($name,)*) {
            const COUNT: usize = <[()]>::len(&[$(arguments!(@unit $name)),*]);

            #[inline(always)]
            fn floats() -> u64 {
                0 $(| ($name::IS_FLOAT as u64) << $index)*
            }

            #[inline(always)]
            #[allow(unused_variables)]
            unsafe fn call_with_words(self, code: usize) -> (u64, u64) {
                if cfg!(feature = "rattle") {
                    // A plain `fn` pointer that we make: the word before it is the code's address, and `rt_enter` finds the rest by it.
                    let record = [if is_free() { code } else { places().enter }, code];
                    let call = transmute::<*const usize, unsafe fn($(arguments!(@word $name)),*) -> Pair>((&raw const record).cast::<usize>().add(1));
                    let result = call($(self.$index.to_word()),*);
                    (result.first, result.second)
                } else {
                    let call = transmute::<usize, unsafe extern "C" fn($(arguments!(@word $name)),*) -> Pair>(code);
                    let result = call($(self.$index.to_word()),*);
                    (result.first, result.second)
                }
            }

            unsafe fn call_with_any(self, code: usize) -> AnyCall {
                let words: &[u64] = &[$(self.$index.to_word()),*];
                call_any(code, words, Self::floats())
            }
        }
    };
    (@word $name:ident) => { u64 };
    (@unit $name:ident) => { () };
}
arguments!();
arguments!(A 0);
arguments!(A 0, B 1);
arguments!(A 0, B 1, C 2);
arguments!(A 0, B 1, C 2, D 3);
arguments!(A 0, B 1, C 2, D 3, E 4);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13, O 14);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13, O 14, P 15);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13, O 14, P 15, Q 16);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13, O 14, P 15, Q 16, R 17);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13, O 14, P 15, Q 16, R 17, S 18);
arguments!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13, O 14, P 15, Q 16, R 17, S 18, T 19);

/// Calls machine code at an address, which takes its arguments as a C function does. Nothing checks how much of the stack is left:
/// the machine code has to, as V8's does.
#[inline(always)]
pub unsafe fn call_machine_code<R: MachineResult, A: Arguments>(code: usize, arguments: A) -> R {
    // Rattle passes the seventeenth and later ones in another way than C.
    if A::COUNT <= 16 && A::floats() == 0 && !R::COMES_AS_FLOAT {
        let (first, second) = arguments.call_with_words(code);
        return R::from_words(first, second);
    }
    let done = arguments.call_with_any(code);
    if R::COMES_AS_FLOAT { R::from_words(done.float, 0) } else { R::from_words(done.first, done.second) }
}

/// The same for any number of arguments, each as a word. Those with a bit in `floats` go where C has floats.
pub unsafe fn call_any(code: usize, words: &[u64], floats: u64) -> AnyCall {
    let mut call = AnyCall { code, words: words.as_ptr(), count: words.len(), floats, first: 0, second: 0, float: 0 };
    rt_enter_any(&raw mut call);
    call
}
