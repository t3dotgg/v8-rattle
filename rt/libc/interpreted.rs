//! The part of libc that small programs use, in Rust, for `rattle interpret` (feature `interpret`). The interpreter runs a program by the rules of Rattle's own
//! semantics and stops at the first thing that they don't allow, but it knows no foreign code. `tools/difftest.py port --steps interpret` uses it.
//!
//! Each piece of memory from `malloc` is a block of its own, which ends where the object ends (but for its alignment), holds nothing before something is
//! written, and is gone after `free`.

use super::{FILE, VaList, errno, stderr, stdin, stdout};
use crate::{Global, Pointer, c_void};
use core::mem::MaybeUninit;
use std::io::Write;

// ------------------------------------------------------------------------------------------------------------ stdlib.h

const PAGE: usize = 4096;

/// Lies before each object.
#[repr(C)]
#[derive(Clone, Copy)]
struct Header {
    start: *mut u8,
    total: usize,
    size: usize,
    mark: usize,
}
const MARK: usize = 0x6d61_6c6c_6f63;

unsafe fn allocate(size: usize, align: usize) -> *mut c_void {
    if size > 1 << 40 {
        *errno() = super::ENOMEM;
        return core::ptr::null_mut();
    }
    let align = align.max(16);
    let total = (size + size_of::<Header>() + 2 * align).next_multiple_of(PAGE);
    let start = pages::map(total);
    let object = start.wrapping_add((total - size) & !(align - 1));
    let mut i = 0;
    while i + PAGE <= size {
        object.add(i).cast::<MaybeUninit<[u8; PAGE]>>().write_unaligned(MaybeUninit::uninit());
        i += PAGE;
    }
    while i < size {
        object.add(i).cast::<MaybeUninit<u8>>().write(MaybeUninit::uninit());
        i += 1;
    }
    object.cast::<Header>().sub(1).write(Header { start, total, size, mark: MARK });
    object.cast()
}

unsafe fn header(object: *mut c_void) -> Header {
    let it = object.cast::<Header>().sub(1).read();
    assert!(it.mark == MARK, "free or realloc of what malloc didn't give");
    it
}

pub unsafe fn malloc(size: usize) -> *mut c_void {
    allocate(size, 16)
}

pub unsafe fn calloc(count: usize, size: usize) -> *mut c_void {
    let Some(size) = count.checked_mul(size) else { return core::ptr::null_mut() };
    let object = allocate(size, 16);
    if !object.is_null() {
        memset(object, 0, size);
    }
    object
}

pub unsafe fn free(object: *mut c_void) {
    if !object.is_null() {
        let it = header(object);
        pages::unmap(it.start, it.total);
    }
}

pub unsafe fn realloc(object: *mut c_void, size: usize) -> *mut c_void {
    if object.is_null() {
        return malloc(size);
    }
    let to = malloc(size);
    if !to.is_null() {
        copy_any(to.cast(), object.cast(), header(object).size.min(size));
        free(object);
    }
    to
}

pub unsafe fn posix_memalign(to: *mut *mut c_void, align: usize, size: usize) -> i32 {
    let object = allocate(size, align);
    if object.is_null() {
        return super::ENOMEM;
    }
    *to = object;
    0
}

pub unsafe fn aligned_alloc(align: usize, size: usize) -> *mut c_void {
    allocate(size, align)
}

pub unsafe fn malloc_usable_size(object: *mut c_void) -> usize {
    if object.is_null() { 0 } else { header(object).size }
}

pub unsafe fn __errno_location() -> *mut i32 {
    static ERRNO: Global<i32> = Global::new(0);
    ERRNO.p().address()
}

enum AtExit {
    /// `rt`'s own, a function of C.
    Destroy(unsafe extern "C" fn(*mut c_void), *mut c_void),
    /// The program's, a plain function: `c_callback` leaves it as it is.
    Call(unsafe fn()),
}
static AT_EXIT: Global<Vec<AtExit>> = Global::new(Vec::new());

pub unsafe fn __cxa_atexit(run: unsafe extern "C" fn(*mut c_void), object: *mut c_void, _library: *mut c_void) -> i32 {
    (*AT_EXIT.p()).push(AtExit::Destroy(run, object));
    0
}

pub unsafe fn atexit(run: Option<unsafe extern "C" fn()>) -> i32 {
    (*AT_EXIT.p()).push(AtExit::Call(crate::same_bytes(run)));
    0
}

