//! libc's functions in swap mode (rt/swap.rs): each has a number in the program's table of helpers.
// Written by tools/swap/libc.py.

use super::*;
use crate::f80;
use crate::swap::{code_in, helper};

#[inline(always)]
pub unsafe fn fopen(filename: *const i8, modes: *const i8) -> *mut FILE {
    crate::plain::transmute::<usize, *mut FILE>(code_in::<unsafe fn(usize, usize) -> usize>(helper(32))(crate::word_of(filename) as usize, crate::word_of(modes) as usize))
}

#[inline(always)]
pub unsafe fn fdopen(fd: i32, modes: *const i8) -> *mut FILE {
    crate::plain::transmute::<usize, *mut FILE>(code_in::<unsafe fn(usize, usize) -> usize>(helper(33))(crate::word_of(fd) as usize, crate::word_of(modes) as usize))
}

#[inline(always)]
pub unsafe fn freopen(filename: *const i8, modes: *const i8, stream: *mut FILE) -> *mut FILE {
    crate::plain::transmute::<usize, *mut FILE>(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(34))(crate::word_of(filename) as usize, crate::word_of(modes) as usize, crate::word_of(stream) as usize))
}

#[inline(always)]
pub unsafe fn fclose(stream: *mut FILE) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(35))(crate::word_of(stream) as usize) as i32
}

#[inline(always)]
pub unsafe fn fread(ptr: *mut c_void, size: usize, n: usize, stream: *mut FILE) -> usize {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(36))(crate::word_of(ptr) as usize, crate::word_of(size) as usize, crate::word_of(n) as usize, crate::word_of(stream) as usize) as usize
}

#[inline(always)]
pub unsafe fn fwrite(ptr: *const c_void, size: usize, n: usize, s: *mut FILE) -> usize {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(37))(crate::word_of(ptr) as usize, crate::word_of(size) as usize, crate::word_of(n) as usize, crate::word_of(s) as usize) as usize
}

#[inline(always)]
pub unsafe fn fflush(stream: *mut FILE) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(38))(crate::word_of(stream) as usize) as i32
}

#[inline(always)]
pub unsafe fn fseek(stream: *mut FILE, off: i64, whence: i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(39))(crate::word_of(stream) as usize, crate::word_of(off) as usize, crate::word_of(whence) as usize) as i32
}

#[inline(always)]
pub unsafe fn fseeko(stream: *mut FILE, off: i64, whence: i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(40))(crate::word_of(stream) as usize, crate::word_of(off) as usize, crate::word_of(whence) as usize) as i32
}

#[inline(always)]
pub unsafe fn ftell(stream: *mut FILE) -> i64 {
    code_in::<unsafe fn(usize) -> usize>(helper(41))(crate::word_of(stream) as usize) as i64
}

#[inline(always)]
pub unsafe fn ftello(stream: *mut FILE) -> i64 {
    code_in::<unsafe fn(usize) -> usize>(helper(42))(crate::word_of(stream) as usize) as i64
}

#[inline(always)]
pub unsafe fn rewind(stream: *mut FILE) {
    code_in::<unsafe fn(usize) -> usize>(helper(43))(crate::word_of(stream) as usize);
}

#[inline(always)]
pub unsafe fn fgets(s: *mut i8, n: i32, stream: *mut FILE) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(44))(crate::word_of(s) as usize, crate::word_of(n) as usize, crate::word_of(stream) as usize))
}

#[inline(always)]
pub unsafe fn fgetc(stream: *mut FILE) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(45))(crate::word_of(stream) as usize) as i32
}

#[inline(always)]
pub unsafe fn getc(stream: *mut FILE) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(46))(crate::word_of(stream) as usize) as i32
}

#[inline(always)]
pub unsafe fn fputs(s: *const i8, stream: *mut FILE) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(47))(crate::word_of(s) as usize, crate::word_of(stream) as usize) as i32
}

#[inline(always)]
pub unsafe fn fputc(c: i32, stream: *mut FILE) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(48))(crate::word_of(c) as usize, crate::word_of(stream) as usize) as i32
}

#[inline(always)]
pub unsafe fn putc(c: i32, stream: *mut FILE) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(49))(crate::word_of(c) as usize, crate::word_of(stream) as usize) as i32
}

#[inline(always)]
pub unsafe fn puts(s: *const i8) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(50))(crate::word_of(s) as usize) as i32
}

#[inline(always)]
pub unsafe fn putchar(c: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(51))(crate::word_of(c) as usize) as i32
}

#[inline(always)]
pub unsafe fn getchar() -> i32 {
    code_in::<unsafe fn() -> usize>(helper(52))() as i32
}

#[inline(always)]
pub unsafe fn ungetc(c: i32, stream: *mut FILE) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(53))(crate::word_of(c) as usize, crate::word_of(stream) as usize) as i32
}

#[inline(always)]
pub unsafe fn feof(stream: *mut FILE) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(54))(crate::word_of(stream) as usize) as i32
}

#[inline(always)]
pub unsafe fn ferror(stream: *mut FILE) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(55))(crate::word_of(stream) as usize) as i32
}

#[inline(always)]
pub unsafe fn clearerr(stream: *mut FILE) {
    code_in::<unsafe fn(usize) -> usize>(helper(56))(crate::word_of(stream) as usize);
}

#[inline(always)]
pub unsafe fn fileno(stream: *mut FILE) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(57))(crate::word_of(stream) as usize) as i32
}

#[inline(always)]
pub unsafe fn setvbuf(stream: *mut FILE, buf: *mut i8, modes: i32, n: usize) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(58))(crate::word_of(stream) as usize, crate::word_of(buf) as usize, crate::word_of(modes) as usize, crate::word_of(n) as usize) as i32
}

#[inline(always)]
pub unsafe fn setbuf(stream: *mut FILE, buf: *mut i8) {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(59))(crate::word_of(stream) as usize, crate::word_of(buf) as usize);
}

#[inline(always)]
pub unsafe fn perror(s: *const i8) {
    code_in::<unsafe fn(usize) -> usize>(helper(60))(crate::word_of(s) as usize);
}

#[inline(always)]
pub unsafe fn remove(filename: *const i8) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(61))(crate::word_of(filename) as usize) as i32
}

#[inline(always)]
pub unsafe fn rename(old: *const i8, new: *const i8) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(62))(crate::word_of(old) as usize, crate::word_of(new) as usize) as i32
}

#[inline(always)]
pub unsafe fn tmpfile() -> *mut FILE {
    crate::plain::transmute::<usize, *mut FILE>(code_in::<unsafe fn() -> usize>(helper(63))())
}

#[inline(always)]
pub unsafe fn getline(lineptr: *mut *mut i8, n: *mut usize, stream: *mut FILE) -> isize {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(64))(crate::word_of(lineptr) as usize, crate::word_of(n) as usize, crate::word_of(stream) as usize) as isize
}

#[inline(always)]
pub unsafe fn popen(command: *const i8, modes: *const i8) -> *mut FILE {
    crate::plain::transmute::<usize, *mut FILE>(code_in::<unsafe fn(usize, usize) -> usize>(helper(65))(crate::word_of(command) as usize, crate::word_of(modes) as usize))
}

#[inline(always)]
pub unsafe fn pclose(stream: *mut FILE) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(66))(crate::word_of(stream) as usize) as i32
}

#[inline(always)]
pub unsafe fn vprintf(format: *const i8, arg: *mut VaList) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(67))(crate::word_of(format) as usize, crate::word_of(arg) as usize) as i32
}

#[inline(always)]
pub unsafe fn vfprintf(s: *mut FILE, format: *const i8, arg: *mut VaList) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(68))(crate::word_of(s) as usize, crate::word_of(format) as usize, crate::word_of(arg) as usize) as i32
}

#[inline(always)]
pub unsafe fn vsprintf(s: *mut i8, format: *const i8, arg: *mut VaList) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(69))(crate::word_of(s) as usize, crate::word_of(format) as usize, crate::word_of(arg) as usize) as i32
}

#[inline(always)]
pub unsafe fn vsnprintf(s: *mut i8, maxlen: usize, format: *const i8, arg: *mut VaList) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(70))(crate::word_of(s) as usize, crate::word_of(maxlen) as usize, crate::word_of(format) as usize, crate::word_of(arg) as usize) as i32
}

#[inline(always)]
pub unsafe fn vasprintf(ptr: *mut *mut i8, f: *const i8, arg: *mut VaList) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(71))(crate::word_of(ptr) as usize, crate::word_of(f) as usize, crate::word_of(arg) as usize) as i32
}

#[inline(always)]
pub unsafe fn vscanf(format: *const i8, arg: *mut VaList) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(72))(crate::word_of(format) as usize, crate::word_of(arg) as usize) as i32
}

#[inline(always)]
pub unsafe fn vfscanf(s: *mut FILE, format: *const i8, arg: *mut VaList) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(73))(crate::word_of(s) as usize, crate::word_of(format) as usize, crate::word_of(arg) as usize) as i32
}

#[inline(always)]
pub unsafe fn vsscanf(s: *const i8, format: *const i8, arg: *mut VaList) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(74))(crate::word_of(s) as usize, crate::word_of(format) as usize, crate::word_of(arg) as usize) as i32
}

#[inline(always)]
pub unsafe fn malloc(size: usize) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize) -> usize>(helper(75))(crate::word_of(size) as usize))
}

#[inline(always)]
pub unsafe fn calloc(nmemb: usize, size: usize) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize) -> usize>(helper(76))(crate::word_of(nmemb) as usize, crate::word_of(size) as usize))
}

