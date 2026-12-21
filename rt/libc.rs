//! glibc's functions, constants and types by their own names, for code that is written by hand. cpp2rt writes imports for what it translates itself.
//!
//! What is a macro in C is a function here. A function with `...` has a fixed list of arguments here, or takes `Varargs` (`rt::printf`).
//! `pthread_create` is in `thread.rs`, since a thread that runs Rattle's code needs more than C's.

mod constants;
#[cfg_attr(feature = "swap", path = "libc/swapped.rs")]
mod functions;
// These win over the ones of the same names in `functions`.
#[cfg(feature = "interpret")]
pub use interpreted::{
    abort, abs, address_of_stderr, address_of_stdout, aligned_alloc, atexit, atoi, atol, bsearch, calloc, __cxa_atexit, __cxa_thread_atexit_impl,
    __errno_location, _exit, exit, fflush, fputc, fputs, free, fwrite, getenv, isalnum, isalpha, iscntrl, isdigit, isgraph, islower, isprint, ispunct,
    isspace, isupper, isxdigit, malloc, malloc_usable_size, memchr, memcmp, memcpy, memmove, memset, posix_memalign, putc, putchar, puts, qsort, realloc,
    rt_environ, rt_stderr, rt_stdin, rt_stdout, stpcpy, strcat, strchr, strcmp, strcpy, strcspn, strdup, strlen, strncat, strncmp, strncpy, strnlen, strrchr,
    strspn, strstr, strtol, strtoll, strtoul, strtoull, tolower, toupper, vfprintf, vprintf, vsnprintf, vsprintf, write,
};
#[cfg(feature = "interpret")]
mod interpreted;

pub use constants::*;
pub use functions::*;

use crate::{VaList, c_void};

/// A type that only libc looks into.
macro_rules! opaque {
    ($($name:ident: [$word:ty; $n:expr],)*) => { $(
        #[allow(non_camel_case_types)]
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct $name {
            _words: [$word; $n],
        }
    )* };
}
// All zeros is what PTHREAD_MUTEX_INITIALIZER, PTHREAD_COND_INITIALIZER and PTHREAD_RWLOCK_INITIALIZER say.
opaque! {
    FILE: [u8; 0],
    DIR: [u8; 0],
    pthread_attr_t: [u64; 7],
    pthread_mutex_t: [u64; 5],
    pthread_mutexattr_t: [i32; 1],
    pthread_cond_t: [u64; 6],
    pthread_condattr_t: [i32; 1],
    pthread_rwlock_t: [u64; 7],
    pthread_rwlockattr_t: [u64; 1],
    sem_t: [u64; 4],
    sigset_t: [u64; 16],
}

#[allow(non_camel_case_types)]
pub type pthread_t = usize;
#[allow(non_camel_case_types)]
pub type pthread_key_t = u32;
#[allow(non_camel_case_types)]
pub type pthread_once_t = i32;
#[allow(non_camel_case_types)]
pub type locale_t = *mut c_void;