/// The main thread's end is the program's.
pub unsafe fn __cxa_thread_atexit_impl(run: unsafe extern "C" fn(*mut c_void), object: *mut c_void, library: *mut c_void) -> i32 {
    __cxa_atexit(run, object, library)
}

pub unsafe fn exit(code: i32) -> ! {
    while let Some(it) = (*AT_EXIT.p()).pop() {
        match it {
            AtExit::Destroy(run, object) => run(object),
            AtExit::Call(run) => run(),
        }
    }
    _exit(code)
}

pub unsafe fn _exit(code: i32) -> ! {
    std::process::exit(code)
}

pub unsafe fn abort() -> ! {
    std::process::exit(134)
}

pub unsafe fn abs(x: i32) -> i32 {
    x.wrapping_abs()
}

pub unsafe fn getenv(_name: *const i8) -> *mut i8 {
    core::ptr::null_mut()
}

unsafe fn number(text: *const i8, end: *mut *mut i8, base: i32) -> (bool, u128) {
    let mut at = text;
    while isspace(*at as u8 as i32) != 0 {
        at = at.add(1);
    }
    let is_negative = *at == b'-' as i8;
    if is_negative || *at == b'+' as i8 {
        at = at.add(1);
    }
    let mut base = base as u32;
    let is_hex = *at == b'0' as i8 && (*at.add(1) | 32) == b'x' as i8 && (*at.add(2) as u8 as char).is_ascii_hexdigit();
    if (base == 0 || base == 16) && is_hex {
        base = 16;
        at = at.add(2);
    } else if base == 0 {
        base = if *at == b'0' as i8 { 8 } else { 10 };
    }
    let (mut value, mut has_digits) = (0u128, false);
    while let Some(digit) = (*at as u8 as char).to_digit(base) {
        value = value.saturating_mul(base as u128).saturating_add(digit as u128).min(1 << 100);
        has_digits = true;
        at = at.add(1);
    }
    if !end.is_null() {
        *end = if has_digits { at.cast_mut() } else { text.cast_mut() };
    }
    (is_negative, value)
}

pub unsafe fn strtol(text: *const i8, end: *mut *mut i8, base: i32) -> i64 {
    let (is_negative, value) = number(text, end, base);
    let limit = i64::MAX as u128 + is_negative as u128;
    if value > limit {
        *errno() = super::ERANGE;
    }
    let value = value.min(limit) as u64 as i64;
    if is_negative { value.wrapping_neg() } else { value }
}

pub unsafe fn strtoul(text: *const i8, end: *mut *mut i8, base: i32) -> u64 {
    let (is_negative, value) = number(text, end, base);
    if value > u64::MAX as u128 {
        *errno() = super::ERANGE;
        return u64::MAX;
    }
    if is_negative { (value as u64).wrapping_neg() } else { value as u64 }
}

pub use strtol as strtoll;
pub use strtoul as strtoull;

pub unsafe fn atoi(text: *const i8) -> i32 {
    strtol(text, core::ptr::null_mut(), 10) as i32
}

pub unsafe fn atol(text: *const i8) -> i64 {
    strtol(text, core::ptr::null_mut(), 10)
}

type Compare = unsafe fn(*const c_void, *const c_void) -> i32;

/// By insertion, which keeps what is equal in order, as glibc's does.
pub unsafe fn qsort(base: *mut c_void, count: usize, size: usize, compare: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> i32>) {
    let compare = crate::same_bytes::<_, Option<Compare>>(compare).unwrap();
    let base = base.cast::<u8>();
    let held = malloc(size).cast::<u8>();
    for i in 1..count {
        copy_any(held, base.add(i * size), size);
        let mut to = i;
        while to > 0 && compare(base.add((to - 1) * size).cast(), held.cast()) > 0 {
            copy_any(base.add(to * size), base.add((to - 1) * size), size);
            to -= 1;
        }
        copy_any(base.add(to * size), held, size);
    }
    free(held.cast());
}

pub unsafe fn bsearch(key: *const c_void, base: *const c_void, count: usize, size: usize, compare: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> i32>) -> *mut c_void {
    let compare = crate::same_bytes::<_, Option<Compare>>(compare).unwrap();
    let (mut first, mut end) = (0, count);
    while first < end {
        let middle = (first + end) / 2;
        let it = base.byte_add(middle * size);
        match compare(key, it) {
            0 => return it.cast_mut(),
            x if x < 0 => end = middle,
            _ => first = middle + 1,
        }
    }
    core::ptr::null_mut()
}