#[inline(always)]
pub unsafe fn realloc(ptr: *mut c_void, size: usize) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize) -> usize>(helper(77))(crate::word_of(ptr) as usize, crate::word_of(size) as usize))
}

#[inline(always)]
pub unsafe fn free(ptr: *mut c_void) {
    code_in::<unsafe fn(usize) -> usize>(helper(78))(crate::word_of(ptr) as usize);
}

#[inline(always)]
pub unsafe fn posix_memalign(memptr: *mut *mut c_void, alignment: usize, size: usize) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(79))(crate::word_of(memptr) as usize, crate::word_of(alignment) as usize, crate::word_of(size) as usize) as i32
}

#[inline(always)]
pub unsafe fn aligned_alloc(alignment: usize, size: usize) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize) -> usize>(helper(80))(crate::word_of(alignment) as usize, crate::word_of(size) as usize))
}

#[inline(always)]
pub unsafe fn malloc_usable_size(ptr: *mut c_void) -> usize {
    code_in::<unsafe fn(usize) -> usize>(helper(81))(crate::word_of(ptr) as usize) as usize
}

#[inline(always)]
pub unsafe fn abort() -> ! {
    code_in::<unsafe fn() -> usize>(helper(82))();
    crate::trap()
}

#[inline(always)]
pub unsafe fn exit(status: i32) -> ! {
    code_in::<unsafe fn(usize) -> usize>(helper(83))(crate::word_of(status) as usize);
    crate::trap()
}

#[inline(always)]
pub unsafe fn atexit(func: Option<unsafe extern "C" fn()>) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(84))(crate::word_of(func) as usize) as i32
}

#[inline(always)]
pub unsafe fn getenv(name: *const i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize) -> usize>(helper(85))(crate::word_of(name) as usize))
}

#[inline(always)]
pub unsafe fn setenv(name: *const i8, value: *const i8, replace: i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(86))(crate::word_of(name) as usize, crate::word_of(value) as usize, crate::word_of(replace) as usize) as i32
}

#[inline(always)]
pub unsafe fn unsetenv(name: *const i8) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(87))(crate::word_of(name) as usize) as i32
}

#[inline(always)]
pub unsafe fn atoi(nptr: *const i8) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(88))(crate::word_of(nptr) as usize) as i32
}

#[inline(always)]
pub unsafe fn atol(nptr: *const i8) -> i64 {
    code_in::<unsafe fn(usize) -> usize>(helper(89))(crate::word_of(nptr) as usize) as i64
}

#[inline(always)]
pub unsafe fn atof(nptr: *const i8) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(14))(crate::word_of(nptr) as usize, *(helper(90) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn strtod(nptr: *const i8, endptr: *mut *mut i8) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(15))(crate::word_of(nptr) as usize, crate::word_of(endptr) as usize, *(helper(91) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn strtof(nptr: *const i8, endptr: *mut *mut i8) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(15))(crate::word_of(nptr) as usize, crate::word_of(endptr) as usize, *(helper(92) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn strtol(nptr: *const i8, endptr: *mut *mut i8, base: i32) -> i64 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(93))(crate::word_of(nptr) as usize, crate::word_of(endptr) as usize, crate::word_of(base) as usize) as i64
}

#[inline(always)]
pub unsafe fn strtoul(nptr: *const i8, endptr: *mut *mut i8, base: i32) -> u64 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(94))(crate::word_of(nptr) as usize, crate::word_of(endptr) as usize, crate::word_of(base) as usize) as u64
}

#[inline(always)]
pub unsafe fn strtoll(nptr: *const i8, endptr: *mut *mut i8, base: i32) -> i64 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(95))(crate::word_of(nptr) as usize, crate::word_of(endptr) as usize, crate::word_of(base) as usize) as i64
}

#[inline(always)]
pub unsafe fn strtoull(nptr: *const i8, endptr: *mut *mut i8, base: i32) -> u64 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(96))(crate::word_of(nptr) as usize, crate::word_of(endptr) as usize, crate::word_of(base) as usize) as u64
}

#[inline(always)]
pub unsafe fn qsort(base: *mut c_void, nmemb: usize, size: usize, compar: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> i32>) {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(97))(crate::word_of(base) as usize, crate::word_of(nmemb) as usize, crate::word_of(size) as usize, crate::word_of(compar) as usize);
}

#[inline(always)]
pub unsafe fn bsearch(key: *const c_void, base: *const c_void, nmemb: usize, size: usize, compar: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> i32>) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize, usize, usize, usize) -> usize>(helper(98))(crate::word_of(key) as usize, crate::word_of(base) as usize, crate::word_of(nmemb) as usize, crate::word_of(size) as usize, crate::word_of(compar) as usize))
}

#[inline(always)]
pub unsafe fn rand() -> i32 {
    code_in::<unsafe fn() -> usize>(helper(99))() as i32
}

#[inline(always)]
pub unsafe fn srand(seed: u32) {
    code_in::<unsafe fn(usize) -> usize>(helper(100))(crate::word_of(seed) as usize);
}

#[inline(always)]
pub unsafe fn random() -> i64 {
    code_in::<unsafe fn() -> usize>(helper(101))() as i64
}

#[inline(always)]
pub unsafe fn srandom(seed: u32) {
    code_in::<unsafe fn(usize) -> usize>(helper(102))(crate::word_of(seed) as usize);
}

#[inline(always)]
pub unsafe fn system(command: *const i8) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(103))(crate::word_of(command) as usize) as i32
}

#[inline(always)]
pub unsafe fn mkstemp(template: *mut i8) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(104))(crate::word_of(template) as usize) as i32
}

#[inline(always)]
pub unsafe fn mkdtemp(template: *mut i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize) -> usize>(helper(105))(crate::word_of(template) as usize))
}

#[inline(always)]
pub unsafe fn realpath(name: *const i8, resolved: *mut i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(106))(crate::word_of(name) as usize, crate::word_of(resolved) as usize))
}

#[inline(always)]
pub unsafe fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(107))(crate::word_of(dest) as usize, crate::word_of(src) as usize, crate::word_of(n) as usize))
}

#[inline(always)]
pub unsafe fn memmove(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(108))(crate::word_of(dest) as usize, crate::word_of(src) as usize, crate::word_of(n) as usize))
}

#[inline(always)]
pub unsafe fn memset(s: *mut c_void, c: i32, n: usize) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(109))(crate::word_of(s) as usize, crate::word_of(c) as usize, crate::word_of(n) as usize))
}

#[inline(always)]
pub unsafe fn memcmp(s1: *const c_void, s2: *const c_void, n: usize) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(110))(crate::word_of(s1) as usize, crate::word_of(s2) as usize, crate::word_of(n) as usize) as i32
}

#[inline(always)]
pub unsafe fn memchr(s: *const c_void, c: i32, n: usize) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(111))(crate::word_of(s) as usize, crate::word_of(c) as usize, crate::word_of(n) as usize))
}

#[inline(always)]
pub unsafe fn memrchr(s: *const c_void, c: i32, n: usize) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(112))(crate::word_of(s) as usize, crate::word_of(c) as usize, crate::word_of(n) as usize))
}

#[inline(always)]
pub unsafe fn memmem(haystack: *const c_void, haystacklen: usize, needle: *const c_void, needlelen: usize) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(113))(crate::word_of(haystack) as usize, crate::word_of(haystacklen) as usize, crate::word_of(needle) as usize, crate::word_of(needlelen) as usize))
}

#[inline(always)]
pub unsafe fn strlen(s: *const i8) -> usize {
    code_in::<unsafe fn(usize) -> usize>(helper(114))(crate::word_of(s) as usize) as usize
}

#[inline(always)]
pub unsafe fn strnlen(string: *const i8, maxlen: usize) -> usize {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(115))(crate::word_of(string) as usize, crate::word_of(maxlen) as usize) as usize
}

#[inline(always)]
pub unsafe fn strcpy(dest: *mut i8, src: *const i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(116))(crate::word_of(dest) as usize, crate::word_of(src) as usize))
}

#[inline(always)]
pub unsafe fn strncpy(dest: *mut i8, src: *const i8, n: usize) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(117))(crate::word_of(dest) as usize, crate::word_of(src) as usize, crate::word_of(n) as usize))
}

#[inline(always)]
pub unsafe fn stpcpy(dest: *mut i8, src: *const i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(118))(crate::word_of(dest) as usize, crate::word_of(src) as usize))
}

#[inline(always)]
pub unsafe fn strcat(dest: *mut i8, src: *const i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(119))(crate::word_of(dest) as usize, crate::word_of(src) as usize))
}

#[inline(always)]
pub unsafe fn strncat(dest: *mut i8, src: *const i8, n: usize) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(120))(crate::word_of(dest) as usize, crate::word_of(src) as usize, crate::word_of(n) as usize))
}

#[inline(always)]
pub unsafe fn strcmp(s1: *const i8, s2: *const i8) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(121))(crate::word_of(s1) as usize, crate::word_of(s2) as usize) as i32
}

#[inline(always)]
pub unsafe fn strncmp(s1: *const i8, s2: *const i8, n: usize) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(122))(crate::word_of(s1) as usize, crate::word_of(s2) as usize, crate::word_of(n) as usize) as i32
}

#[inline(always)]
pub unsafe fn strchr(s: *const i8, c: i32) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(123))(crate::word_of(s) as usize, crate::word_of(c) as usize))
}

#[inline(always)]
pub unsafe fn strrchr(s: *const i8, c: i32) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(124))(crate::word_of(s) as usize, crate::word_of(c) as usize))
}

