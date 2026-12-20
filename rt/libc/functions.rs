//! libc's functions with C's types.
// Written by tools/gen_libc.py from glibc's headers.

use super::*;

// stdio.h
unsafe extern "C" {
    pub fn fopen(filename: *const i8, modes: *const i8) -> *mut FILE;
    pub fn fdopen(fd: i32, modes: *const i8) -> *mut FILE;
    pub fn freopen(filename: *const i8, modes: *const i8, stream: *mut FILE) -> *mut FILE;
    pub fn fclose(stream: *mut FILE) -> i32;
    pub fn fread(ptr: *mut c_void, size: usize, n: usize, stream: *mut FILE) -> usize;
    pub fn fwrite(ptr: *const c_void, size: usize, n: usize, s: *mut FILE) -> usize;
    pub fn fflush(stream: *mut FILE) -> i32;
    pub fn fseek(stream: *mut FILE, off: i64, whence: i32) -> i32;
    pub fn fseeko(stream: *mut FILE, off: i64, whence: i32) -> i32;
    pub fn ftell(stream: *mut FILE) -> i64;
    pub fn ftello(stream: *mut FILE) -> i64;
    pub fn rewind(stream: *mut FILE);
    pub fn fgets(s: *mut i8, n: i32, stream: *mut FILE) -> *mut i8;
    pub fn fgetc(stream: *mut FILE) -> i32;
    pub fn getc(stream: *mut FILE) -> i32;
    pub fn fputs(s: *const i8, stream: *mut FILE) -> i32;
    pub fn fputc(c: i32, stream: *mut FILE) -> i32;
    pub fn putc(c: i32, stream: *mut FILE) -> i32;
    pub fn puts(s: *const i8) -> i32;
    pub fn putchar(c: i32) -> i32;
    pub fn getchar() -> i32;
    pub fn ungetc(c: i32, stream: *mut FILE) -> i32;
    pub fn feof(stream: *mut FILE) -> i32;
    pub fn ferror(stream: *mut FILE) -> i32;
    pub fn clearerr(stream: *mut FILE);
    pub fn fileno(stream: *mut FILE) -> i32;
    pub fn setvbuf(stream: *mut FILE, buf: *mut i8, modes: i32, n: usize) -> i32;
    pub fn setbuf(stream: *mut FILE, buf: *mut i8);
    pub fn perror(s: *const i8);
    pub fn remove(filename: *const i8) -> i32;
    pub fn rename(old: *const i8, new: *const i8) -> i32;
    pub fn tmpfile() -> *mut FILE;
    pub fn getline(lineptr: *mut *mut i8, n: *mut usize, stream: *mut FILE) -> isize;
    pub fn popen(command: *const i8, modes: *const i8) -> *mut FILE;
    pub fn pclose(stream: *mut FILE) -> i32;
    pub fn vprintf(format: *const i8, arg: *mut VaList) -> i32;
    pub fn vfprintf(s: *mut FILE, format: *const i8, arg: *mut VaList) -> i32;
    pub fn vsprintf(s: *mut i8, format: *const i8, arg: *mut VaList) -> i32;
    pub fn vsnprintf(s: *mut i8, maxlen: usize, format: *const i8, arg: *mut VaList) -> i32;
    pub fn vasprintf(ptr: *mut *mut i8, f: *const i8, arg: *mut VaList) -> i32;
    pub fn vscanf(format: *const i8, arg: *mut VaList) -> i32;
    pub fn vfscanf(s: *mut FILE, format: *const i8, arg: *mut VaList) -> i32;
    pub fn vsscanf(s: *const i8, format: *const i8, arg: *mut VaList) -> i32;
}

