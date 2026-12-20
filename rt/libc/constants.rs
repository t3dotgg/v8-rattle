//! libc's constants.
// Written by tools/gen_libc.py from glibc's headers.

// errno.h
pub const EPERM: i32 = 1;
pub const ENOENT: i32 = 2;
pub const ESRCH: i32 = 3;
pub const EINTR: i32 = 4;
pub const EIO: i32 = 5;
pub const E2BIG: i32 = 7;
pub const EBADF: i32 = 9;
pub const ECHILD: i32 = 10;
pub const EAGAIN: i32 = 11;
pub const EWOULDBLOCK: i32 = 11;
pub const ENOMEM: i32 = 12;
pub const EACCES: i32 = 13;
pub const EFAULT: i32 = 14;
pub const EBUSY: i32 = 16;
pub const EEXIST: i32 = 17;
pub const ENODEV: i32 = 19;
pub const ENOTDIR: i32 = 20;
pub const EISDIR: i32 = 21;
pub const EINVAL: i32 = 22;
pub const ENFILE: i32 = 23;
pub const EMFILE: i32 = 24;
pub const ENOTTY: i32 = 25;
pub const EFBIG: i32 = 27;
pub const ENOSPC: i32 = 28;
pub const ESPIPE: i32 = 29;
pub const EROFS: i32 = 30;
pub const EPIPE: i32 = 32;
pub const EDOM: i32 = 33;
pub const ERANGE: i32 = 34;
pub const EDEADLK: i32 = 35;
pub const ENAMETOOLONG: i32 = 36;
pub const ENOSYS: i32 = 38;
pub const ENOTEMPTY: i32 = 39;
pub const ELOOP: i32 = 40;
pub const EOVERFLOW: i32 = 75;
pub const ETIMEDOUT: i32 = 110;
pub const ECONNREFUSED: i32 = 111;
pub const EINPROGRESS: i32 = 115;
pub const ENOTSUP: i32 = 95;
pub const EOPNOTSUPP: i32 = 95;
pub const ECONNRESET: i32 = 104;

// stdio.h
pub const EOF: i32 = -1;
pub const BUFSIZ: i32 = 8192;
pub const SEEK_SET: i32 = 0;
pub const SEEK_CUR: i32 = 1;
pub const SEEK_END: i32 = 2;
pub const _IOFBF: i32 = 0;
pub const _IOLBF: i32 = 1;
pub const _IONBF: i32 = 2;

// stdlib.h
pub const EXIT_SUCCESS: i32 = 0;
pub const EXIT_FAILURE: i32 = 1;
pub const RAND_MAX: i32 = 2147483647;

// limits.h
pub const PATH_MAX: i32 = 4096;
pub const NAME_MAX: i32 = 255;
pub const IOV_MAX: i32 = 1024;
pub const PTHREAD_STACK_MIN: i32 = 16384;

// fcntl.h
pub const O_RDONLY: i32 = 0;
pub const O_WRONLY: i32 = 1;
pub const O_RDWR: i32 = 2;
pub const O_CREAT: i32 = 64;
pub const O_EXCL: i32 = 128;
pub const O_TRUNC: i32 = 512;
pub const O_APPEND: i32 = 1024;
pub const O_NONBLOCK: i32 = 2048;
pub const O_CLOEXEC: i32 = 524288;
pub const O_DIRECTORY: i32 = 65536;
pub const O_NOFOLLOW: i32 = 131072;
pub const O_SYNC: i32 = 1052672;
pub const O_TMPFILE: i32 = 4259840;
pub const F_DUPFD: i32 = 0;
pub const F_DUPFD_CLOEXEC: i32 = 1030;
pub const F_GETFD: i32 = 1;
pub const F_SETFD: i32 = 2;
pub const F_GETFL: i32 = 3;
pub const F_SETFL: i32 = 4;
pub const F_ADD_SEALS: i32 = 1033;
pub const F_GET_SEALS: i32 = 1034;
pub const F_SEAL_SEAL: i32 = 1;
pub const F_SEAL_SHRINK: i32 = 2;
pub const F_SEAL_GROW: i32 = 4;
pub const F_SEAL_WRITE: i32 = 8;
pub const FD_CLOEXEC: i32 = 1;
pub const AT_FDCWD: i32 = -100;
pub const FALLOC_FL_KEEP_SIZE: i32 = 1;
pub const FALLOC_FL_PUNCH_HOLE: i32 = 2;