#[inline(always)]
pub unsafe fn strstr(haystack: *const i8, needle: *const i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(125))(crate::word_of(haystack) as usize, crate::word_of(needle) as usize))
}

#[inline(always)]
pub unsafe fn strspn(s: *const i8, accept: *const i8) -> usize {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(126))(crate::word_of(s) as usize, crate::word_of(accept) as usize) as usize
}

#[inline(always)]
pub unsafe fn strcspn(s: *const i8, reject: *const i8) -> usize {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(127))(crate::word_of(s) as usize, crate::word_of(reject) as usize) as usize
}

#[inline(always)]
pub unsafe fn strpbrk(s: *const i8, accept: *const i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(128))(crate::word_of(s) as usize, crate::word_of(accept) as usize))
}

#[inline(always)]
pub unsafe fn strtok(s: *mut i8, delim: *const i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(129))(crate::word_of(s) as usize, crate::word_of(delim) as usize))
}

#[inline(always)]
pub unsafe fn strtok_r(s: *mut i8, delim: *const i8, save_ptr: *mut *mut i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(130))(crate::word_of(s) as usize, crate::word_of(delim) as usize, crate::word_of(save_ptr) as usize))
}

#[inline(always)]
pub unsafe fn strdup(s: *const i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize) -> usize>(helper(131))(crate::word_of(s) as usize))
}

#[inline(always)]
pub unsafe fn strndup(string: *const i8, n: usize) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(132))(crate::word_of(string) as usize, crate::word_of(n) as usize))
}

#[inline(always)]
pub unsafe fn strerror(errnum: i32) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize) -> usize>(helper(133))(crate::word_of(errnum) as usize))
}

#[inline(always)]
pub unsafe fn strerror_r(errnum: i32, buf: *mut i8, buflen: usize) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(134))(crate::word_of(errnum) as usize, crate::word_of(buf) as usize, crate::word_of(buflen) as usize))
}

#[inline(always)]
pub unsafe fn strsignal(sig: i32) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize) -> usize>(helper(135))(crate::word_of(sig) as usize))
}

#[inline(always)]
pub unsafe fn strcoll(s1: *const i8, s2: *const i8) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(136))(crate::word_of(s1) as usize, crate::word_of(s2) as usize) as i32
}

#[inline(always)]
pub unsafe fn bcmp(s1: *const c_void, s2: *const c_void, n: usize) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(137))(crate::word_of(s1) as usize, crate::word_of(s2) as usize, crate::word_of(n) as usize) as i32
}

#[inline(always)]
pub unsafe fn strcasecmp(s1: *const i8, s2: *const i8) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(138))(crate::word_of(s1) as usize, crate::word_of(s2) as usize) as i32
}

#[inline(always)]
pub unsafe fn strncasecmp(s1: *const i8, s2: *const i8, n: usize) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(139))(crate::word_of(s1) as usize, crate::word_of(s2) as usize, crate::word_of(n) as usize) as i32
}

#[inline(always)]
pub unsafe fn isalpha(a0: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(140))(crate::word_of(a0) as usize) as i32
}

#[inline(always)]
pub unsafe fn isdigit(a0: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(141))(crate::word_of(a0) as usize) as i32
}

#[inline(always)]
pub unsafe fn isalnum(a0: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(142))(crate::word_of(a0) as usize) as i32
}

#[inline(always)]
pub unsafe fn isspace(a0: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(143))(crate::word_of(a0) as usize) as i32
}

#[inline(always)]
pub unsafe fn isupper(a0: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(144))(crate::word_of(a0) as usize) as i32
}

#[inline(always)]
pub unsafe fn islower(a0: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(145))(crate::word_of(a0) as usize) as i32
}

#[inline(always)]
pub unsafe fn isprint(a0: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(146))(crate::word_of(a0) as usize) as i32
}

#[inline(always)]
pub unsafe fn isxdigit(a0: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(147))(crate::word_of(a0) as usize) as i32
}

#[inline(always)]
pub unsafe fn ispunct(a0: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(148))(crate::word_of(a0) as usize) as i32
}

#[inline(always)]
pub unsafe fn iscntrl(a0: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(149))(crate::word_of(a0) as usize) as i32
}

#[inline(always)]
pub unsafe fn isgraph(a0: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(150))(crate::word_of(a0) as usize) as i32
}

#[inline(always)]
pub unsafe fn isblank(a0: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(151))(crate::word_of(a0) as usize) as i32
}

#[inline(always)]
pub unsafe fn toupper(c: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(152))(crate::word_of(c) as usize) as i32
}

#[inline(always)]
pub unsafe fn tolower(c: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(153))(crate::word_of(c) as usize) as i32
}