// stdlib.h
unsafe extern "C" {
    pub fn malloc(size: usize) -> *mut c_void;
    pub fn calloc(nmemb: usize, size: usize) -> *mut c_void;
    pub fn realloc(ptr: *mut c_void, size: usize) -> *mut c_void;
    pub fn free(ptr: *mut c_void);
    pub fn posix_memalign(memptr: *mut *mut c_void, alignment: usize, size: usize) -> i32;
    pub fn aligned_alloc(alignment: usize, size: usize) -> *mut c_void;
    pub fn malloc_usable_size(ptr: *mut c_void) -> usize;
    pub fn abort() -> !;
    pub fn exit(status: i32) -> !;
    pub fn atexit(func: Option<unsafe extern "C" fn()>) -> i32;
    pub fn getenv(name: *const i8) -> *mut i8;
    pub fn setenv(name: *const i8, value: *const i8, replace: i32) -> i32;
    pub fn unsetenv(name: *const i8) -> i32;
    pub fn atoi(nptr: *const i8) -> i32;
    pub fn atol(nptr: *const i8) -> i64;
    pub fn atof(nptr: *const i8) -> f64;
    pub fn strtod(nptr: *const i8, endptr: *mut *mut i8) -> f64;
    pub fn strtof(nptr: *const i8, endptr: *mut *mut i8) -> f32;
    pub fn strtol(nptr: *const i8, endptr: *mut *mut i8, base: i32) -> i64;
    pub fn strtoul(nptr: *const i8, endptr: *mut *mut i8, base: i32) -> u64;
    pub fn strtoll(nptr: *const i8, endptr: *mut *mut i8, base: i32) -> i64;
    pub fn strtoull(nptr: *const i8, endptr: *mut *mut i8, base: i32) -> u64;
    pub fn qsort(base: *mut c_void, nmemb: usize, size: usize, compar: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> i32>);
    pub fn bsearch(key: *const c_void, base: *const c_void, nmemb: usize, size: usize, compar: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> i32>) -> *mut c_void;
    pub fn rand() -> i32;
    pub fn srand(seed: u32);
    pub fn random() -> i64;
    pub fn srandom(seed: u32);
    pub fn system(command: *const i8) -> i32;
    pub fn mkstemp(template: *mut i8) -> i32;
    pub fn mkdtemp(template: *mut i8) -> *mut i8;
    pub fn realpath(name: *const i8, resolved: *mut i8) -> *mut i8;
}

