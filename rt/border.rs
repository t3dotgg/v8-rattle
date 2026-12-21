//! What crosses to compiled libraries in another shape than ours: function pointers, and small structs that C passes in registers.

use crate::{Signature, c_void, fn_address, function_of_stub, plain, stub, stub_with, way_to_c};
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// A struct of at most 16 bytes in the registers that C has for it: `A` and `B` are `u64` or `f64`.
#[cfg(feature = "rattle")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Words<A, B>(pub A, pub B);

/// The same for rustc, which takes a word with bytes that nobody has written (the padding of a struct) as a proof that this code never runs.
#[cfg(not(feature = "rattle"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Words<A: Copy, B: Copy>(core::mem::MaybeUninit<A>, core::mem::MaybeUninit<B>);

/// A struct of more bytes, which C passes in memory. `T` is an array with its size and alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InMemory<T>(pub T);

/// The bytes of a value as another type. What that has more is zero.
#[inline]
pub fn same_bytes<From: Copy, To: Copy>(value: From) -> To {
    // No function pointer may be zero, not even for a moment.
    if size_of::<To>() <= size_of::<From>() {
        return unsafe { core::mem::transmute_copy::<From, To>(&value) };
    }
    unsafe {
        // Zeros may be no value of that type, such as a function pointer.
        let mut to = core::mem::MaybeUninit::<To>::zeroed();
        core::ptr::copy_nonoverlapping((&raw const value).cast::<u8>(), to.as_mut_ptr().cast::<u8>(), size_of::<From>().min(size_of::<To>()));
        to.assume_init()
    }
}

/// A value as the words in which C passes it.
#[inline(always)]
pub unsafe fn c_words<T: Copy, const N: usize>(value: T) -> [usize; N] {
    let mut all = [0usize; N];
    (&raw mut all).cast::<T>().write_unaligned(value);
    all
}

/// The value that such words stand for.
#[inline(always)]
pub unsafe fn from_c_words<T: Copy, const N: usize>(words: [usize; N]) -> T {
    (&raw const words).cast::<T>().read_unaligned()
}

/// What a constructor made, at its place. Behind its last member may be a member of the class that it is a base of.
#[inline(always)]
pub unsafe fn place_part<T: Copy, const SIZE: usize>(at: *mut T, value: T) {
    crate::memcpy_inline(at, &raw const value, SIZE);
}

/// A function of ours that programs in C++ call. natives.c has a stub with its C++ name, which looks in a list where the code is.
#[repr(transparent)]
pub struct Export(*const usize);

unsafe impl Sync for Export {}

impl Export {
    /// `function` is a plain `fn`.
    pub const fn new<F: Copy>(function: F) -> Self {
        Export(unsafe { plain::transmute::<F, *const usize>(function) })
    }
}

/// Fills that list, before anybody can call.
pub unsafe fn give_exports(places: *mut usize, functions: &[Export]) {
    for (i, it) in functions.iter().enumerate() {
        // Rattle has the code's address in the word before the one that a pointer leads to.
        places.add(i).write(*it.0.sub(1));
    }
}

/// The opposite of `fn_address` for a function pointer of C: a number that stands for one of our plain functions becomes a stub that calls it.
#[inline]
pub unsafe fn c_fn_from_address<P: Copy>(address: usize) -> P {
    plain::transmute::<usize, P>(if is_mark(address) { address } else { stub(address) })
}

/// A plain function as the function pointer of C that a library or `sigaction` wants. In a signal handler nothing else is allowed. `C` is an
/// `extern "C" fn` type or an `Option` of one. The arguments are at most ten numbers and pointers.
///
/// `qsort(items, count, 8, c_callback::<_, unsafe extern "C" fn(*const u8, *const u8) -> i32>(compare as unsafe fn(*const u8, *const u8) -> i32))`
#[inline]
pub fn c_callback<F: Copy, C: Copy>(function: F) -> C {
    if INTERPRETED {
        return same_bytes::<F, C>(function);
    }
    same_bytes::<usize, C>(code_for(fn_address(function), Signature::WORDS))
}