// ------------------------------------------------------------------------------------------------------------ string.h

/// Bytes with or without a value.
unsafe fn copy_any(to: *mut u8, from: *const u8, n: usize) {
    core::ptr::copy(from.cast::<MaybeUninit<u8>>(), to.cast::<MaybeUninit<u8>>(), n);
}

pub unsafe fn memcpy(to: *mut c_void, from: *const c_void, n: usize) -> *mut c_void {
    let (a, b) = (to as usize, from as usize);
    // Compilers make a `memcpy` of `*p = *q`, and p may be q.
    assert!(a == b || a + n <= b || b + n <= a, "memcpy with an overlap");
    copy_any(to.cast(), from.cast(), n);
    to
}

pub unsafe fn memmove(to: *mut c_void, from: *const c_void, n: usize) -> *mut c_void {
    copy_any(to.cast(), from.cast(), n);
    to
}

pub unsafe fn memset(to: *mut c_void, byte: i32, n: usize) -> *mut c_void {
    core::ptr::write_bytes(to.cast::<u8>(), byte as u8, n);
    to
}

pub unsafe fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> i32 {
    let (a, b) = (a.cast::<u8>(), b.cast::<u8>());
    for i in 0..n {
        if *a.add(i) != *b.add(i) {
            return *a.add(i) as i32 - *b.add(i) as i32;
        }
    }
    0
}

pub unsafe fn memchr(p: *const c_void, byte: i32, n: usize) -> *mut c_void {
    let p = p.cast::<u8>();
    for i in 0..n {
        if *p.add(i) == byte as u8 {
            return p.add(i).cast_mut().cast();
        }
    }
    core::ptr::null_mut()
}

pub unsafe fn strlen(text: *const i8) -> usize {
    let mut n = 0;
    while *text.add(n) != 0 {
        n += 1;
    }
    n
}

pub unsafe fn strnlen(text: *const i8, most: usize) -> usize {
    let mut n = 0;
    while n < most && *text.add(n) != 0 {
        n += 1;
    }
    n
}

pub unsafe fn stpcpy(to: *mut i8, from: *const i8) -> *mut i8 {
    let n = strlen(from);
    memcpy(to.cast(), from.cast(), n + 1);
    to.add(n)
}

pub unsafe fn strcpy(to: *mut i8, from: *const i8) -> *mut i8 {
    stpcpy(to, from);
    to
}

pub unsafe fn strncpy(to: *mut i8, from: *const i8, n: usize) -> *mut i8 {
    let length = strnlen(from, n);
    memcpy(to.cast(), from.cast(), length);
    memset(to.add(length).cast(), 0, n - length);
    to
}

pub unsafe fn strcat(to: *mut i8, from: *const i8) -> *mut i8 {
    stpcpy(to.add(strlen(to)), from);
    to
}

pub unsafe fn strncat(to: *mut i8, from: *const i8, n: usize) -> *mut i8 {
    let (end, length) = (to.add(strlen(to)), strnlen(from, n));
    memcpy(end.cast(), from.cast(), length);
    *end.add(length) = 0;
    to
}

pub unsafe fn strncmp(a: *const i8, b: *const i8, n: usize) -> i32 {
    for i in 0..n {
        let (x, y) = (*a.add(i) as u8, *b.add(i) as u8);
        if x != y || x == 0 {
            return x as i32 - y as i32;
        }
    }
    0
}

pub unsafe fn strcmp(a: *const i8, b: *const i8) -> i32 {
    strncmp(a, b, usize::MAX)
}

pub unsafe fn strchr(text: *const i8, c: i32) -> *mut i8 {
    let mut at = text;
    loop {
        if *at == c as i8 {
            return at.cast_mut();
        }
        if *at == 0 {
            return core::ptr::null_mut();
        }
        at = at.add(1);
    }
}

pub unsafe fn strrchr(text: *const i8, c: i32) -> *mut i8 {
    let mut i = strlen(text) + 1;
    while i > 0 {
        i -= 1;
        if *text.add(i) == c as i8 {
            return text.add(i).cast_mut();
        }
    }
    core::ptr::null_mut()
}