#[inline(always)]
pub unsafe fn sin(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(154) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn cos(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(155) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn tan(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(156) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn asin(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(157) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn acos(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(158) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn atan(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(159) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn atan2(y: f64, x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(y.to_bits() as usize, x.to_bits() as usize, *(helper(160) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn sinh(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(161) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn cosh(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(162) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn tanh(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(163) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn asinh(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(164) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn acosh(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(165) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn atanh(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(166) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn exp(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(167) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn exp2(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(168) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn expm1(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(169) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn log(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(170) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn log2(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(171) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn log10(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(172) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn log1p(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(173) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn pow(x: f64, y: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(174) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn sqrt(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(175) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn cbrt(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(176) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn hypot(x: f64, y: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(177) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn fmod(x: f64, y: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(178) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn remainder(x: f64, y: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(179) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn floor(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(180) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn ceil(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(181) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn trunc(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(182) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn round(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(183) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn rint(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(184) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn nearbyint(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(185) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn lround(x: f64) -> i64 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(12))(x.to_bits() as usize, *(helper(186) as *const usize)) as i64
}

#[inline(always)]
pub unsafe fn llround(x: f64) -> i64 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(12))(x.to_bits() as usize, *(helper(187) as *const usize)) as i64
}

#[inline(always)]
pub unsafe fn lrint(x: f64) -> i64 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(12))(x.to_bits() as usize, *(helper(188) as *const usize)) as i64
}

#[inline(always)]
pub unsafe fn llrint(x: f64) -> i64 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(12))(x.to_bits() as usize, *(helper(189) as *const usize)) as i64
}

#[inline(always)]
pub unsafe fn modf(x: f64, iptr: *mut f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(4))(crate::word_of(iptr) as usize, x.to_bits() as usize, *(helper(190) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn frexp(x: f64, exponent: *mut i32) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(4))(crate::word_of(exponent) as usize, x.to_bits() as usize, *(helper(191) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn ldexp(x: f64, exponent: i32) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(4))(crate::word_of(exponent) as usize, x.to_bits() as usize, *(helper(192) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn scalbn(x: f64, n: i32) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(4))(crate::word_of(n) as usize, x.to_bits() as usize, *(helper(193) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn nextafter(x: f64, y: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(194) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn copysign(x: f64, y: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(195) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn fabs(x: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(196) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn fma(x: f64, y: f64, z: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(7))(x.to_bits() as usize, y.to_bits() as usize, z.to_bits() as usize, *(helper(197) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn fmin(x: f64, y: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(198) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn fmax(x: f64, y: f64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(199) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn sincos(x: f64, sinx: *mut f64, cosx: *mut f64) {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(13))(crate::word_of(sinx) as usize, crate::word_of(cosx) as usize, x.to_bits() as usize, *(helper(200) as *const usize));
}

#[inline(always)]
pub unsafe fn sinf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(201) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn cosf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(202) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn tanf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(203) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn asinf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(204) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn acosf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(205) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn atanf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(206) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn atan2f(y: f32, x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(y.to_bits() as usize, x.to_bits() as usize, *(helper(207) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn sinhf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(208) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn coshf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(209) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn tanhf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(210) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn expf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(211) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn exp2f(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(212) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn expm1f(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(213) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn logf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(214) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn log2f(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(215) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn log10f(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(216) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn log1pf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(217) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn powf(x: f32, y: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(218) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn sqrtf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(219) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn cbrtf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(220) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn hypotf(x: f32, y: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(221) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn fmodf(x: f32, y: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(222) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn floorf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(223) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn ceilf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(224) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn truncf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(225) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn roundf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(226) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn rintf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(227) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn nearbyintf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(228) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn lroundf(x: f32) -> i64 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(12))(x.to_bits() as usize, *(helper(229) as *const usize)) as i64
}

#[inline(always)]
pub unsafe fn modff(x: f32, iptr: *mut f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(4))(crate::word_of(iptr) as usize, x.to_bits() as usize, *(helper(230) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn frexpf(x: f32, exponent: *mut i32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(4))(crate::word_of(exponent) as usize, x.to_bits() as usize, *(helper(231) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn ldexpf(x: f32, exponent: i32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(4))(crate::word_of(exponent) as usize, x.to_bits() as usize, *(helper(232) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn nextafterf(x: f32, y: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(233) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn copysignf(x: f32, y: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(6))(x.to_bits() as usize, y.to_bits() as usize, *(helper(234) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn fabsf(x: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(5))(x.to_bits() as usize, *(helper(235) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn fmaf(x: f32, y: f32, z: f32) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(7))(x.to_bits() as usize, y.to_bits() as usize, z.to_bits() as usize, *(helper(236) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn fegetround() -> i32 {
    code_in::<unsafe fn() -> usize>(helper(237))() as i32
}

#[inline(always)]
pub unsafe fn fesetround(rounding_direction: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(238))(crate::word_of(rounding_direction) as usize) as i32
}

#[inline(always)]
pub unsafe fn time(timer: *mut i64) -> i64 {
    code_in::<unsafe fn(usize) -> usize>(helper(239))(crate::word_of(timer) as usize) as i64
}

#[inline(always)]
pub unsafe fn clock() -> i64 {
    code_in::<unsafe fn() -> usize>(helper(240))() as i64
}

#[inline(always)]
pub unsafe fn clock_gettime(clock_id: i32, tp: *mut timespec) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(241))(crate::word_of(clock_id) as usize, crate::word_of(tp) as usize) as i32
}

#[inline(always)]
pub unsafe fn clock_getres(clock_id: i32, res: *mut timespec) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(242))(crate::word_of(clock_id) as usize, crate::word_of(res) as usize) as i32
}

#[inline(always)]
pub unsafe fn clock_nanosleep(clock_id: i32, flags: i32, req: *const timespec, rem: *mut timespec) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(243))(crate::word_of(clock_id) as usize, crate::word_of(flags) as usize, crate::word_of(req) as usize, crate::word_of(rem) as usize) as i32
}

#[inline(always)]
pub unsafe fn nanosleep(requested_time: *const timespec, remaining: *mut timespec) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(244))(crate::word_of(requested_time) as usize, crate::word_of(remaining) as usize) as i32
}

#[inline(always)]
pub unsafe fn localtime(timer: *const i64) -> *mut tm {
    crate::plain::transmute::<usize, *mut tm>(code_in::<unsafe fn(usize) -> usize>(helper(245))(crate::word_of(timer) as usize))
}

#[inline(always)]
pub unsafe fn localtime_r(timer: *const i64, tp: *mut tm) -> *mut tm {
    crate::plain::transmute::<usize, *mut tm>(code_in::<unsafe fn(usize, usize) -> usize>(helper(246))(crate::word_of(timer) as usize, crate::word_of(tp) as usize))
}

#[inline(always)]
pub unsafe fn gmtime(timer: *const i64) -> *mut tm {
    crate::plain::transmute::<usize, *mut tm>(code_in::<unsafe fn(usize) -> usize>(helper(247))(crate::word_of(timer) as usize))
}

#[inline(always)]
pub unsafe fn gmtime_r(timer: *const i64, tp: *mut tm) -> *mut tm {
    crate::plain::transmute::<usize, *mut tm>(code_in::<unsafe fn(usize, usize) -> usize>(helper(248))(crate::word_of(timer) as usize, crate::word_of(tp) as usize))
}

#[inline(always)]
pub unsafe fn mktime(tp: *mut tm) -> i64 {
    code_in::<unsafe fn(usize) -> usize>(helper(249))(crate::word_of(tp) as usize) as i64
}

#[inline(always)]
pub unsafe fn timegm(tp: *mut tm) -> i64 {
    code_in::<unsafe fn(usize) -> usize>(helper(250))(crate::word_of(tp) as usize) as i64
}

#[inline(always)]
pub unsafe fn difftime(time1: i64, time0: i64) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(15))(crate::word_of(time1) as usize, crate::word_of(time0) as usize, *(helper(251) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn strftime(s: *mut i8, maxsize: usize, format: *const i8, tp: *const tm) -> usize {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(252))(crate::word_of(s) as usize, crate::word_of(maxsize) as usize, crate::word_of(format) as usize, crate::word_of(tp) as usize) as usize
}

#[inline(always)]
pub unsafe fn asctime_r(tp: *const tm, buf: *mut i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(253))(crate::word_of(tp) as usize, crate::word_of(buf) as usize))
}

#[inline(always)]
pub unsafe fn ctime_r(timer: *const i64, buf: *mut i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(254))(crate::word_of(timer) as usize, crate::word_of(buf) as usize))
}

#[inline(always)]
pub unsafe fn tzset() {
    code_in::<unsafe fn() -> usize>(helper(255))();
}

#[inline(always)]
pub unsafe fn gettimeofday(tv: *mut timeval, tz: *mut c_void) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(256))(crate::word_of(tv) as usize, crate::word_of(tz) as usize) as i32
}

#[inline(always)]
pub unsafe fn setitimer(which: u32, new: *const itimerval, old: *mut itimerval) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(257))(crate::word_of(which) as usize, crate::word_of(new) as usize, crate::word_of(old) as usize) as i32
}

#[inline(always)]
pub unsafe fn read(fd: i32, buf: *mut c_void, nbytes: usize) -> isize {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(258))(crate::word_of(fd) as usize, crate::word_of(buf) as usize, crate::word_of(nbytes) as usize) as isize
}

#[inline(always)]
pub unsafe fn write(fd: i32, buf: *const c_void, n: usize) -> isize {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(259))(crate::word_of(fd) as usize, crate::word_of(buf) as usize, crate::word_of(n) as usize) as isize
}

#[inline(always)]
pub unsafe fn pread(fd: i32, buf: *mut c_void, nbytes: usize, offset: i64) -> isize {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(260))(crate::word_of(fd) as usize, crate::word_of(buf) as usize, crate::word_of(nbytes) as usize, crate::word_of(offset) as usize) as isize
}

#[inline(always)]
pub unsafe fn pwrite(fd: i32, buf: *const c_void, n: usize, offset: i64) -> isize {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(261))(crate::word_of(fd) as usize, crate::word_of(buf) as usize, crate::word_of(n) as usize, crate::word_of(offset) as usize) as isize
}

#[inline(always)]
pub unsafe fn close(fd: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(262))(crate::word_of(fd) as usize) as i32
}

#[inline(always)]
pub unsafe fn lseek(fd: i32, offset: i64, whence: i32) -> i64 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(263))(crate::word_of(fd) as usize, crate::word_of(offset) as usize, crate::word_of(whence) as usize) as i64
}

#[inline(always)]
pub unsafe fn dup(fd: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(264))(crate::word_of(fd) as usize) as i32
}

#[inline(always)]
pub unsafe fn dup2(fd: i32, fd2: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(265))(crate::word_of(fd) as usize, crate::word_of(fd2) as usize) as i32
}

#[inline(always)]
pub unsafe fn pipe(pipedes: *mut i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(266))(crate::word_of(pipedes) as usize) as i32
}

#[inline(always)]
pub unsafe fn pipe2(pipedes: *mut i32, flags: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(267))(crate::word_of(pipedes) as usize, crate::word_of(flags) as usize) as i32
}

#[inline(always)]
pub unsafe fn getpid() -> i32 {
    code_in::<unsafe fn() -> usize>(helper(268))() as i32
}

#[inline(always)]
pub unsafe fn getppid() -> i32 {
    code_in::<unsafe fn() -> usize>(helper(269))() as i32
}

#[inline(always)]
pub unsafe fn gettid() -> i32 {
    code_in::<unsafe fn() -> usize>(helper(270))() as i32
}

#[inline(always)]
pub unsafe fn getuid() -> u32 {
    code_in::<unsafe fn() -> usize>(helper(271))() as u32
}

#[inline(always)]
pub unsafe fn geteuid() -> u32 {
    code_in::<unsafe fn() -> usize>(helper(272))() as u32
}

#[inline(always)]
pub unsafe fn isatty(fd: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(273))(crate::word_of(fd) as usize) as i32
}

#[inline(always)]
pub unsafe fn sysconf(name: i32) -> i64 {
    code_in::<unsafe fn(usize) -> usize>(helper(274))(crate::word_of(name) as usize) as i64
}

#[inline(always)]
pub unsafe fn getpagesize() -> i32 {
    code_in::<unsafe fn() -> usize>(helper(275))() as i32
}

#[inline(always)]
pub unsafe fn usleep(useconds: u32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(276))(crate::word_of(useconds) as usize) as i32
}

#[inline(always)]
pub unsafe fn sleep(seconds: u32) -> u32 {
    code_in::<unsafe fn(usize) -> usize>(helper(277))(crate::word_of(seconds) as usize) as u32
}

#[inline(always)]
pub unsafe fn unlink(name: *const i8) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(278))(crate::word_of(name) as usize) as i32
}

#[inline(always)]
pub unsafe fn rmdir(path: *const i8) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(279))(crate::word_of(path) as usize) as i32
}

#[inline(always)]
pub unsafe fn readlink(path: *const i8, buf: *mut i8, len: usize) -> isize {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(280))(crate::word_of(path) as usize, crate::word_of(buf) as usize, crate::word_of(len) as usize) as isize
}

#[inline(always)]
pub unsafe fn symlink(from: *const i8, to: *const i8) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(281))(crate::word_of(from) as usize, crate::word_of(to) as usize) as i32
}

#[inline(always)]
pub unsafe fn link(from: *const i8, to: *const i8) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(282))(crate::word_of(from) as usize, crate::word_of(to) as usize) as i32
}

#[inline(always)]
pub unsafe fn access(name: *const i8, r#type: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(283))(crate::word_of(name) as usize) as i32
}

#[inline(always)]
pub unsafe fn getcwd(buf: *mut i8, size: usize) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(284))(crate::word_of(buf) as usize, crate::word_of(size) as usize))
}

#[inline(always)]
pub unsafe fn chdir(path: *const i8) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(285))(crate::word_of(path) as usize) as i32
}

#[inline(always)]
pub unsafe fn fork() -> i32 {
    code_in::<unsafe fn() -> usize>(helper(286))() as i32
}

#[inline(always)]
pub unsafe fn execv(path: *const i8, argv: *const *mut i8) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(287))(crate::word_of(path) as usize, crate::word_of(argv) as usize) as i32
}

#[inline(always)]
pub unsafe fn execvp(file: *const i8, argv: *const *mut i8) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(288))(crate::word_of(file) as usize, crate::word_of(argv) as usize) as i32
}

#[inline(always)]
pub unsafe fn execve(path: *const i8, argv: *const *mut i8, envp: *const *mut i8) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(289))(crate::word_of(path) as usize, crate::word_of(argv) as usize, crate::word_of(envp) as usize) as i32
}

#[inline(always)]
pub unsafe fn _exit(status: i32) -> ! {
    code_in::<unsafe fn(usize) -> usize>(helper(290))(crate::word_of(status) as usize);
    crate::trap()
}

#[inline(always)]
pub unsafe fn ftruncate(fd: i32, length: i64) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(291))(crate::word_of(fd) as usize, crate::word_of(length) as usize) as i32
}

#[inline(always)]
pub unsafe fn truncate(file: *const i8, length: i64) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(292))(crate::word_of(file) as usize, crate::word_of(length) as usize) as i32
}

#[inline(always)]
pub unsafe fn fsync(fd: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(293))(crate::word_of(fd) as usize) as i32
}

#[inline(always)]
pub unsafe fn alarm(seconds: u32) -> u32 {
    code_in::<unsafe fn(usize) -> usize>(helper(294))(crate::word_of(seconds) as usize) as u32
}

#[inline(always)]
pub unsafe fn pause() -> i32 {
    code_in::<unsafe fn() -> usize>(helper(295))() as i32
}

#[inline(always)]
pub unsafe fn gethostname(name: *mut i8, len: usize) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(296))(crate::word_of(name) as usize, crate::word_of(len) as usize) as i32
}