/// The same for a function with floats, or with more arguments.
#[inline]
pub fn c_callback_with<F: Copy, C: Copy>(function: F, signature: Signature) -> C {
    if INTERPRETED {
        return same_bytes::<F, C>(function);
    }
    same_bytes::<usize, C>(code_for(fn_address(function), signature))
}

/// A function pointer of C as a plain one. Its arguments and its result are at most 16 numbers and pointers. One that `c_callback` made becomes again
/// what it was, and the other way round.
#[inline]
pub fn plain_callback<C: Copy, F: Copy>(function: C) -> F {
    if INTERPRETED {
        return same_bytes::<C, F>(function);
    }
    same_bytes::<usize, F>(plain_for(same_bytes::<C, usize>(function), Signature::WORDS))
}

/// The same for a function with floats or with numbers of 8 or 16 bits. In rustc's build the bits above such a number stay as they are.
#[inline]
pub fn plain_callback_with<C: Copy, F: Copy>(function: C, signature: Signature) -> F {
    if INTERPRETED {
        return same_bytes::<C, F>(function);
    }
    same_bytes::<usize, F>(plain_for(same_bytes::<C, usize>(function), signature))
}

/// Rattle's interpreter runs no code of others, so there every function pointer is a plain one, and no function needs a stub. It calls a pointer only if
/// that has never been a number.
pub(crate) const INTERPRETED: bool = cfg!(feature = "interpret");

/// Null, `SIG_IGN` and `SIG_ERR` aren't functions, and mean the same on both sides.
#[inline]
pub(crate) fn is_mark(address: usize) -> bool {
    address.wrapping_add(1) <= 4096
}

/// A function of C with a plain pointer, which points to `code`. native/machine_code.S reads it.
#[repr(C)]
struct Foreign {
    /// What a plain call runs: the function, or what brings its arguments where C has them.
    runs: AtomicUsize,
    code: AtomicUsize,
    /// `Signature::numbers`, or zeros if they don't matter.
    numbers: [AtomicU64; 3],
}
const RECORDS: usize = 1024;
static FOREIGN: [Foreign; RECORDS] = [const { Foreign { runs: AtomicUsize::new(0), code: AtomicUsize::new(0), numbers: [const { AtomicU64::new(0) }; 3] } }; RECORDS];

fn code_for(function: usize, signature: Signature) -> usize {
    code_of_foreign(function).unwrap_or_else(|| stub_with(function, signature))
}

/// The code of a plain function pointer behind which is one of C.
pub(crate) fn code_of_foreign(function: usize) -> Option<usize> {
    if is_mark(function) {
        return Some(function);
    }
    let from_start = function.wrapping_sub((&raw const FOREIGN) as usize);
    (from_start < size_of_val(&FOREIGN)).then(|| FOREIGN[from_start / size_of::<Foreign>()].code.load(Ordering::Relaxed))
}

fn plain_for(code: usize, signature: Signature) -> usize {
    if is_mark(code) || INTERPRETED {
        return code;
    }
    let function = function_of_stub(code);
    // rustc's plain pointers are addresses of code themselves.
    if function != code || !cfg!(feature = "rattle") {
        return function;
    }
    let way = way_to_c(signature);
    let (runs, numbers) = (way.unwrap_or(code), if way.is_some() { signature.numbers() } else { [0; 3] });
    let first = (code >> 4) % RECORDS;
    for it in FOREIGN[first..].iter().chain(&FOREIGN[..first]) {
        // `code` comes last, so that whoever finds it finds all.
        if it.code.load(Ordering::Acquire) == 0 {
            if it.runs.compare_exchange(0, runs, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
                for (to, from) in it.numbers.iter().zip(numbers) {
                    to.store(from, Ordering::Relaxed);
                }
                it.code.store(code, Ordering::Release);
            }
            // Or another thread is filling it.
            while it.code.load(Ordering::Acquire) == 0 {
                core::hint::spin_loop();
            }
        }
        if it.code.load(Ordering::Relaxed) == code && it.numbers.iter().zip(numbers).all(|(have, want)| have.load(Ordering::Relaxed) == want) {
            return (&raw const it.code) as usize;
        }
    }
    panic!("more than {RECORDS} functions of C as plain pointers: raise the number in border.rs");
}