macro_rules! structs {
    ($($(#[$about:meta])* $name:ident { $($field:ident: $type:ty,)* })*) => { $(
        $(#[$about])*
        #[allow(non_camel_case_types)]
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct $name {
            $(pub $field: $type,)*
        }
    )* };
}
structs! {
    timespec { tv_sec: i64, tv_nsec: i64, }
    timeval { tv_sec: i64, tv_usec: i64, }
    itimerval { it_interval: timeval, it_value: timeval, }
    tm {
        tm_sec: i32, tm_min: i32, tm_hour: i32, tm_mday: i32, tm_mon: i32, tm_year: i32, tm_wday: i32, tm_yday: i32, tm_isdst: i32,
        tm_gmtoff: i64, tm_zone: *const i8,
    }
    stat {
        st_dev: u64, st_ino: u64, st_nlink: u64, st_mode: u32, st_uid: u32, st_gid: u32, _pad: i32, st_rdev: u64, st_size: i64, st_blksize: i64, st_blocks: i64,
        st_atim: timespec, st_mtim: timespec, st_ctim: timespec, _reserved: [i64; 3],
    }
    dirent { d_ino: u64, d_off: i64, d_reclen: u16, d_type: u8, d_name: [i8; 256], }
    iovec { iov_base: *mut c_void, iov_len: usize, }
    pollfd { fd: i32, events: i16, revents: i16, }
    sockaddr { sa_family: u16, sa_data: [i8; 14], }
    utsname { sysname: [i8; 65], nodename: [i8; 65], release: [i8; 65], version: [i8; 65], machine: [i8; 65], domainname: [i8; 65], }
    rlimit { rlim_cur: u64, rlim_max: u64, }
    rusage {
        ru_utime: timeval, ru_stime: timeval, ru_maxrss: i64, ru_ixrss: i64, ru_idrss: i64, ru_isrss: i64, ru_minflt: i64, ru_majflt: i64, ru_nswap: i64,
        ru_inblock: i64, ru_oublock: i64, ru_msgsnd: i64, ru_msgrcv: i64, ru_nsignals: i64, ru_nvcsw: i64, ru_nivcsw: i64,
    }
    sched_param { sched_priority: i32, }
    fd_set { fds_bits: [i64; 16], }
    cpu_set_t { bits: [u64; 16], }
    stack_t { ss_sp: *mut c_void, ss_flags: i32, ss_size: usize, }
    /// `sa_sigaction` is the address of a function: `rt::c_callback(handler)`, `SIG_DFL` or `SIG_IGN`. It is `sa_handler` as well.
    sigaction { sa_sigaction: usize, sa_mask: sigset_t, sa_flags: i32, sa_restorer: usize, }
    /// `si_addr`, `si_pid` and the others are functions.
    siginfo_t { si_signo: i32, si_errno: i32, si_code: i32, _pad: i32, _fields: [u64; 14], }
    mcontext_t { gregs: [i64; 23], fpregs: *mut c_void, _reserved: [u64; 8], }
    ucontext_t { uc_flags: u64, uc_link: *mut ucontext_t, uc_stack: stack_t, uc_mcontext: mcontext_t, uc_sigmask: sigset_t, _fpregs: [u64; 64], _ssp: [u64; 4], }
    Dl_info { dli_fname: *const i8, dli_fbase: *mut c_void, dli_sname: *const i8, dli_saddr: *mut c_void, }
    dl_phdr_info {
        dlpi_addr: u64, dlpi_name: *const i8, dlpi_phdr: *const c_void, dlpi_phnum: u16, dlpi_adds: u64, dlpi_subs: u64, dlpi_tls_modid: usize, dlpi_tls_data: *mut c_void,
    }
}

impl siginfo_t {
    /// Where the access was that SIGSEGV or SIGBUS is about.
    #[inline(always)]
    pub unsafe fn si_addr(this: *const siginfo_t) -> *mut c_void {
        *(&raw const (*this)._fields).cast::<*mut c_void>()
    }
    /// Who sent the signal.
    #[inline(always)]
    pub unsafe fn si_pid(this: *const siginfo_t) -> i32 {
        *(&raw const (*this)._fields).cast::<i32>()
    }
    #[inline(always)]
    pub unsafe fn si_status(this: *const siginfo_t) -> i32 {
        *(&raw const (*this)._fields).cast::<i32>().add(2)
    }
}

pub const SIG_DFL: usize = 0;
pub const SIG_IGN: usize = 1;
pub const SIG_ERR: usize = usize::MAX;

/// What `mmap` returns if it can't.
pub const MAP_FAILED: *mut c_void = usize::MAX as *mut c_void;

pub const PTHREAD_CANCELED: *mut c_void = MAP_FAILED;

// Functions with `...`. rustc knows `open` and wants the dots.
#[allow(invalid_runtime_symbol_definitions)]
#[cfg(not(feature = "swap"))]
unsafe extern "C" {
    /// `mode` counts only for a file that is made.
    pub fn open(path: *const i8, flags: i32, mode: u32) -> i32;
    pub fn openat(folder: i32, path: *const i8, flags: i32, mode: u32) -> i32;
    /// `argument` is a number or an address.
    pub fn fcntl(fd: i32, command: i32, argument: i64) -> i32;
    pub fn ioctl(fd: i32, request: u64, argument: *mut c_void) -> i32;
    pub fn prctl(option: i32, a: u64, b: u64, c: u64, d: u64) -> i32;
    pub fn syscall(number: i64, a: i64, b: i64, c: i64, d: i64, e: i64, f: i64) -> i64;
    /// `new_address` counts only with `MREMAP_FIXED`.
    pub fn mremap(old_address: *mut c_void, old_size: usize, new_size: usize, flags: i32, new_address: *mut c_void) -> *mut c_void;
}

pub const FUTEX_WAIT_PRIVATE: i32 = 128;
pub const FUTEX_WAKE_PRIVATE: i32 = 129;

/// Waits while `*word` is `value`, or wakes `value` threads that wait for it. Linux has it as a system call only.
#[inline]
pub unsafe fn futex(word: *mut u32, operation: i32, value: u32) -> i64 {
    syscall(SYS_futex, word as usize as i64, operation as i64, value as i64, 0, 0, 0)
}

#[cfg(not(any(feature = "swap", feature = "interpret")))]
unsafe extern "C" {
    pub fn __cxa_atexit(run: unsafe extern "C" fn(*mut c_void), object: *mut c_void, library: *mut c_void) -> i32;
    /// Runs a destructor when the thread ends.
    pub fn __cxa_thread_atexit_impl(run: unsafe extern "C" fn(*mut c_void), object: *mut c_void, library: *mut c_void) -> i32;
    fn rt_stdin() -> *mut FILE;
    fn rt_stdout() -> *mut FILE;
    fn rt_stderr() -> *mut FILE;
    fn rt_environ() -> *mut *mut *mut i8;
    fn rt_program_invocation_name() -> *const i8;
    fn __errno_location() -> *mut i32;
}

// libc's variables. Rattle can't import one, so each is a function here.

#[inline(always)]
pub fn stdin() -> *mut FILE {
    unsafe { rt_stdin() }
}

#[inline(always)]
pub fn stdout() -> *mut FILE {
    unsafe { rt_stdout() }
}

#[inline(always)]
pub fn stderr() -> *mut FILE {
    unsafe { rt_stderr() }
}

/// The address of `environ`.
#[inline(always)]
pub fn environ() -> *mut *mut *mut i8 {
    unsafe { rt_environ() }
}

/// How the program was called.
#[inline(always)]
pub fn program_invocation_name() -> *const i8 {
    #[cfg(any(feature = "swap", feature = "interpret"))]
    return c"".as_ptr();
    #[cfg(not(any(feature = "swap", feature = "interpret")))]
    unsafe { rt_program_invocation_name() }
}

/// The address of `errno`.
#[inline(always)]
pub fn errno() -> *mut i32 {
    unsafe { __errno_location() }
}

// C's macros.

macro_rules! mode_tests {
    ($($name:ident $kind:ident)*) => { $(
        #[allow(non_snake_case)]
        #[inline(always)]
        pub const fn $name(mode: u32) -> bool {
            mode & S_IFMT == $kind
        }
    )* };
}
mode_tests! { S_ISREG S_IFREG  S_ISDIR S_IFDIR  S_ISLNK S_IFLNK  S_ISFIFO S_IFIFO  S_ISCHR S_IFCHR  S_ISSOCK S_IFSOCK }

/// Whether a process ended by itself. Its result is `WEXITSTATUS(status)` then.
#[allow(non_snake_case)]
#[inline(always)]
pub const fn WIFEXITED(status: i32) -> bool {
    status & 0x7f == 0
}

#[allow(non_snake_case)]
#[inline(always)]
pub const fn WEXITSTATUS(status: i32) -> i32 {
    status >> 8 & 0xff
}

/// Whether a signal ended the process, which is `WTERMSIG(status)` then.
#[allow(non_snake_case)]
#[inline(always)]
pub const fn WIFSIGNALED(status: i32) -> bool {
    status & 0x7f != 0 && status & 0x7f != 0x7f
}

#[allow(non_snake_case)]
#[inline(always)]
pub const fn WTERMSIG(status: i32) -> i32 {
    status & 0x7f
}

#[allow(non_snake_case)]
#[inline]
pub unsafe fn CPU_ZERO(set: *mut cpu_set_t) {
    *set = cpu_set_t { bits: [0; 16] };
}

#[allow(non_snake_case)]
#[inline]
pub unsafe fn CPU_SET(cpu: usize, set: *mut cpu_set_t) {
    let word = (&raw mut (*set).bits).cast::<u64>().add(cpu >> 6 & 15);
    *word |= 1u64.wrapping_shl(cpu as u32);
}

#[allow(non_snake_case)]
#[inline]
pub unsafe fn CPU_COUNT(set: *const cpu_set_t) -> i32 {
    let mut n = 0u32;
    let mut i = 0usize;
    while i < 16 {
        n = n.wrapping_add((*(&raw const (*set).bits).cast::<u64>().add(i)).count_ones());
        i = i.wrapping_add(1);
    }
    n as i32
}