#[inline(always)]
pub unsafe fn creat(file: *const i8, mode: u32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(297))(crate::word_of(file) as usize, crate::word_of(mode) as usize) as i32
}

#[inline(always)]
pub unsafe fn posix_fallocate(fd: i32, offset: i64, len: i64) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(298))(crate::word_of(fd) as usize, crate::word_of(offset) as usize, crate::word_of(len) as usize) as i32
}

#[inline(always)]
pub unsafe fn fallocate(fd: i32, mode: i32, offset: i64, len: i64) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(299))(crate::word_of(fd) as usize, crate::word_of(mode) as usize, crate::word_of(offset) as usize, crate::word_of(len) as usize) as i32
}

#[inline(always)]
pub unsafe fn posix_fadvise(fd: i32, offset: i64, len: i64, advise: i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(300))(crate::word_of(fd) as usize, crate::word_of(offset) as usize, crate::word_of(len) as usize, crate::word_of(advise) as usize) as i32
}

#[inline(always)]
pub unsafe fn stat(file: *const i8, buf: *mut stat) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(301))(crate::word_of(file) as usize, crate::word_of(buf) as usize) as i32
}

#[inline(always)]
pub unsafe fn fstat(fd: i32, buf: *mut stat) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(302))(crate::word_of(fd) as usize, crate::word_of(buf) as usize) as i32
}

#[inline(always)]
pub unsafe fn lstat(file: *const i8, buf: *mut stat) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(303))(crate::word_of(file) as usize, crate::word_of(buf) as usize) as i32
}

#[inline(always)]
pub unsafe fn mkdir(path: *const i8, mode: u32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(304))(crate::word_of(path) as usize, crate::word_of(mode) as usize) as i32
}

#[inline(always)]
pub unsafe fn chmod(file: *const i8, mode: u32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(305))(crate::word_of(file) as usize, crate::word_of(mode) as usize) as i32
}

#[inline(always)]
pub unsafe fn fchmod(fd: i32, mode: u32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(306))(crate::word_of(fd) as usize, crate::word_of(mode) as usize) as i32
}

#[inline(always)]
pub unsafe fn umask(mask: u32) -> u32 {
    code_in::<unsafe fn(usize) -> usize>(helper(307))(crate::word_of(mask) as usize) as u32
}

#[inline(always)]
pub unsafe fn opendir(name: *const i8) -> *mut DIR {
    crate::plain::transmute::<usize, *mut DIR>(code_in::<unsafe fn(usize) -> usize>(helper(308))(crate::word_of(name) as usize))
}

#[inline(always)]
pub unsafe fn readdir(dirp: *mut DIR) -> *mut dirent {
    crate::plain::transmute::<usize, *mut dirent>(code_in::<unsafe fn(usize) -> usize>(helper(309))(crate::word_of(dirp) as usize))
}

#[inline(always)]
pub unsafe fn closedir(dirp: *mut DIR) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(310))(crate::word_of(dirp) as usize) as i32
}

#[inline(always)]
pub unsafe fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize, usize, usize, usize, usize) -> usize>(helper(311))(crate::word_of(addr) as usize, crate::word_of(len) as usize, crate::word_of(prot) as usize, crate::word_of(flags) as usize, crate::word_of(fd) as usize, crate::word_of(offset) as usize))
}

#[inline(always)]
pub unsafe fn munmap(addr: *mut c_void, len: usize) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(312))(crate::word_of(addr) as usize, crate::word_of(len) as usize) as i32
}

#[inline(always)]
pub unsafe fn mprotect(addr: *mut c_void, len: usize, prot: i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(313))(crate::word_of(addr) as usize, crate::word_of(len) as usize, crate::word_of(prot) as usize) as i32
}

#[inline(always)]
pub unsafe fn madvise(addr: *mut c_void, len: usize, advice: i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(314))(crate::word_of(addr) as usize, crate::word_of(len) as usize, crate::word_of(advice) as usize) as i32
}

#[inline(always)]
pub unsafe fn msync(addr: *mut c_void, len: usize, flags: i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(315))(crate::word_of(addr) as usize, crate::word_of(len) as usize, crate::word_of(flags) as usize) as i32
}

#[inline(always)]
pub unsafe fn mlock(addr: *const c_void, len: usize) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(316))(crate::word_of(addr) as usize, crate::word_of(len) as usize) as i32
}

#[inline(always)]
pub unsafe fn munlock(addr: *const c_void, len: usize) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(317))(crate::word_of(addr) as usize, crate::word_of(len) as usize) as i32
}

#[inline(always)]
pub unsafe fn mincore(start: *mut c_void, len: usize, vec: *mut u8) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(318))(crate::word_of(start) as usize, crate::word_of(len) as usize, crate::word_of(vec) as usize) as i32
}

#[inline(always)]
pub unsafe fn memfd_create(name: *const i8, flags: u32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(319))(crate::word_of(name) as usize, crate::word_of(flags) as usize) as i32
}

#[inline(always)]
pub unsafe fn shm_open(name: *const i8, oflag: i32, mode: u32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(320))(crate::word_of(name) as usize, crate::word_of(oflag) as usize, crate::word_of(mode) as usize) as i32
}

#[inline(always)]
pub unsafe fn shm_unlink(name: *const i8) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(321))(crate::word_of(name) as usize) as i32
}

#[inline(always)]
pub unsafe fn pkey_alloc(flags: u32, access_rights: u32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(322))(crate::word_of(flags) as usize, crate::word_of(access_rights) as usize) as i32
}

#[inline(always)]
pub unsafe fn pkey_free(key: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(323))(crate::word_of(key) as usize) as i32
}

#[inline(always)]
pub unsafe fn pkey_set(key: i32, access_rights: u32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(324))(crate::word_of(key) as usize, crate::word_of(access_rights) as usize) as i32
}

#[inline(always)]
pub unsafe fn pkey_get(key: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(325))(crate::word_of(key) as usize) as i32
}

#[inline(always)]
pub unsafe fn pkey_mprotect(addr: *mut c_void, len: usize, prot: i32, pkey: i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(326))(crate::word_of(addr) as usize, crate::word_of(len) as usize, crate::word_of(prot) as usize, crate::word_of(pkey) as usize) as i32
}

#[inline(always)]
pub unsafe fn getrusage(who: u32, usage: *mut rusage) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(327))(crate::word_of(who) as usize, crate::word_of(usage) as usize) as i32
}

#[inline(always)]
pub unsafe fn getrlimit(resource: u32, rlimits: *mut rlimit) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(328))(crate::word_of(resource) as usize, crate::word_of(rlimits) as usize) as i32
}

#[inline(always)]
pub unsafe fn setrlimit(resource: u32, rlimits: *const rlimit) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(329))(crate::word_of(resource) as usize, crate::word_of(rlimits) as usize) as i32
}

#[inline(always)]
pub unsafe fn getpriority(which: u32, who: u32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(330))(crate::word_of(which) as usize, crate::word_of(who) as usize) as i32
}

#[inline(always)]
pub unsafe fn setpriority(which: u32, who: u32, prio: i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(331))(crate::word_of(which) as usize, crate::word_of(who) as usize, crate::word_of(prio) as usize) as i32
}

#[inline(always)]
pub unsafe fn wait(stat_loc: *mut i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(332))(crate::word_of(stat_loc) as usize) as i32
}

#[inline(always)]
pub unsafe fn waitpid(pid: i32, stat_loc: *mut i32, options: i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(333))(crate::word_of(pid) as usize, crate::word_of(stat_loc) as usize, crate::word_of(options) as usize) as i32
}

#[inline(always)]
pub unsafe fn waitid(idtype: u32, id: u32, infop: *mut siginfo_t, options: i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(334))(crate::word_of(idtype) as usize, crate::word_of(id) as usize, crate::word_of(infop) as usize, crate::word_of(options) as usize) as i32
}

#[inline(always)]
pub unsafe fn readv(fd: i32, iovec: *const iovec, count: i32) -> isize {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(335))(crate::word_of(fd) as usize, crate::word_of(iovec) as usize, crate::word_of(count) as usize) as isize
}

#[inline(always)]
pub unsafe fn writev(fd: i32, iovec: *const iovec, count: i32) -> isize {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(336))(crate::word_of(fd) as usize, crate::word_of(iovec) as usize, crate::word_of(count) as usize) as isize
}