// unistd.h
pub const R_OK: i32 = 4;
pub const W_OK: i32 = 2;
pub const X_OK: i32 = 1;
pub const F_OK: i32 = 0;
pub const STDIN_FILENO: i32 = 0;
pub const STDOUT_FILENO: i32 = 1;
pub const STDERR_FILENO: i32 = 2;
pub const _SC_PAGESIZE: i32 = 30;
pub const _SC_NPROCESSORS_ONLN: i32 = 84;
pub const _SC_NPROCESSORS_CONF: i32 = 83;
pub const _SC_PHYS_PAGES: i32 = 85;
pub const _SC_AVPHYS_PAGES: i32 = 86;
pub const _SC_OPEN_MAX: i32 = 4;
pub const _SC_CLK_TCK: i32 = 2;

// sys/stat.h
pub const S_IFMT: u32 = 61440;
pub const S_IFREG: u32 = 32768;
pub const S_IFDIR: u32 = 16384;
pub const S_IFLNK: u32 = 40960;
pub const S_IFIFO: u32 = 4096;
pub const S_IFSOCK: u32 = 49152;
pub const S_IFCHR: u32 = 8192;
pub const S_IFBLK: u32 = 24576;
pub const S_IRUSR: u32 = 256;
pub const S_IWUSR: u32 = 128;
pub const S_IXUSR: u32 = 64;
pub const S_IRGRP: u32 = 32;
pub const S_IWGRP: u32 = 16;
pub const S_IROTH: u32 = 4;
pub const S_IWOTH: u32 = 2;

// sys/mman.h
pub const PROT_NONE: i32 = 0;
pub const PROT_READ: i32 = 1;
pub const PROT_WRITE: i32 = 2;
pub const PROT_EXEC: i32 = 4;
pub const MAP_SHARED: i32 = 1;
pub const MAP_PRIVATE: i32 = 2;
pub const MAP_ANONYMOUS: i32 = 32;
pub const MAP_FIXED: i32 = 16;
pub const MAP_FIXED_NOREPLACE: i32 = 1048576;
pub const MAP_NORESERVE: i32 = 16384;
pub const MAP_STACK: i32 = 131072;
pub const MAP_POPULATE: i32 = 32768;
pub const MAP_HUGETLB: i32 = 262144;
pub const MAP_32BIT: i32 = 64;
pub const MADV_NORMAL: i32 = 0;
pub const MADV_DONTNEED: i32 = 4;
pub const MADV_FREE: i32 = 8;
pub const MADV_WILLNEED: i32 = 3;
pub const MADV_HUGEPAGE: i32 = 14;
pub const MADV_NOHUGEPAGE: i32 = 15;
pub const MADV_DONTFORK: i32 = 10;
pub const MADV_DOFORK: i32 = 11;
pub const MADV_REMOVE: i32 = 9;
pub const MS_ASYNC: i32 = 1;
pub const MS_SYNC: i32 = 4;
pub const MREMAP_MAYMOVE: i32 = 1;
pub const MREMAP_FIXED: i32 = 2;
pub const MFD_CLOEXEC: u32 = 1;
pub const MFD_ALLOW_SEALING: u32 = 2;
pub const PKEY_DISABLE_ACCESS: i32 = 1;
pub const PKEY_DISABLE_WRITE: i32 = 2;