pub unsafe fn strstr(text: *const i8, what: *const i8) -> *mut i8 {
    let (n, mut at) = (strlen(what), text);
    loop {
        if strncmp(at, what, n) == 0 {
            return at.cast_mut();
        }
        if *at == 0 {
            return core::ptr::null_mut();
        }
        at = at.add(1);
    }
}

pub unsafe fn strspn(text: *const i8, accept: *const i8) -> usize {
    let mut n = 0;
    while *text.add(n) != 0 && !strchr(accept, *text.add(n) as i32).is_null() {
        n += 1;
    }
    n
}

pub unsafe fn strcspn(text: *const i8, reject: *const i8) -> usize {
    let mut n = 0;
    while *text.add(n) != 0 && strchr(reject, *text.add(n) as i32).is_null() {
        n += 1;
    }
    n
}

pub unsafe fn strdup(text: *const i8) -> *mut i8 {
    strcpy(malloc(strlen(text) + 1).cast(), text)
}

macro_rules! classes {
    ($($name:ident $test:ident)*) => { $(
        pub unsafe fn $name(c: i32) -> i32 {
            (c & 0x7f == c && (c as u8 as char).$test()) as i32
        }
    )* };
}
classes! {
    isalpha is_ascii_alphabetic  isdigit is_ascii_digit  isalnum is_ascii_alphanumeric  isupper is_ascii_uppercase  islower is_ascii_lowercase
    isxdigit is_ascii_hexdigit  ispunct is_ascii_punctuation  iscntrl is_ascii_control  isgraph is_ascii_graphic
}

pub unsafe fn isspace(c: i32) -> i32 {
    (c == 32 || 9 <= c && c <= 13) as i32
}

pub unsafe fn isprint(c: i32) -> i32 {
    (32 <= c && c < 127) as i32
}

pub unsafe fn toupper(c: i32) -> i32 {
    if islower(c) != 0 { c - 32 } else { c }
}

pub unsafe fn tolower(c: i32) -> i32 {
    if isupper(c) != 0 { c + 32 } else { c }
}

// ------------------------------------------------------------------------------------------------------------- stdio.h

static FILES: Global<[u64; 3]> = Global::new([0; 3]);

pub unsafe fn rt_stdin() -> *mut FILE {
    FILES.p().address().cast()
}

pub unsafe fn rt_stdout() -> *mut FILE {
    FILES.p().address().cast::<u64>().add(1).cast()
}

pub unsafe fn rt_stderr() -> *mut FILE {
    FILES.p().address().cast::<u64>().add(2).cast()
}

pub unsafe fn rt_environ() -> *mut *mut *mut i8 {
    static ENVIRON: Global<*mut *mut i8> = Global::zeroed();
    ENVIRON.p().address()
}

/// A program's `stdout`, which is a variable of C's.
pub unsafe fn address_of_stdout() -> *mut c_void {
    static PLACE: Global<*mut FILE> = Global::new(core::ptr::null_mut());
    *PLACE.p() = stdout();
    PLACE.p().address().cast()
}

pub unsafe fn address_of_stderr() -> *mut c_void {
    static PLACE: Global<*mut FILE> = Global::new(core::ptr::null_mut());
    *PLACE.p() = stderr();
    PLACE.p().address().cast()
}

fn put(bytes: &[u8], file: *mut FILE) {
    let is_written = if file == stderr() { std::io::stderr().write_all(bytes) } else { std::io::stdout().write_all(bytes) };
    assert!(is_written.is_ok() && file != stdin(), "a FILE that the interpreter doesn't know");
}

pub unsafe fn fflush(_file: *mut FILE) -> i32 {
    std::io::stdout().flush().is_err() as i32
}

pub unsafe fn fwrite(from: *const c_void, size: usize, n: usize, file: *mut FILE) -> usize {
    put(core::slice::from_raw_parts(from.cast::<u8>(), size * n), file);
    n
}

pub unsafe fn fputs(text: *const i8, file: *mut FILE) -> i32 {
    put(core::slice::from_raw_parts(text.cast::<u8>(), strlen(text)), file);
    1
}

pub unsafe fn puts(text: *const i8) -> i32 {
    fputs(text, stdout());
    put(b"\n", stdout());
    1
}

pub unsafe fn fputc(c: i32, file: *mut FILE) -> i32 {
    put(&[c as u8], file);
    c as u8 as i32
}