#[inline(always)]
pub unsafe fn select(nfds: i32, readfds: *mut fd_set, writefds: *mut fd_set, exceptfds: *mut fd_set, timeout: *mut timeval) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize, usize) -> usize>(helper(337))(crate::word_of(nfds) as usize, crate::word_of(readfds) as usize, crate::word_of(writefds) as usize, crate::word_of(exceptfds) as usize, crate::word_of(timeout) as usize) as i32
}

#[inline(always)]
pub unsafe fn poll(fds: *mut pollfd, nfds: u64, timeout: i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(338))(crate::word_of(fds) as usize, crate::word_of(nfds) as usize, crate::word_of(timeout) as usize) as i32
}

#[inline(always)]
pub unsafe fn socket(domain: i32, r#type: i32, protocol: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(339))(crate::word_of(domain) as usize, crate::word_of(protocol) as usize) as i32
}

#[inline(always)]
pub unsafe fn socketpair(domain: i32, r#type: i32, protocol: i32, fds: *mut i32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(340))(crate::word_of(domain) as usize, crate::word_of(protocol) as usize, crate::word_of(fds) as usize) as i32
}

#[inline(always)]
pub unsafe fn connect(fd: i32, addr: *const sockaddr, len: u32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(341))(crate::word_of(fd) as usize, crate::word_of(addr) as usize, crate::word_of(len) as usize) as i32
}

#[inline(always)]
pub unsafe fn bind(fd: i32, addr: *const sockaddr, len: u32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(342))(crate::word_of(fd) as usize, crate::word_of(addr) as usize, crate::word_of(len) as usize) as i32
}

#[inline(always)]
pub unsafe fn listen(fd: i32, n: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(343))(crate::word_of(fd) as usize, crate::word_of(n) as usize) as i32
}

#[inline(always)]
pub unsafe fn accept(fd: i32, addr: *mut sockaddr, addr_len: *mut u32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(344))(crate::word_of(fd) as usize, crate::word_of(addr) as usize, crate::word_of(addr_len) as usize) as i32
}

#[inline(always)]
pub unsafe fn send(fd: i32, buf: *const c_void, n: usize, flags: i32) -> isize {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(345))(crate::word_of(fd) as usize, crate::word_of(buf) as usize, crate::word_of(n) as usize, crate::word_of(flags) as usize) as isize
}

#[inline(always)]
pub unsafe fn recv(fd: i32, buf: *mut c_void, n: usize, flags: i32) -> isize {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(346))(crate::word_of(fd) as usize, crate::word_of(buf) as usize, crate::word_of(n) as usize, crate::word_of(flags) as usize) as isize
}

#[inline(always)]
pub unsafe fn shutdown(fd: i32, how: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(347))(crate::word_of(fd) as usize, crate::word_of(how) as usize) as i32
}

#[inline(always)]
pub unsafe fn setsockopt(fd: i32, level: i32, optname: i32, optval: *const c_void, optlen: u32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize, usize) -> usize>(helper(348))(crate::word_of(fd) as usize, crate::word_of(level) as usize, crate::word_of(optname) as usize, crate::word_of(optval) as usize, crate::word_of(optlen) as usize) as i32
}

#[inline(always)]
pub unsafe fn getsockopt(fd: i32, level: i32, optname: i32, optval: *mut c_void, optlen: *mut u32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize, usize) -> usize>(helper(349))(crate::word_of(fd) as usize, crate::word_of(level) as usize, crate::word_of(optname) as usize, crate::word_of(optval) as usize, crate::word_of(optlen) as usize) as i32
}

#[inline(always)]
pub unsafe fn getsockname(fd: i32, addr: *mut sockaddr, len: *mut u32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(350))(crate::word_of(fd) as usize, crate::word_of(addr) as usize, crate::word_of(len) as usize) as i32
}

#[inline(always)]
pub unsafe fn uname(name: *mut utsname) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(351))(crate::word_of(name) as usize) as i32
}

#[inline(always)]
pub unsafe fn getauxval(r#type: u64) -> u64 {
    code_in::<unsafe fn(usize) -> usize>(helper(352))(crate::word_of(r#type) as usize) as u64
}

#[inline(always)]
pub unsafe fn sigaction(sig: i32, act: *const sigaction, oact: *mut sigaction) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(353))(crate::word_of(sig) as usize, crate::word_of(act) as usize, crate::word_of(oact) as usize) as i32
}

#[inline(always)]
pub unsafe fn signal(sig: i32, handler: usize) -> usize {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(354))(crate::word_of(sig) as usize, crate::word_of(handler) as usize) as usize
}

#[inline(always)]
pub unsafe fn raise(sig: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(355))(crate::word_of(sig) as usize) as i32
}

#[inline(always)]
pub unsafe fn kill(pid: i32, sig: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(356))(crate::word_of(pid) as usize, crate::word_of(sig) as usize) as i32
}

#[inline(always)]
pub unsafe fn sigemptyset(set: *mut sigset_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(357))(crate::word_of(set) as usize) as i32
}

#[inline(always)]
pub unsafe fn sigfillset(set: *mut sigset_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(358))(crate::word_of(set) as usize) as i32
}

#[inline(always)]
pub unsafe fn sigaddset(set: *mut sigset_t, signo: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(359))(crate::word_of(set) as usize, crate::word_of(signo) as usize) as i32
}

#[inline(always)]
pub unsafe fn sigdelset(set: *mut sigset_t, signo: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(360))(crate::word_of(set) as usize, crate::word_of(signo) as usize) as i32
}

#[inline(always)]
pub unsafe fn sigismember(set: *const sigset_t, signo: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(361))(crate::word_of(set) as usize, crate::word_of(signo) as usize) as i32
}

#[inline(always)]
pub unsafe fn sigprocmask(how: i32, set: *const sigset_t, oset: *mut sigset_t) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(362))(crate::word_of(how) as usize, crate::word_of(set) as usize, crate::word_of(oset) as usize) as i32
}

#[inline(always)]
pub unsafe fn sigpending(set: *mut sigset_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(363))(crate::word_of(set) as usize) as i32
}

#[inline(always)]
pub unsafe fn sigsuspend(set: *const sigset_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(364))(crate::word_of(set) as usize) as i32
}

#[inline(always)]
pub unsafe fn sigaltstack(ss: *const stack_t, oss: *mut stack_t) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(365))(crate::word_of(ss) as usize, crate::word_of(oss) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_sigmask(how: i32, newmask: *const sigset_t, oldmask: *mut sigset_t) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(366))(crate::word_of(how) as usize, crate::word_of(newmask) as usize, crate::word_of(oldmask) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_kill(threadid: usize, signo: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(367))(crate::word_of(threadid) as usize, crate::word_of(signo) as usize) as i32
}

#[inline(always)]
pub unsafe fn sched_yield() -> i32 {
    code_in::<unsafe fn() -> usize>(helper(368))() as i32
}

#[inline(always)]
pub unsafe fn sched_getaffinity(pid: i32, cpusetsize: usize, cpuset: *mut cpu_set_t) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(369))(crate::word_of(pid) as usize, crate::word_of(cpusetsize) as usize, crate::word_of(cpuset) as usize) as i32
}

#[inline(always)]
pub unsafe fn sched_setaffinity(pid: i32, cpusetsize: usize, cpuset: *const cpu_set_t) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(370))(crate::word_of(pid) as usize, crate::word_of(cpusetsize) as usize, crate::word_of(cpuset) as usize) as i32
}

#[inline(always)]
pub unsafe fn sched_getcpu() -> i32 {
    code_in::<unsafe fn() -> usize>(helper(371))() as i32
}

#[inline(always)]
pub unsafe fn sched_get_priority_min(algorithm: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(372))(crate::word_of(algorithm) as usize) as i32
}