// signal.h
pub const SIGHUP: i32 = 1;
pub const SIGINT: i32 = 2;
pub const SIGQUIT: i32 = 3;
pub const SIGILL: i32 = 4;
pub const SIGTRAP: i32 = 5;
pub const SIGABRT: i32 = 6;
pub const SIGBUS: i32 = 7;
pub const SIGFPE: i32 = 8;
pub const SIGKILL: i32 = 9;
pub const SIGUSR1: i32 = 10;
pub const SIGSEGV: i32 = 11;
pub const SIGUSR2: i32 = 12;
pub const SIGPIPE: i32 = 13;
pub const SIGALRM: i32 = 14;
pub const SIGTERM: i32 = 15;
pub const SIGCHLD: i32 = 17;
pub const SIGCONT: i32 = 18;
pub const SIGSTOP: i32 = 19;
pub const SIGTSTP: i32 = 20;
pub const SIGURG: i32 = 23;
pub const SIGXCPU: i32 = 24;
pub const SIGPROF: i32 = 27;
pub const SIGWINCH: i32 = 28;
pub const SIGIO: i32 = 29;
pub const SIGSYS: i32 = 31;
pub const SA_SIGINFO: i32 = 4;
pub const SA_RESTART: i32 = 268435456;
pub const SA_ONSTACK: i32 = 134217728;
pub const SA_NODEFER: i32 = 1073741824;
pub const SA_RESETHAND: i32 = -2147483648;
pub const SIG_BLOCK: i32 = 0;
pub const SIG_UNBLOCK: i32 = 1;
pub const SIG_SETMASK: i32 = 2;
pub const SS_ONSTACK: i32 = 1;
pub const SS_DISABLE: i32 = 2;
pub const SEGV_MAPERR: i32 = 1;
pub const SEGV_ACCERR: i32 = 2;
pub const BUS_ADRALN: i32 = 1;
pub const ILL_ILLOPN: i32 = 2;
pub const FPE_INTDIV: i32 = 1;
pub const MINSIGSTKSZ: i32 = 2048;
pub const SIGSTKSZ: i32 = 8192;

// ucontext.h
pub const REG_R8: i32 = 0;
pub const REG_R9: i32 = 1;
pub const REG_R10: i32 = 2;
pub const REG_R11: i32 = 3;
pub const REG_R12: i32 = 4;
pub const REG_R13: i32 = 5;
pub const REG_R14: i32 = 6;
pub const REG_R15: i32 = 7;
pub const REG_RDI: i32 = 8;
pub const REG_RSI: i32 = 9;
pub const REG_RBP: i32 = 10;
pub const REG_RBX: i32 = 11;
pub const REG_RDX: i32 = 12;
pub const REG_RAX: i32 = 13;
pub const REG_RCX: i32 = 14;
pub const REG_RSP: i32 = 15;
pub const REG_RIP: i32 = 16;
pub const REG_EFL: i32 = 17;
pub const REG_ERR: i32 = 19;
pub const REG_TRAPNO: i32 = 20;
pub const REG_CR2: i32 = 22;

// time.h
pub const CLOCK_REALTIME: i32 = 0;
pub const CLOCK_MONOTONIC: i32 = 1;
pub const CLOCK_PROCESS_CPUTIME_ID: i32 = 2;
pub const CLOCK_THREAD_CPUTIME_ID: i32 = 3;
pub const CLOCK_MONOTONIC_COARSE: i32 = 6;
pub const CLOCK_BOOTTIME: i32 = 7;
pub const CLOCKS_PER_SEC: i64 = 1000000;

// sys/time.h
pub const ITIMER_REAL: i32 = 0;
pub const ITIMER_VIRTUAL: i32 = 1;
pub const ITIMER_PROF: i32 = 2;

// sys/resource.h
pub const RLIMIT_AS: i32 = 9;
pub const RLIMIT_DATA: i32 = 2;
pub const RLIMIT_STACK: i32 = 3;
pub const RLIMIT_NOFILE: i32 = 7;
pub const RLIMIT_CORE: i32 = 4;
pub const RLIMIT_CPU: i32 = 0;
pub const RUSAGE_SELF: i32 = 0;
pub const RUSAGE_CHILDREN: i32 = -1;
pub const RUSAGE_THREAD: i32 = 1;
pub const PRIO_PROCESS: i32 = 0;
pub const RLIM_INFINITY: u64 = 18446744073709551615;