pub use fputc as putc;

pub unsafe fn putchar(c: i32) -> i32 {
    fputc(c, stdout())
}

pub unsafe fn write(fd: i32, from: *const c_void, n: usize) -> isize {
    fflush(stdout());
    put(core::slice::from_raw_parts(from.cast::<u8>(), n), if fd == 2 { stderr() } else { stdout() });
    n as isize
}

pub unsafe fn vfprintf(file: *mut FILE, format: *const i8, list: *mut VaList) -> i32 {
    let text = formatted(format, list);
    put(&text, file);
    text.len() as i32
}

pub unsafe fn vprintf(format: *const i8, list: *mut VaList) -> i32 {
    vfprintf(stdout(), format, list)
}

pub unsafe fn vsnprintf(to: *mut i8, size: usize, format: *const i8, list: *mut VaList) -> i32 {
    let text = formatted(format, list);
    if size > 0 {
        let n = text.len().min(size - 1);
        memcpy(to.cast(), text.as_ptr().cast(), n);
        *to.add(n) = 0;
    }
    text.len() as i32
}

pub unsafe fn vsprintf(to: *mut i8, format: *const i8, list: *mut VaList) -> i32 {
    vsnprintf(to, usize::MAX, format, list)
}

/// What follows a `%`.
#[derive(Clone, Copy)]
struct Field {
    is_left: bool,
    is_signed: bool,
    has_space: bool,
    is_other: bool,
    has_zeros: bool,
    width: usize,
    precision: Option<usize>,
}

unsafe fn formatted(format: *const i8, list: *mut VaList) -> Vec<u8> {
    let (mut out, mut at) = (Vec::new(), format.cast::<u8>());
    while *at != 0 {
        if *at != b'%' {
            out.push(*at);
            at = at.add(1);
            continue;
        }
        at = at.add(1);
        let mut field = Field { is_left: false, is_signed: false, has_space: false, is_other: false, has_zeros: false, width: 0, precision: None };
        loop {
            match *at {
                b'-' => field.is_left = true,
                b'+' => field.is_signed = true,
                b' ' => field.has_space = true,
                b'#' => field.is_other = true,
                b'0' => field.has_zeros = true,
                _ => break,
            }
            at = at.add(1);
        }
        let width = count(&mut at, list);
        field.is_left |= width < 0;
        field.width = width.unsigned_abs() as usize;
        if *at == b'.' {
            at = at.add(1);
            let precision = count(&mut at, list);
            field.precision = (precision >= 0).then_some(precision as usize);
        }
        // How many bits the argument has.
        let mut bits = 32;
        loop {
            match *at {
                b'h' => bits /= 2,
                b'l' | b'z' | b't' | b'j' | b'q' => bits = 64,
                b'L' => super::functions::abort(),
                _ => break,
            }
            at = at.add(1);
        }
        let kind = *at;
        at = at.add(1);
        match kind {
            b'd' | b'i' => {
                let word = VaListWord::word(list) as i64;
                let value = word << (64 - bits) >> (64 - bits);
                integer(&mut out, field, value < 0, value.unsigned_abs(), 10, "", false);
            }
            b'u' | b'o' | b'x' | b'X' => {
                let value = VaListWord::word(list) << (64 - bits) >> (64 - bits);
                let (base, prefix) = match kind {
                    b'u' => (10, ""),
                    b'o' => (8, "0"),
                    b'x' => (16, "0x"),
                    _ => (16, "0X"),
                };
                let mut field = field;
                (field.is_signed, field.has_space) = (false, false);
                integer(&mut out, field, false, value, base, if field.is_other && value != 0 { prefix } else { "" }, kind == b'X');
            }
            b'c' => pad(&mut out, field, "", &[VaListWord::word(list) as u8]),
            b's' => {
                let text = VaListWord::word(list) as usize as *const i8;
                let n = if text.is_null() { 6 } else { field.precision.map_or_else(|| strlen(text), |most| strnlen(text, most)) };
                let bytes = if text.is_null() { &b"(null)"[..] } else { core::slice::from_raw_parts(text.cast::<u8>(), n) };
                pad(&mut out, Field { has_zeros: false, ..field }, "", bytes);
            }
            b'p' => match VaListWord::word(list) {
                0 => pad(&mut out, field, "", b"(nil)"),
                value => integer(&mut out, field, false, value, 16, "0x", false),
            },
            b'f' | b'F' | b'e' | b'E' | b'g' | b'G' => float(&mut out, field, f64::from_bits(VaListWord::float(list)), kind),
            b'%' => out.push(b'%'),
            _ => super::functions::abort(),
        }
    }
    out
}