#[inline(always)]
pub unsafe fn sched_get_priority_max(algorithm: i32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(373))(crate::word_of(algorithm) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_join(th: usize, thread_return: *mut *mut c_void) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(374))(crate::word_of(th) as usize, crate::word_of(thread_return) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_detach(th: usize) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(375))(crate::word_of(th) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_self() -> usize {
    code_in::<unsafe fn() -> usize>(helper(376))() as usize
}

#[inline(always)]
pub unsafe fn pthread_equal(thread1: usize, thread2: usize) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(377))(crate::word_of(thread1) as usize, crate::word_of(thread2) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_exit(retval: *mut c_void) -> ! {
    code_in::<unsafe fn(usize) -> usize>(helper(378))(crate::word_of(retval) as usize);
    crate::trap()
}

#[inline(always)]
pub unsafe fn pthread_attr_init(attr: *mut pthread_attr_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(379))(crate::word_of(attr) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_attr_destroy(attr: *mut pthread_attr_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(380))(crate::word_of(attr) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_attr_getstack(attr: *const pthread_attr_t, stackaddr: *mut *mut c_void, stacksize: *mut usize) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(381))(crate::word_of(attr) as usize, crate::word_of(stackaddr) as usize, crate::word_of(stacksize) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_attr_setstack(attr: *mut pthread_attr_t, stackaddr: *mut c_void, stacksize: usize) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(382))(crate::word_of(attr) as usize, crate::word_of(stackaddr) as usize, crate::word_of(stacksize) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_attr_getstacksize(attr: *const pthread_attr_t, stacksize: *mut usize) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(383))(crate::word_of(attr) as usize, crate::word_of(stacksize) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_attr_setstacksize(attr: *mut pthread_attr_t, stacksize: usize) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(384))(crate::word_of(attr) as usize, crate::word_of(stacksize) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_attr_getguardsize(attr: *const pthread_attr_t, guardsize: *mut usize) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(385))(crate::word_of(attr) as usize, crate::word_of(guardsize) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_attr_setguardsize(attr: *mut pthread_attr_t, guardsize: usize) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(386))(crate::word_of(attr) as usize, crate::word_of(guardsize) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_attr_setdetachstate(attr: *mut pthread_attr_t, detachstate: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(387))(crate::word_of(attr) as usize, crate::word_of(detachstate) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_getattr_np(th: usize, attr: *mut pthread_attr_t) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(388))(crate::word_of(th) as usize, crate::word_of(attr) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_mutex_init(mutex: *mut pthread_mutex_t, mutexattr: *const pthread_mutexattr_t) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(389))(crate::word_of(mutex) as usize, crate::word_of(mutexattr) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_mutex_destroy(mutex: *mut pthread_mutex_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(390))(crate::word_of(mutex) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_mutex_lock(mutex: *mut pthread_mutex_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(391))(crate::word_of(mutex) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_mutex_trylock(mutex: *mut pthread_mutex_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(392))(crate::word_of(mutex) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_mutex_unlock(mutex: *mut pthread_mutex_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(393))(crate::word_of(mutex) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_mutexattr_init(attr: *mut pthread_mutexattr_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(394))(crate::word_of(attr) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_mutexattr_destroy(attr: *mut pthread_mutexattr_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(395))(crate::word_of(attr) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_mutexattr_settype(attr: *mut pthread_mutexattr_t, kind: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(396))(crate::word_of(attr) as usize, crate::word_of(kind) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_cond_init(cond: *mut pthread_cond_t, cond_attr: *const pthread_condattr_t) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(397))(crate::word_of(cond) as usize, crate::word_of(cond_attr) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_cond_destroy(cond: *mut pthread_cond_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(398))(crate::word_of(cond) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_cond_signal(cond: *mut pthread_cond_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(399))(crate::word_of(cond) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_cond_broadcast(cond: *mut pthread_cond_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(400))(crate::word_of(cond) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_cond_wait(cond: *mut pthread_cond_t, mutex: *mut pthread_mutex_t) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(401))(crate::word_of(cond) as usize, crate::word_of(mutex) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_cond_timedwait(cond: *mut pthread_cond_t, mutex: *mut pthread_mutex_t, abstime: *const timespec) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(402))(crate::word_of(cond) as usize, crate::word_of(mutex) as usize, crate::word_of(abstime) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_condattr_init(attr: *mut pthread_condattr_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(403))(crate::word_of(attr) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_condattr_destroy(attr: *mut pthread_condattr_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(404))(crate::word_of(attr) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_condattr_setclock(attr: *mut pthread_condattr_t, clock_id: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(405))(crate::word_of(attr) as usize, crate::word_of(clock_id) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_rwlock_init(rwlock: *mut pthread_rwlock_t, attr: *const pthread_rwlockattr_t) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(406))(crate::word_of(rwlock) as usize, crate::word_of(attr) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_rwlock_destroy(rwlock: *mut pthread_rwlock_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(407))(crate::word_of(rwlock) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_rwlock_rdlock(rwlock: *mut pthread_rwlock_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(408))(crate::word_of(rwlock) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_rwlock_tryrdlock(rwlock: *mut pthread_rwlock_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(409))(crate::word_of(rwlock) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_rwlock_wrlock(rwlock: *mut pthread_rwlock_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(410))(crate::word_of(rwlock) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_rwlock_trywrlock(rwlock: *mut pthread_rwlock_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(411))(crate::word_of(rwlock) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_rwlock_unlock(rwlock: *mut pthread_rwlock_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(412))(crate::word_of(rwlock) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_key_create(key: *mut u32, destr_function: Option<unsafe extern "C" fn(*mut c_void)>) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(413))(crate::word_of(key) as usize, crate::word_of(destr_function) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_key_delete(key: u32) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(414))(crate::word_of(key) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_getspecific(key: u32) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize) -> usize>(helper(415))(crate::word_of(key) as usize))
}

#[inline(always)]
pub unsafe fn pthread_setspecific(key: u32, pointer: *const c_void) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(416))(crate::word_of(key) as usize, crate::word_of(pointer) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_once(once_control: *mut i32, init_routine: Option<unsafe extern "C" fn()>) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(417))(crate::word_of(once_control) as usize, crate::word_of(init_routine) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_atfork(prepare: Option<unsafe extern "C" fn()>, parent: Option<unsafe extern "C" fn()>, child: Option<unsafe extern "C" fn()>) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(418))(crate::word_of(prepare) as usize, crate::word_of(parent) as usize, crate::word_of(child) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_setname_np(target_thread: usize, name: *const i8) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(419))(crate::word_of(target_thread) as usize, crate::word_of(name) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_getname_np(target_thread: usize, buf: *mut i8, buflen: usize) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(420))(crate::word_of(target_thread) as usize, crate::word_of(buf) as usize, crate::word_of(buflen) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_getschedparam(target_thread: usize, policy: *mut i32, param: *mut sched_param) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(421))(crate::word_of(target_thread) as usize, crate::word_of(policy) as usize, crate::word_of(param) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_setschedparam(target_thread: usize, policy: i32, param: *const sched_param) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(422))(crate::word_of(target_thread) as usize, crate::word_of(policy) as usize, crate::word_of(param) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_setaffinity_np(th: usize, cpusetsize: usize, cpuset: *const cpu_set_t) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(423))(crate::word_of(th) as usize, crate::word_of(cpusetsize) as usize, crate::word_of(cpuset) as usize) as i32
}

#[inline(always)]
pub unsafe fn pthread_getaffinity_np(th: usize, cpusetsize: usize, cpuset: *mut cpu_set_t) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(424))(crate::word_of(th) as usize, crate::word_of(cpusetsize) as usize, crate::word_of(cpuset) as usize) as i32
}

#[inline(always)]
pub unsafe fn sem_init(sem: *mut sem_t, pshared: i32, value: u32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(425))(crate::word_of(sem) as usize, crate::word_of(pshared) as usize, crate::word_of(value) as usize) as i32
}

#[inline(always)]
pub unsafe fn sem_destroy(sem: *mut sem_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(426))(crate::word_of(sem) as usize) as i32
}

#[inline(always)]
pub unsafe fn sem_post(sem: *mut sem_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(427))(crate::word_of(sem) as usize) as i32
}

#[inline(always)]
pub unsafe fn sem_wait(sem: *mut sem_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(428))(crate::word_of(sem) as usize) as i32
}

#[inline(always)]
pub unsafe fn sem_trywait(sem: *mut sem_t) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(429))(crate::word_of(sem) as usize) as i32
}

#[inline(always)]
pub unsafe fn sem_timedwait(sem: *mut sem_t, abstime: *const timespec) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(430))(crate::word_of(sem) as usize, crate::word_of(abstime) as usize) as i32
}

#[inline(always)]
pub unsafe fn sem_getvalue(sem: *mut sem_t, sval: *mut i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(431))(crate::word_of(sem) as usize, crate::word_of(sval) as usize) as i32
}

#[inline(always)]
pub unsafe fn dlopen(file: *const i8, mode: i32) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize) -> usize>(helper(432))(crate::word_of(file) as usize, crate::word_of(mode) as usize))
}

#[inline(always)]
pub unsafe fn dlsym(handle: *mut c_void, name: *const i8) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize) -> usize>(helper(433))(crate::word_of(handle) as usize, crate::word_of(name) as usize))
}

#[inline(always)]
pub unsafe fn dladdr(address: *const c_void, info: *mut Dl_info) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(434))(crate::word_of(address) as usize, crate::word_of(info) as usize) as i32
}

#[inline(always)]
pub unsafe fn dlerror() -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn() -> usize>(helper(435))())
}

#[inline(always)]
pub unsafe fn dlclose(handle: *mut c_void) -> i32 {
    code_in::<unsafe fn(usize) -> usize>(helper(436))(crate::word_of(handle) as usize) as i32
}

#[inline(always)]
pub unsafe fn dl_iterate_phdr(callback: Option<unsafe extern "C" fn(*mut dl_phdr_info, usize, *mut c_void) -> i32>, data: *mut c_void) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(437))(crate::word_of(callback) as usize, crate::word_of(data) as usize) as i32
}

#[inline(always)]
pub unsafe fn backtrace(array: *mut *mut c_void, size: i32) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(438))(crate::word_of(array) as usize, crate::word_of(size) as usize) as i32
}

#[inline(always)]
pub unsafe fn backtrace_symbols(array: *const *mut c_void, size: i32) -> *mut *mut i8 {
    crate::plain::transmute::<usize, *mut *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(439))(crate::word_of(array) as usize, crate::word_of(size) as usize))
}

#[inline(always)]
pub unsafe fn backtrace_symbols_fd(array: *const *mut c_void, size: i32, fd: i32) {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(440))(crate::word_of(array) as usize, crate::word_of(size) as usize, crate::word_of(fd) as usize);
}

#[inline(always)]
pub unsafe fn setlocale(category: i32, locale: *const i8) -> *mut i8 {
    crate::plain::transmute::<usize, *mut i8>(code_in::<unsafe fn(usize, usize) -> usize>(helper(441))(crate::word_of(category) as usize, crate::word_of(locale) as usize))
}

#[inline(always)]
pub unsafe fn newlocale(category_mask: i32, locale: *const i8, base: locale_t) -> locale_t {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(442))(crate::word_of(category_mask) as usize, crate::word_of(locale) as usize, crate::word_of(base) as usize) as locale_t
}