// sys/wait.h
pub const WNOHANG: i32 = 1;
pub const WUNTRACED: i32 = 2;
pub const WEXITED: i32 = 4;
pub const WNOWAIT: i32 = 16777216;
pub const P_ALL: i32 = 0;
pub const P_PID: i32 = 1;

// poll.h
pub const POLLIN: i32 = 1;
pub const POLLOUT: i32 = 4;
pub const POLLERR: i32 = 8;
pub const POLLHUP: i32 = 16;
pub const POLLNVAL: i32 = 32;

// sys/socket.h
pub const AF_UNIX: i32 = 1;
pub const AF_INET: i32 = 2;
pub const AF_INET6: i32 = 10;
pub const SOCK_STREAM: i32 = 1;
pub const SOCK_DGRAM: i32 = 2;
pub const SOCK_CLOEXEC: i32 = 524288;
pub const SOL_SOCKET: i32 = 1;
pub const SO_REUSEADDR: i32 = 2;
pub const SO_ERROR: i32 = 4;
pub const SHUT_RD: i32 = 0;
pub const SHUT_WR: i32 = 1;
pub const SHUT_RDWR: i32 = 2;
pub const MSG_NOSIGNAL: i32 = 16384;
pub const MSG_DONTWAIT: i32 = 64;

// sched.h
pub const SCHED_OTHER: i32 = 0;
pub const SCHED_FIFO: i32 = 1;
pub const SCHED_RR: i32 = 2;
pub const SCHED_BATCH: i32 = 3;
pub const SCHED_IDLE: i32 = 5;

// pthread.h
pub const PTHREAD_CREATE_JOINABLE: i32 = 0;
pub const PTHREAD_CREATE_DETACHED: i32 = 1;
pub const PTHREAD_MUTEX_NORMAL: i32 = 0;
pub const PTHREAD_MUTEX_RECURSIVE: i32 = 1;
pub const PTHREAD_MUTEX_ERRORCHECK: i32 = 2;
pub const PTHREAD_MUTEX_DEFAULT: i32 = 0;
pub const PTHREAD_ONCE_INIT: i32 = 0;

// dlfcn.h
pub const RTLD_LAZY: i32 = 1;
pub const RTLD_NOW: i32 = 2;
pub const RTLD_GLOBAL: i32 = 256;
pub const RTLD_LOCAL: i32 = 0;
pub const RTLD_NOLOAD: i32 = 4;

// fenv.h
pub const FE_TONEAREST: i32 = 0;
pub const FE_DOWNWARD: i32 = 1024;
pub const FE_UPWARD: i32 = 2048;
pub const FE_TOWARDZERO: i32 = 3072;

// locale.h
pub const LC_ALL: i32 = 6;
pub const LC_CTYPE: i32 = 0;
pub const LC_NUMERIC: i32 = 1;
pub const LC_TIME: i32 = 2;
pub const LC_COLLATE: i32 = 3;

// sys/prctl.h
pub const PR_SET_NAME: i32 = 15;
pub const PR_GET_NAME: i32 = 16;
pub const PR_SET_VMA: i32 = 1398164801;
pub const PR_SET_VMA_ANON_NAME: i32 = 0;
pub const PR_SET_PDEATHSIG: i32 = 1;
pub const PR_SET_DUMPABLE: i32 = 4;
pub const PR_SET_NO_NEW_PRIVS: i32 = 38;

// sys/auxv.h
pub const AT_PAGESZ: u64 = 6;
pub const AT_HWCAP: u64 = 16;
pub const AT_HWCAP2: u64 = 26;
pub const AT_SECURE: u64 = 23;
pub const AT_RANDOM: u64 = 25;
pub const AT_SYSINFO_EHDR: u64 = 33;

// sys/syscall.h
pub const SYS_futex: i64 = 202;
pub const SYS_gettid: i64 = 186;
pub const SYS_tgkill: i64 = 234;
pub const SYS_membarrier: i64 = 324;
pub const SYS_getrandom: i64 = 318;
pub const SYS_memfd_create: i64 = 319;
pub const SYS_perf_event_open: i64 = 298;
pub const SYS_rseq: i64 = 334;