/// A weak function of C++ as a value: null if nothing defines it. The linker knows the address.
#[inline]
pub fn if_defined<F>(address: *mut c_void, function: Option<F>) -> Option<F> {
    if address.is_null() { None } else { function }
}

/// The address of a weak function that is in the program after all.
#[inline]
pub fn here() -> *mut c_void {
    core::ptr::dangling_mut()
}

/// The program or library that we are in, and its code. No size: not known yet.
struct Image {
    start: AtomicUsize,
    size: AtomicUsize,
    code: AtomicUsize,
    code_size: AtomicUsize,
}
static IMAGE: Image = Image { start: AtomicUsize::new(0), size: AtomicUsize::new(0), code: AtomicUsize::new(0), code_size: AtomicUsize::new(0) };

#[repr(C)]
struct ElfHeader {
    before: [u64; 4],
    segments: usize,
    _middle: [u32; 3],
    _header_size: u16,
    segment_size: u16,
    segment_count: u16,
}
#[repr(C)]
struct Segment {
    kind: u32,
    flags: u32,
    _offset: usize,
    address: usize,
    _physical: usize,
    _file_size: usize,
    size: usize,
}
unsafe extern "C" {
    safe fn rt_image() -> *const ElfHeader;
}

/// Reads the linker's list of segments.
#[cold]
fn find_image() {
    const LOADED: u32 = 1;
    const EXECUTABLE: u32 = 1;
    unsafe {
        let header = rt_image();
        let segments = (0..(*header).segment_count as usize).map(|i| &*header.byte_add((*header).segments + i * (*header).segment_size as usize).cast::<Segment>());
        let (mut first, mut end, mut code, mut code_end) = (usize::MAX, 0, usize::MAX, 0);
        for it in segments.filter(|it| it.kind == LOADED) {
            (first, end) = (first.min(it.address), end.max(it.address + it.size));
            if it.flags & EXECUTABLE != 0 {
                (code, code_end) = (code.min(it.address), code_end.max(it.address + it.size));
            }
        }
        // The header is where the first segment starts.
        let start = header as usize;
        IMAGE.start.store(start, Ordering::Relaxed);
        IMAGE.code.store(start + code - first, Ordering::Relaxed);
        IMAGE.code_size.store(code_end - code, Ordering::Relaxed);
        IMAGE.size.store(end - first, Ordering::Release);
    }
}

/// Where an address is in the file of our program or library, if it is in there.
#[inline]
pub fn place_in_image(address: usize) -> Option<usize> {
    let mut size = IMAGE.size.load(Ordering::Acquire);
    if size == 0 {
        find_image();
        size = IMAGE.size.load(Ordering::Acquire);
    }
    let place = address.wrapping_sub(IMAGE.start.load(Ordering::Relaxed));
    (place < size).then_some(place)
}

/// Whether an address is that of a plain function pointer: it lies in our data. A stub's, a function's of C and one of machine code are addresses of code.
#[inline]
pub(crate) fn is_plain(address: usize) -> bool {
    if !cfg!(feature = "rattle") || INTERPRETED {
        return true;
    }
    place_in_image(address).is_some() && address.wrapping_sub(IMAGE.code.load(Ordering::Relaxed)) >= IMAGE.code_size.load(Ordering::Relaxed)
}

/// The address that a plain function pointer has for a function with this address.
#[inline]
pub(crate) fn plain_address(address: usize, signature: Signature) -> usize {
    // In swap mode every function pointer is C's.
    if cfg!(feature = "swap") || (cfg!(feature = "rattle") && is_plain(address)) { address } else { plain_for(address, signature) }
}