#[inline(always)]
pub unsafe fn freelocale(dataset: locale_t) {
    code_in::<unsafe fn(usize) -> usize>(helper(443))(crate::word_of(dataset) as usize);
}

#[inline(always)]
pub unsafe fn uselocale(dataset: locale_t) -> locale_t {
    code_in::<unsafe fn(usize) -> usize>(helper(444))(crate::word_of(dataset) as usize) as locale_t
}

#[inline(always)]
pub unsafe fn open(path: *const i8, flags: i32, mode: u32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(445))(crate::word_of(path) as usize, crate::word_of(flags) as usize, crate::word_of(mode) as usize) as i32
}

#[inline(always)]
pub unsafe fn openat(folder: i32, path: *const i8, flags: i32, mode: u32) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(446))(crate::word_of(folder) as usize, crate::word_of(path) as usize, crate::word_of(flags) as usize, crate::word_of(mode) as usize) as i32
}

#[inline(always)]
pub unsafe fn fcntl(fd: i32, command: i32, argument: i64) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(447))(crate::word_of(fd) as usize, crate::word_of(command) as usize, crate::word_of(argument) as usize) as i32
}

#[inline(always)]
pub unsafe fn ioctl(fd: i32, request: u64, argument: *mut c_void) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(448))(crate::word_of(fd) as usize, crate::word_of(request) as usize, crate::word_of(argument) as usize) as i32
}

#[inline(always)]
pub unsafe fn prctl(option: i32, a: u64, b: u64, c: u64, d: u64) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize, usize) -> usize>(helper(449))(crate::word_of(option) as usize, crate::word_of(a) as usize, crate::word_of(b) as usize, crate::word_of(c) as usize, crate::word_of(d) as usize) as i32
}

#[inline(always)]
pub unsafe fn syscall(number: i64, a: i64, b: i64, c: i64, d: i64, e: i64, f: i64) -> i64 {
    code_in::<unsafe fn(usize, usize, usize, usize, usize, usize, usize) -> usize>(helper(450))(crate::word_of(number) as usize, crate::word_of(a) as usize, crate::word_of(b) as usize, crate::word_of(c) as usize, crate::word_of(d) as usize, crate::word_of(e) as usize, crate::word_of(f) as usize) as i64
}

#[inline(always)]
pub unsafe fn mremap(old_address: *mut c_void, old_size: usize, new_size: usize, flags: i32, new_address: *mut c_void) -> *mut c_void {
    crate::plain::transmute::<usize, *mut c_void>(code_in::<unsafe fn(usize, usize, usize, usize, usize) -> usize>(helper(451))(crate::word_of(old_address) as usize, crate::word_of(old_size) as usize, crate::word_of(new_size) as usize, crate::word_of(flags) as usize, crate::word_of(new_address) as usize))
}

#[inline(always)]
pub unsafe fn __cxa_atexit(run: unsafe extern "C" fn(*mut c_void), object: *mut c_void, library: *mut c_void) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(452))(crate::word_of(run) as usize, crate::word_of(object) as usize, crate::word_of(library) as usize) as i32
}

#[inline(always)]
pub unsafe fn __cxa_thread_atexit_impl(run: unsafe extern "C" fn(*mut c_void), object: *mut c_void, library: *mut c_void) -> i32 {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(453))(crate::word_of(run) as usize, crate::word_of(object) as usize, crate::word_of(library) as usize) as i32
}

#[inline(always)]
pub unsafe fn rt_stdin() -> *mut FILE {
    crate::plain::transmute::<usize, *mut FILE>(code_in::<unsafe fn() -> usize>(helper(454))())
}

#[inline(always)]
pub unsafe fn rt_stdout() -> *mut FILE {
    crate::plain::transmute::<usize, *mut FILE>(code_in::<unsafe fn() -> usize>(helper(455))())
}

#[inline(always)]
pub unsafe fn rt_stderr() -> *mut FILE {
    crate::plain::transmute::<usize, *mut FILE>(code_in::<unsafe fn() -> usize>(helper(456))())
}

#[inline(always)]
pub unsafe fn rt_environ() -> *mut *mut *mut i8 {
    crate::plain::transmute::<usize, *mut *mut *mut i8>(code_in::<unsafe fn() -> usize>(helper(457))())
}

#[inline(always)]
pub unsafe fn __errno_location() -> *mut i32 {
    crate::plain::transmute::<usize, *mut i32>(code_in::<unsafe fn() -> usize>(helper(458))())
}

#[inline(always)]
pub unsafe fn rt_atomic_load_16(p: *mut u8, result: *mut u8) {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(459))(crate::word_of(p) as usize, crate::word_of(result) as usize);
}

#[inline(always)]
pub unsafe fn rt_atomic_exchange_16(p: *mut u8, value: *const u8, old: *mut u8) {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(460))(crate::word_of(p) as usize, crate::word_of(value) as usize, crate::word_of(old) as usize);
}

#[inline(always)]
pub unsafe fn rt_atomic_compare_exchange_16(p: *mut u8, expected: *mut u8, desired: *const u8) -> bool {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(461))(crate::word_of(p) as usize, crate::word_of(expected) as usize, crate::word_of(desired) as usize) as u8 != 0
}

#[inline(always)]
pub unsafe fn rt_rdtsc() -> u64 {
    code_in::<unsafe fn() -> usize>(helper(462))() as u64
}

#[inline(always)]
pub unsafe fn rt_cpuid(leaf: u32, sub: u32, result: *mut u32) {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(463))(crate::word_of(leaf) as usize, crate::word_of(sub) as usize, crate::word_of(result) as usize);
}

#[inline(always)]
pub unsafe fn rt_xgetbv(register: u32) -> u64 {
    code_in::<unsafe fn(usize) -> usize>(helper(464))(crate::word_of(register) as usize) as u64
}

#[inline(always)]
pub unsafe fn rt_stack_pointer() -> usize {
    code_in::<unsafe fn() -> usize>(helper(465))() as usize
}

#[inline(always)]
pub unsafe fn rt_break() {
    code_in::<unsafe fn() -> usize>(helper(466))();
}

#[inline(always)]
pub unsafe fn rt_push_registers(a: *mut c_void, b: *mut c_void, f: usize) {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(467))(crate::word_of(a) as usize, crate::word_of(b) as usize, crate::word_of(f) as usize);
}

#[inline(always)]
pub unsafe fn rt_clobber_floats() {
    code_in::<unsafe fn() -> usize>(helper(468))();
}

#[inline(always)]
pub unsafe fn rt_set_jump(target: *mut c_void, save: i32, first: usize, data: *mut c_void) -> i32 {
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(469))(crate::word_of(target) as usize, crate::word_of(save) as usize, crate::word_of(first) as usize, crate::word_of(data) as usize) as i32
}

#[inline(always)]
pub unsafe fn rt_f80_from_f64(to: *mut f80, x: f64) {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(16))(crate::word_of(to) as usize, x.to_bits() as usize, *(helper(470) as *const usize));
}

#[inline(always)]
pub unsafe fn rt_f80_from_i64(to: *mut f80, x: i64) {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(471))(crate::word_of(to) as usize, crate::word_of(x) as usize);
}

#[inline(always)]
pub unsafe fn rt_f80_from_u64(to: *mut f80, x: u64) {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(472))(crate::word_of(to) as usize, crate::word_of(x) as usize);
}

#[inline(always)]
pub unsafe fn rt_f80_to_f64(x: *const f80) -> f64 {
    f64::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(14))(crate::word_of(x) as usize, *(helper(473) as *const usize)) as u64)
}

#[inline(always)]
pub unsafe fn rt_f80_to_f32(x: *const f80) -> f32 {
    f32::from_bits(code_in::<unsafe fn(usize, usize) -> usize>(helper(14))(crate::word_of(x) as usize, *(helper(474) as *const usize)) as u32)
}

#[inline(always)]
pub unsafe fn rt_f80_to_i64(x: *const f80) -> i64 {
    code_in::<unsafe fn(usize) -> usize>(helper(475))(crate::word_of(x) as usize) as i64
}

#[inline(always)]
pub unsafe fn rt_f80_to_u64(x: *const f80) -> u64 {
    code_in::<unsafe fn(usize) -> usize>(helper(476))(crate::word_of(x) as usize) as u64
}

#[inline(always)]
pub unsafe fn rt_f80_add(to: *mut f80, x: *const f80, y: *const f80) {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(477))(crate::word_of(to) as usize, crate::word_of(x) as usize, crate::word_of(y) as usize);
}

#[inline(always)]
pub unsafe fn rt_f80_sub(to: *mut f80, x: *const f80, y: *const f80) {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(478))(crate::word_of(to) as usize, crate::word_of(x) as usize, crate::word_of(y) as usize);
}

#[inline(always)]
pub unsafe fn rt_f80_mul(to: *mut f80, x: *const f80, y: *const f80) {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(479))(crate::word_of(to) as usize, crate::word_of(x) as usize, crate::word_of(y) as usize);
}

#[inline(always)]
pub unsafe fn rt_f80_div(to: *mut f80, x: *const f80, y: *const f80) {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(480))(crate::word_of(to) as usize, crate::word_of(x) as usize, crate::word_of(y) as usize);
}

#[inline(always)]
pub unsafe fn rt_f80_pow(to: *mut f80, x: *const f80, y: *const f80) {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(481))(crate::word_of(to) as usize, crate::word_of(x) as usize, crate::word_of(y) as usize);
}

#[inline(always)]
pub unsafe fn rt_f80_compare(x: *const f80, y: *const f80) -> i32 {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(482))(crate::word_of(x) as usize, crate::word_of(y) as usize) as i32
}