// string.h
unsafe extern "C" {
    pub fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memmove(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memset(s: *mut c_void, c: i32, n: usize) -> *mut c_void;
    pub fn memcmp(s1: *const c_void, s2: *const c_void, n: usize) -> i32;
    pub fn memchr(s: *const c_void, c: i32, n: usize) -> *mut c_void;
    pub fn memrchr(s: *const c_void, c: i32, n: usize) -> *mut c_void;
    pub fn memmem(haystack: *const c_void, haystacklen: usize, needle: *const c_void, needlelen: usize) -> *mut c_void;
    pub fn strlen(s: *const i8) -> usize;
    pub fn strnlen(string: *const i8, maxlen: usize) -> usize;
    pub fn strcpy(dest: *mut i8, src: *const i8) -> *mut i8;
    pub fn strncpy(dest: *mut i8, src: *const i8, n: usize) -> *mut i8;
    pub fn stpcpy(dest: *mut i8, src: *const i8) -> *mut i8;
    pub fn strcat(dest: *mut i8, src: *const i8) -> *mut i8;
    pub fn strncat(dest: *mut i8, src: *const i8, n: usize) -> *mut i8;
    pub fn strcmp(s1: *const i8, s2: *const i8) -> i32;
    pub fn strncmp(s1: *const i8, s2: *const i8, n: usize) -> i32;
    pub fn strchr(s: *const i8, c: i32) -> *mut i8;
    pub fn strrchr(s: *const i8, c: i32) -> *mut i8;
    pub fn strstr(haystack: *const i8, needle: *const i8) -> *mut i8;
    pub fn strspn(s: *const i8, accept: *const i8) -> usize;
    pub fn strcspn(s: *const i8, reject: *const i8) -> usize;
    pub fn strpbrk(s: *const i8, accept: *const i8) -> *mut i8;
    pub fn strtok(s: *mut i8, delim: *const i8) -> *mut i8;
    pub fn strtok_r(s: *mut i8, delim: *const i8, save_ptr: *mut *mut i8) -> *mut i8;
    pub fn strdup(s: *const i8) -> *mut i8;
    pub fn strndup(string: *const i8, n: usize) -> *mut i8;
    pub fn strerror(errnum: i32) -> *mut i8;
    pub fn strerror_r(errnum: i32, buf: *mut i8, buflen: usize) -> *mut i8;
    pub fn strsignal(sig: i32) -> *mut i8;
    pub fn strcoll(s1: *const i8, s2: *const i8) -> i32;
}

// strings.h
unsafe extern "C" {
    pub fn bcmp(s1: *const c_void, s2: *const c_void, n: usize) -> i32;
    pub fn strcasecmp(s1: *const i8, s2: *const i8) -> i32;
    pub fn strncasecmp(s1: *const i8, s2: *const i8, n: usize) -> i32;
}

// ctype.h
unsafe extern "C" {
    pub fn isalpha(a0: i32) -> i32;
    pub fn isdigit(a0: i32) -> i32;
    pub fn isalnum(a0: i32) -> i32;
    pub fn isspace(a0: i32) -> i32;
    pub fn isupper(a0: i32) -> i32;
    pub fn islower(a0: i32) -> i32;
    pub fn isprint(a0: i32) -> i32;
    pub fn isxdigit(a0: i32) -> i32;
    pub fn ispunct(a0: i32) -> i32;
    pub fn iscntrl(a0: i32) -> i32;
    pub fn isgraph(a0: i32) -> i32;
    pub fn isblank(a0: i32) -> i32;
    pub fn toupper(c: i32) -> i32;
    pub fn tolower(c: i32) -> i32;
}

// math.h
unsafe extern "C" {
    pub fn sin(x: f64) -> f64;
    pub fn cos(x: f64) -> f64;
    pub fn tan(x: f64) -> f64;
    pub fn asin(x: f64) -> f64;
    pub fn acos(x: f64) -> f64;
    pub fn atan(x: f64) -> f64;
    pub fn atan2(y: f64, x: f64) -> f64;
    pub fn sinh(x: f64) -> f64;
    pub fn cosh(x: f64) -> f64;
    pub fn tanh(x: f64) -> f64;
    pub fn asinh(x: f64) -> f64;
    pub fn acosh(x: f64) -> f64;
    pub fn atanh(x: f64) -> f64;
    pub fn exp(x: f64) -> f64;
    pub fn exp2(x: f64) -> f64;
    pub fn expm1(x: f64) -> f64;
    pub fn log(x: f64) -> f64;
    pub fn log2(x: f64) -> f64;
    pub fn log10(x: f64) -> f64;
    pub fn log1p(x: f64) -> f64;
    pub fn pow(x: f64, y: f64) -> f64;
    pub fn sqrt(x: f64) -> f64;
    pub fn cbrt(x: f64) -> f64;
    pub fn hypot(x: f64, y: f64) -> f64;
    pub fn fmod(x: f64, y: f64) -> f64;
    pub fn remainder(x: f64, y: f64) -> f64;
    pub fn floor(x: f64) -> f64;
    pub fn ceil(x: f64) -> f64;
    pub fn trunc(x: f64) -> f64;
    pub fn round(x: f64) -> f64;
    pub fn rint(x: f64) -> f64;
    pub fn nearbyint(x: f64) -> f64;
    pub fn lround(x: f64) -> i64;
    pub fn llround(x: f64) -> i64;
    pub fn lrint(x: f64) -> i64;
    pub fn llrint(x: f64) -> i64;
    pub fn modf(x: f64, iptr: *mut f64) -> f64;
    pub fn frexp(x: f64, exponent: *mut i32) -> f64;
    pub fn ldexp(x: f64, exponent: i32) -> f64;
    pub fn scalbn(x: f64, n: i32) -> f64;
    pub fn nextafter(x: f64, y: f64) -> f64;
    pub fn copysign(x: f64, y: f64) -> f64;
    pub fn fabs(x: f64) -> f64;
    pub fn fma(x: f64, y: f64, z: f64) -> f64;
    pub fn fmin(x: f64, y: f64) -> f64;
    pub fn fmax(x: f64, y: f64) -> f64;
    pub fn sincos(x: f64, sinx: *mut f64, cosx: *mut f64);
    pub fn sinf(x: f32) -> f32;
    pub fn cosf(x: f32) -> f32;
    pub fn tanf(x: f32) -> f32;
    pub fn asinf(x: f32) -> f32;
    pub fn acosf(x: f32) -> f32;
    pub fn atanf(x: f32) -> f32;
    pub fn atan2f(y: f32, x: f32) -> f32;
    pub fn sinhf(x: f32) -> f32;
    pub fn coshf(x: f32) -> f32;
    pub fn tanhf(x: f32) -> f32;
    pub fn expf(x: f32) -> f32;
    pub fn exp2f(x: f32) -> f32;
    pub fn expm1f(x: f32) -> f32;
    pub fn logf(x: f32) -> f32;
    pub fn log2f(x: f32) -> f32;
    pub fn log10f(x: f32) -> f32;
    pub fn log1pf(x: f32) -> f32;
    pub fn powf(x: f32, y: f32) -> f32;
    pub fn sqrtf(x: f32) -> f32;
    pub fn cbrtf(x: f32) -> f32;
    pub fn hypotf(x: f32, y: f32) -> f32;
    pub fn fmodf(x: f32, y: f32) -> f32;
    pub fn floorf(x: f32) -> f32;
    pub fn ceilf(x: f32) -> f32;
    pub fn truncf(x: f32) -> f32;
    pub fn roundf(x: f32) -> f32;
    pub fn rintf(x: f32) -> f32;
    pub fn nearbyintf(x: f32) -> f32;
    pub fn lroundf(x: f32) -> i64;
    pub fn modff(x: f32, iptr: *mut f32) -> f32;
    pub fn frexpf(x: f32, exponent: *mut i32) -> f32;
    pub fn ldexpf(x: f32, exponent: i32) -> f32;
    pub fn nextafterf(x: f32, y: f32) -> f32;
    pub fn copysignf(x: f32, y: f32) -> f32;
    pub fn fabsf(x: f32) -> f32;
    pub fn fmaf(x: f32, y: f32, z: f32) -> f32;
}

// fenv.h
unsafe extern "C" {
    pub fn fegetround() -> i32;
    pub fn fesetround(rounding_direction: i32) -> i32;
}

// time.h
unsafe extern "C" {
    pub fn time(timer: *mut i64) -> i64;
    pub fn clock() -> i64;
    pub fn clock_gettime(clock_id: i32, tp: *mut timespec) -> i32;
    pub fn clock_getres(clock_id: i32, res: *mut timespec) -> i32;
    pub fn clock_nanosleep(clock_id: i32, flags: i32, req: *const timespec, rem: *mut timespec) -> i32;
    pub fn nanosleep(requested_time: *const timespec, remaining: *mut timespec) -> i32;
    pub fn localtime(timer: *const i64) -> *mut tm;
    pub fn localtime_r(timer: *const i64, tp: *mut tm) -> *mut tm;
    pub fn gmtime(timer: *const i64) -> *mut tm;
    pub fn gmtime_r(timer: *const i64, tp: *mut tm) -> *mut tm;
    pub fn mktime(tp: *mut tm) -> i64;
    pub fn timegm(tp: *mut tm) -> i64;
    pub fn difftime(time1: i64, time0: i64) -> f64;
    pub fn strftime(s: *mut i8, maxsize: usize, format: *const i8, tp: *const tm) -> usize;
    pub fn asctime_r(tp: *const tm, buf: *mut i8) -> *mut i8;
    pub fn ctime_r(timer: *const i64, buf: *mut i8) -> *mut i8;
    pub fn tzset();
}

// sys/time.h
unsafe extern "C" {
    pub fn gettimeofday(tv: *mut timeval, tz: *mut c_void) -> i32;
    pub fn setitimer(which: u32, new: *const itimerval, old: *mut itimerval) -> i32;
}

// unistd.h
unsafe extern "C" {
    pub fn read(fd: i32, buf: *mut c_void, nbytes: usize) -> isize;
    pub fn write(fd: i32, buf: *const c_void, n: usize) -> isize;
    pub fn pread(fd: i32, buf: *mut c_void, nbytes: usize, offset: i64) -> isize;
    pub fn pwrite(fd: i32, buf: *const c_void, n: usize, offset: i64) -> isize;
    pub fn close(fd: i32) -> i32;
    pub fn lseek(fd: i32, offset: i64, whence: i32) -> i64;
    pub fn dup(fd: i32) -> i32;
    pub fn dup2(fd: i32, fd2: i32) -> i32;
    pub fn pipe(pipedes: *mut i32) -> i32;
    pub fn pipe2(pipedes: *mut i32, flags: i32) -> i32;
    pub fn getpid() -> i32;
    pub fn getppid() -> i32;
    pub fn gettid() -> i32;
    pub fn getuid() -> u32;
    pub fn geteuid() -> u32;
    pub fn isatty(fd: i32) -> i32;
    pub fn sysconf(name: i32) -> i64;
    pub fn getpagesize() -> i32;
    pub fn usleep(useconds: u32) -> i32;
    pub fn sleep(seconds: u32) -> u32;
    pub fn unlink(name: *const i8) -> i32;
    pub fn rmdir(path: *const i8) -> i32;
    pub fn readlink(path: *const i8, buf: *mut i8, len: usize) -> isize;
    pub fn symlink(from: *const i8, to: *const i8) -> i32;
    pub fn link(from: *const i8, to: *const i8) -> i32;
    pub fn access(name: *const i8, r#type: i32) -> i32;
    pub fn getcwd(buf: *mut i8, size: usize) -> *mut i8;
    pub fn chdir(path: *const i8) -> i32;
    pub fn fork() -> i32;
    pub fn execv(path: *const i8, argv: *const *mut i8) -> i32;
    pub fn execvp(file: *const i8, argv: *const *mut i8) -> i32;
    pub fn execve(path: *const i8, argv: *const *mut i8, envp: *const *mut i8) -> i32;
    pub fn _exit(status: i32) -> !;
    pub fn ftruncate(fd: i32, length: i64) -> i32;
    pub fn truncate(file: *const i8, length: i64) -> i32;
    pub fn fsync(fd: i32) -> i32;
    pub fn alarm(seconds: u32) -> u32;
    pub fn pause() -> i32;
    pub fn gethostname(name: *mut i8, len: usize) -> i32;
}

// fcntl.h
unsafe extern "C" {
    pub fn creat(file: *const i8, mode: u32) -> i32;
    pub fn posix_fallocate(fd: i32, offset: i64, len: i64) -> i32;
    pub fn fallocate(fd: i32, mode: i32, offset: i64, len: i64) -> i32;
    pub fn posix_fadvise(fd: i32, offset: i64, len: i64, advise: i32) -> i32;
}

// sys/stat.h
unsafe extern "C" {
    pub fn stat(file: *const i8, buf: *mut stat) -> i32;
    pub fn fstat(fd: i32, buf: *mut stat) -> i32;
    pub fn lstat(file: *const i8, buf: *mut stat) -> i32;
    pub fn mkdir(path: *const i8, mode: u32) -> i32;
    pub fn chmod(file: *const i8, mode: u32) -> i32;
    pub fn fchmod(fd: i32, mode: u32) -> i32;
    pub fn umask(mask: u32) -> u32;
}

// dirent.h
unsafe extern "C" {
    pub fn opendir(name: *const i8) -> *mut DIR;
    pub fn readdir(dirp: *mut DIR) -> *mut dirent;
    pub fn closedir(dirp: *mut DIR) -> i32;
}

// sys/mman.h
unsafe extern "C" {
    pub fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut c_void;
    pub fn munmap(addr: *mut c_void, len: usize) -> i32;
    pub fn mprotect(addr: *mut c_void, len: usize, prot: i32) -> i32;
    pub fn madvise(addr: *mut c_void, len: usize, advice: i32) -> i32;
    pub fn msync(addr: *mut c_void, len: usize, flags: i32) -> i32;
    pub fn mlock(addr: *const c_void, len: usize) -> i32;
    pub fn munlock(addr: *const c_void, len: usize) -> i32;
    pub fn mincore(start: *mut c_void, len: usize, vec: *mut u8) -> i32;
    pub fn memfd_create(name: *const i8, flags: u32) -> i32;
    pub fn shm_open(name: *const i8, oflag: i32, mode: u32) -> i32;
    pub fn shm_unlink(name: *const i8) -> i32;
    pub fn pkey_alloc(flags: u32, access_rights: u32) -> i32;
    pub fn pkey_free(key: i32) -> i32;
    pub fn pkey_set(key: i32, access_rights: u32) -> i32;
    pub fn pkey_get(key: i32) -> i32;
    pub fn pkey_mprotect(addr: *mut c_void, len: usize, prot: i32, pkey: i32) -> i32;
}

// sys/resource.h
unsafe extern "C" {
    pub fn getrusage(who: u32, usage: *mut rusage) -> i32;
    pub fn getrlimit(resource: u32, rlimits: *mut rlimit) -> i32;
    pub fn setrlimit(resource: u32, rlimits: *const rlimit) -> i32;
    pub fn getpriority(which: u32, who: u32) -> i32;
    pub fn setpriority(which: u32, who: u32, prio: i32) -> i32;
}

// sys/wait.h
unsafe extern "C" {
    pub fn wait(stat_loc: *mut i32) -> i32;
    pub fn waitpid(pid: i32, stat_loc: *mut i32, options: i32) -> i32;
    pub fn waitid(idtype: u32, id: u32, infop: *mut siginfo_t, options: i32) -> i32;
}

// sys/uio.h
unsafe extern "C" {
    pub fn readv(fd: i32, iovec: *const iovec, count: i32) -> isize;
    pub fn writev(fd: i32, iovec: *const iovec, count: i32) -> isize;
}

// sys/select.h
unsafe extern "C" {
    pub fn select(nfds: i32, readfds: *mut fd_set, writefds: *mut fd_set, exceptfds: *mut fd_set, timeout: *mut timeval) -> i32;
}

// poll.h
unsafe extern "C" {
    pub fn poll(fds: *mut pollfd, nfds: u64, timeout: i32) -> i32;
}

// sys/socket.h
unsafe extern "C" {
    pub fn socket(domain: i32, r#type: i32, protocol: i32) -> i32;
    pub fn socketpair(domain: i32, r#type: i32, protocol: i32, fds: *mut i32) -> i32;
    pub fn connect(fd: i32, addr: *const sockaddr, len: u32) -> i32;
    pub fn bind(fd: i32, addr: *const sockaddr, len: u32) -> i32;
    pub fn listen(fd: i32, n: i32) -> i32;
    pub fn accept(fd: i32, addr: *mut sockaddr, addr_len: *mut u32) -> i32;
    pub fn send(fd: i32, buf: *const c_void, n: usize, flags: i32) -> isize;
    pub fn recv(fd: i32, buf: *mut c_void, n: usize, flags: i32) -> isize;
    pub fn shutdown(fd: i32, how: i32) -> i32;
    pub fn setsockopt(fd: i32, level: i32, optname: i32, optval: *const c_void, optlen: u32) -> i32;
    pub fn getsockopt(fd: i32, level: i32, optname: i32, optval: *mut c_void, optlen: *mut u32) -> i32;
    pub fn getsockname(fd: i32, addr: *mut sockaddr, len: *mut u32) -> i32;
}

// sys/utsname.h
unsafe extern "C" {
    pub fn uname(name: *mut utsname) -> i32;
}

// sys/auxv.h
unsafe extern "C" {
    pub fn getauxval(r#type: u64) -> u64;
}

// signal.h
unsafe extern "C" {
    pub fn sigaction(sig: i32, act: *const sigaction, oact: *mut sigaction) -> i32;
    pub fn signal(sig: i32, handler: usize) -> usize;
    pub fn raise(sig: i32) -> i32;
    pub fn kill(pid: i32, sig: i32) -> i32;
    pub fn sigemptyset(set: *mut sigset_t) -> i32;
    pub fn sigfillset(set: *mut sigset_t) -> i32;
    pub fn sigaddset(set: *mut sigset_t, signo: i32) -> i32;
    pub fn sigdelset(set: *mut sigset_t, signo: i32) -> i32;
    pub fn sigismember(set: *const sigset_t, signo: i32) -> i32;
    pub fn sigprocmask(how: i32, set: *const sigset_t, oset: *mut sigset_t) -> i32;
    pub fn sigpending(set: *mut sigset_t) -> i32;
    pub fn sigsuspend(set: *const sigset_t) -> i32;
    pub fn sigaltstack(ss: *const stack_t, oss: *mut stack_t) -> i32;
    pub fn pthread_sigmask(how: i32, newmask: *const sigset_t, oldmask: *mut sigset_t) -> i32;
    pub fn pthread_kill(threadid: usize, signo: i32) -> i32;
}

// sched.h
unsafe extern "C" {
    pub fn sched_yield() -> i32;
    pub fn sched_getaffinity(pid: i32, cpusetsize: usize, cpuset: *mut cpu_set_t) -> i32;
    pub fn sched_setaffinity(pid: i32, cpusetsize: usize, cpuset: *const cpu_set_t) -> i32;
    pub fn sched_getcpu() -> i32;
    pub fn sched_get_priority_min(algorithm: i32) -> i32;
    pub fn sched_get_priority_max(algorithm: i32) -> i32;
}

// pthread.h
unsafe extern "C" {
    pub fn pthread_join(th: usize, thread_return: *mut *mut c_void) -> i32;
    pub fn pthread_detach(th: usize) -> i32;
    pub fn pthread_self() -> usize;
    pub fn pthread_equal(thread1: usize, thread2: usize) -> i32;
    pub fn pthread_exit(retval: *mut c_void) -> !;
    pub fn pthread_attr_init(attr: *mut pthread_attr_t) -> i32;
    pub fn pthread_attr_destroy(attr: *mut pthread_attr_t) -> i32;
    pub fn pthread_attr_getstack(attr: *const pthread_attr_t, stackaddr: *mut *mut c_void, stacksize: *mut usize) -> i32;
    pub fn pthread_attr_setstack(attr: *mut pthread_attr_t, stackaddr: *mut c_void, stacksize: usize) -> i32;
    pub fn pthread_attr_getstacksize(attr: *const pthread_attr_t, stacksize: *mut usize) -> i32;
    pub fn pthread_attr_setstacksize(attr: *mut pthread_attr_t, stacksize: usize) -> i32;
    pub fn pthread_attr_getguardsize(attr: *const pthread_attr_t, guardsize: *mut usize) -> i32;
    pub fn pthread_attr_setguardsize(attr: *mut pthread_attr_t, guardsize: usize) -> i32;
    pub fn pthread_attr_setdetachstate(attr: *mut pthread_attr_t, detachstate: i32) -> i32;
    pub fn pthread_getattr_np(th: usize, attr: *mut pthread_attr_t) -> i32;
    pub fn pthread_mutex_init(mutex: *mut pthread_mutex_t, mutexattr: *const pthread_mutexattr_t) -> i32;
    pub fn pthread_mutex_destroy(mutex: *mut pthread_mutex_t) -> i32;
    pub fn pthread_mutex_lock(mutex: *mut pthread_mutex_t) -> i32;
    pub fn pthread_mutex_trylock(mutex: *mut pthread_mutex_t) -> i32;
    pub fn pthread_mutex_unlock(mutex: *mut pthread_mutex_t) -> i32;
    pub fn pthread_mutexattr_init(attr: *mut pthread_mutexattr_t) -> i32;
    pub fn pthread_mutexattr_destroy(attr: *mut pthread_mutexattr_t) -> i32;
    pub fn pthread_mutexattr_settype(attr: *mut pthread_mutexattr_t, kind: i32) -> i32;
    pub fn pthread_cond_init(cond: *mut pthread_cond_t, cond_attr: *const pthread_condattr_t) -> i32;
    pub fn pthread_cond_destroy(cond: *mut pthread_cond_t) -> i32;
    pub fn pthread_cond_signal(cond: *mut pthread_cond_t) -> i32;
    pub fn pthread_cond_broadcast(cond: *mut pthread_cond_t) -> i32;
    pub fn pthread_cond_wait(cond: *mut pthread_cond_t, mutex: *mut pthread_mutex_t) -> i32;
    pub fn pthread_cond_timedwait(cond: *mut pthread_cond_t, mutex: *mut pthread_mutex_t, abstime: *const timespec) -> i32;
    pub fn pthread_condattr_init(attr: *mut pthread_condattr_t) -> i32;
    pub fn pthread_condattr_destroy(attr: *mut pthread_condattr_t) -> i32;
    pub fn pthread_condattr_setclock(attr: *mut pthread_condattr_t, clock_id: i32) -> i32;
    pub fn pthread_rwlock_init(rwlock: *mut pthread_rwlock_t, attr: *const pthread_rwlockattr_t) -> i32;
    pub fn pthread_rwlock_destroy(rwlock: *mut pthread_rwlock_t) -> i32;
    pub fn pthread_rwlock_rdlock(rwlock: *mut pthread_rwlock_t) -> i32;
    pub fn pthread_rwlock_tryrdlock(rwlock: *mut pthread_rwlock_t) -> i32;
    pub fn pthread_rwlock_wrlock(rwlock: *mut pthread_rwlock_t) -> i32;
    pub fn pthread_rwlock_trywrlock(rwlock: *mut pthread_rwlock_t) -> i32;
    pub fn pthread_rwlock_unlock(rwlock: *mut pthread_rwlock_t) -> i32;
    pub fn pthread_key_create(key: *mut u32, destr_function: Option<unsafe extern "C" fn(*mut c_void)>) -> i32;
    pub fn pthread_key_delete(key: u32) -> i32;
    pub fn pthread_getspecific(key: u32) -> *mut c_void;
    pub fn pthread_setspecific(key: u32, pointer: *const c_void) -> i32;
    pub fn pthread_once(once_control: *mut i32, init_routine: Option<unsafe extern "C" fn()>) -> i32;
    pub fn pthread_atfork(prepare: Option<unsafe extern "C" fn()>, parent: Option<unsafe extern "C" fn()>, child: Option<unsafe extern "C" fn()>) -> i32;
    pub fn pthread_setname_np(target_thread: usize, name: *const i8) -> i32;
    pub fn pthread_getname_np(target_thread: usize, buf: *mut i8, buflen: usize) -> i32;
    pub fn pthread_getschedparam(target_thread: usize, policy: *mut i32, param: *mut sched_param) -> i32;
    pub fn pthread_setschedparam(target_thread: usize, policy: i32, param: *const sched_param) -> i32;
    pub fn pthread_setaffinity_np(th: usize, cpusetsize: usize, cpuset: *const cpu_set_t) -> i32;
    pub fn pthread_getaffinity_np(th: usize, cpusetsize: usize, cpuset: *mut cpu_set_t) -> i32;
}

// semaphore.h
unsafe extern "C" {
    pub fn sem_init(sem: *mut sem_t, pshared: i32, value: u32) -> i32;
    pub fn sem_destroy(sem: *mut sem_t) -> i32;
    pub fn sem_post(sem: *mut sem_t) -> i32;
    pub fn sem_wait(sem: *mut sem_t) -> i32;
    pub fn sem_trywait(sem: *mut sem_t) -> i32;
    pub fn sem_timedwait(sem: *mut sem_t, abstime: *const timespec) -> i32;
    pub fn sem_getvalue(sem: *mut sem_t, sval: *mut i32) -> i32;
}

// dlfcn.h
unsafe extern "C" {
    pub fn dlopen(file: *const i8, mode: i32) -> *mut c_void;
    pub fn dlsym(handle: *mut c_void, name: *const i8) -> *mut c_void;
    pub fn dladdr(address: *const c_void, info: *mut Dl_info) -> i32;
    pub fn dlerror() -> *mut i8;
    pub fn dlclose(handle: *mut c_void) -> i32;
}

// link.h
unsafe extern "C" {
    pub fn dl_iterate_phdr(callback: Option<unsafe extern "C" fn(*mut dl_phdr_info, usize, *mut c_void) -> i32>, data: *mut c_void) -> i32;
}

// execinfo.h
unsafe extern "C" {
    pub fn backtrace(array: *mut *mut c_void, size: i32) -> i32;
    pub fn backtrace_symbols(array: *const *mut c_void, size: i32) -> *mut *mut i8;
    pub fn backtrace_symbols_fd(array: *const *mut c_void, size: i32, fd: i32);
}

// locale.h
unsafe extern "C" {
    pub fn setlocale(category: i32, locale: *const i8) -> *mut i8;
    pub fn newlocale(category_mask: i32, locale: *const i8, base: locale_t) -> locale_t;
    pub fn freelocale(dataset: locale_t);
    pub fn uselocale(dataset: locale_t) -> locale_t;
}