/// Every argument of our own is a word in memory (va.rs).
struct VaListWord;
impl VaListWord {
    unsafe fn word(list: *mut VaList) -> u64 {
        <u64 as crate::VaArg>::take(list)
    }
    unsafe fn float(list: *mut VaList) -> u64 {
        <f64 as crate::VaArg>::take(list).to_bits()
    }
}

/// A number in the format, or the next argument for `*`.
unsafe fn count(at: &mut *const u8, list: *mut VaList) -> i32 {
    if **at == b'*' {
        *at = (*at).add(1);
        return VaListWord::word(list) as i32;
    }
    let mut n = 0;
    while (**at).is_ascii_digit() {
        n = n * 10 + (**at - b'0') as i32;
        *at = (*at).add(1);
    }
    n
}

fn pad(out: &mut Vec<u8>, field: Field, sign: &str, digits: &[u8]) {
    let missing = field.width.saturating_sub(sign.len() + digits.len());
    let fill = |out: &mut Vec<u8>, byte: u8| {
        for _ in 0..missing {
            out.push(byte);
        }
    };
    if !field.is_left && !field.has_zeros {
        fill(out, b' ');
    }
    out.extend_from_slice(sign.as_bytes());
    if !field.is_left && field.has_zeros {
        fill(out, b'0');
    }
    out.extend_from_slice(digits);
    if field.is_left {
        fill(out, b' ');
    }
}

fn sign_of(field: Field, is_negative: bool) -> &'static str {
    if is_negative {
        "-"
    } else if field.is_signed {
        "+"
    } else if field.has_space {
        " "
    } else {
        ""
    }
}

fn integer(out: &mut Vec<u8>, field: Field, is_negative: bool, value: u64, base: u64, prefix: &str, is_upper: bool) {
    let mut digits = Vec::new();
    let mut rest = value;
    while rest != 0 {
        let digit = (rest % base) as u8;
        digits.push(if digit < 10 { b'0' + digit } else { digit - 10 + if is_upper { b'A' } else { b'a' } });
        rest /= base;
    }
    while digits.len() < field.precision.unwrap_or(1) {
        digits.push(b'0');
    }
    digits.reverse();
    let sign = if prefix.is_empty() { sign_of(field, is_negative) } else { prefix };
    pad(out, Field { has_zeros: field.has_zeros && field.precision.is_none(), ..field }, sign, &digits);
}

/// `d.ddde+dd` with this many digits after the point.
fn exponential(x: f64, precision: usize) -> (String, i32) {
    let text = format!("{x:.precision$e}");
    let (digits, exponent) = text.split_once('e').unwrap();
    (String::from(digits), exponent.parse::<i32>().unwrap())
}

fn float(out: &mut Vec<u8>, field: Field, value: f64, kind: u8) {
    let (sign, x) = (sign_of(field, value.is_sign_negative()), value.abs());
    let precision = field.precision.unwrap_or(6);
    if !value.is_finite() {
        let text = if x.is_nan() { "nan" } else { "inf" };
        return pad(out, Field { has_zeros: false, ..field }, sign, text.as_bytes());
    }
    let with_exponent = |(digits, exponent): (String, i32)| format!("{digits}e{}{:02}", if exponent < 0 { '-' } else { '+' }, exponent.unsigned_abs());
    let without_zeros = |text: String| if text.contains('.') && !field.is_other { String::from(text.trim_end_matches('0').trim_end_matches('.')) } else { text };
    let mut text = match kind | 32 {
        b'f' => format!("{x:.precision$}"),
        b'e' => with_exponent(exponential(x, precision)),
        _ => {
            let precision = precision.max(1);
            let (digits, exponent) = exponential(x, precision - 1);
            if exponent < -4 || exponent >= precision as i32 {
                with_exponent((without_zeros(digits), exponent))
            } else {
                let after = (precision as i32 - 1 - exponent) as usize;
                without_zeros(format!("{x:.after$}"))
            }
        }
    };
    if kind & 32 == 0 {
        text = text.to_uppercase();
    }
    pad(out, field, sign, text.as_bytes());
}
