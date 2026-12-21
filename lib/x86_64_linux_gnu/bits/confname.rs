// `sysconf', `pathconf', and `confstr' NAME values.  Generic version.
// Copyright (C) 1993-2020 Free Software Foundation, Inc.
// This file is part of the GNU C Library.
//
// The GNU C Library is free software; you can redistribute it and/or
// modify it under the terms of the GNU Lesser General Public
// License as published by the Free Software Foundation; either
// version 2.1 of the License, or (at your option) any later version.
//
// The GNU C Library is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
// Lesser General Public License for more details.
//
// You should have received a copy of the GNU Lesser General Public
// License along with the GNU C Library; if not, see
// <https://www.gnu.org/licenses/>.
//
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/confname.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Values for the argument to `sysconf'.
pub type Enum = u32;
pub const _SC_ARG_MAX: Enum = 0;
pub const _SC_CHILD_MAX: Enum = 1;
pub const _SC_CLK_TCK: Enum = 2;
pub const _SC_NGROUPS_MAX: Enum = 3;
pub const _SC_OPEN_MAX: Enum = 4;
pub const _SC_STREAM_MAX: Enum = 5;
pub const _SC_TZNAME_MAX: Enum = 6;
pub const _SC_JOB_CONTROL: Enum = 7;
pub const _SC_SAVED_IDS: Enum = 8;
pub const _SC_REALTIME_SIGNALS: Enum = 9;
pub const _SC_PRIORITY_SCHEDULING: Enum = 10;
pub const _SC_TIMERS: Enum = 11;
pub const _SC_ASYNCHRONOUS_IO: Enum = 12;
pub const _SC_PRIORITIZED_IO: Enum = 13;
pub const _SC_SYNCHRONIZED_IO: Enum = 14;
pub const _SC_FSYNC: Enum = 15;
pub const _SC_MAPPED_FILES: Enum = 16;
pub const _SC_MEMLOCK: Enum = 17;
pub const _SC_MEMLOCK_RANGE: Enum = 18;
pub const _SC_MEMORY_PROTECTION: Enum = 19;
pub const _SC_MESSAGE_PASSING: Enum = 20;
pub const _SC_SEMAPHORES: Enum = 21;
pub const _SC_SHARED_MEMORY_OBJECTS: Enum = 22;
pub const _SC_AIO_LISTIO_MAX: Enum = 23;
pub const _SC_AIO_MAX: Enum = 24;
pub const _SC_AIO_PRIO_DELTA_MAX: Enum = 25;
pub const _SC_DELAYTIMER_MAX: Enum = 26;
pub const _SC_MQ_OPEN_MAX: Enum = 27;
pub const _SC_MQ_PRIO_MAX: Enum = 28;
pub const _SC_VERSION: Enum = 29;
pub const _SC_PAGESIZE: Enum = 30;
pub const _SC_RTSIG_MAX: Enum = 31;
pub const _SC_SEM_NSEMS_MAX: Enum = 32;
pub const _SC_SEM_VALUE_MAX: Enum = 33;
pub const _SC_SIGQUEUE_MAX: Enum = 34;
pub const _SC_TIMER_MAX: Enum = 35;
/// Values for the argument to `sysconf'
/// corresponding to _POSIX2_* symbols.
pub const _SC_BC_BASE_MAX: Enum = 36;
pub const _SC_BC_DIM_MAX: Enum = 37;
pub const _SC_BC_SCALE_MAX: Enum = 38;
pub const _SC_BC_STRING_MAX: Enum = 39;
pub const _SC_COLL_WEIGHTS_MAX: Enum = 40;
pub const _SC_EQUIV_CLASS_MAX: Enum = 41;
pub const _SC_EXPR_NEST_MAX: Enum = 42;
pub const _SC_LINE_MAX: Enum = 43;
pub const _SC_RE_DUP_MAX: Enum = 44;
pub const _SC_CHARCLASS_NAME_MAX: Enum = 45;
pub const _SC_2_VERSION: Enum = 46;
pub const _SC_2_C_BIND: Enum = 47;
pub const _SC_2_C_DEV: Enum = 48;
pub const _SC_2_FORT_DEV: Enum = 49;
pub const _SC_2_FORT_RUN: Enum = 50;
pub const _SC_2_SW_DEV: Enum = 51;
pub const _SC_2_LOCALEDEF: Enum = 52;
pub const _SC_PII: Enum = 53;
pub const _SC_PII_XTI: Enum = 54;
pub const _SC_PII_SOCKET: Enum = 55;
pub const _SC_PII_INTERNET: Enum = 56;
pub const _SC_PII_OSI: Enum = 57;
pub const _SC_POLL: Enum = 58;
pub const _SC_SELECT: Enum = 59;
pub const _SC_UIO_MAXIOV: Enum = 60;
pub const _SC_IOV_MAX: Enum = _SC_UIO_MAXIOV;
pub const _SC_PII_INTERNET_STREAM: Enum = _SC_IOV_MAX + 1;
pub const _SC_PII_INTERNET_DGRAM: Enum = _SC_PII_INTERNET_STREAM + 1;
pub const _SC_PII_OSI_COTS: Enum = _SC_PII_INTERNET_DGRAM + 1;
pub const _SC_PII_OSI_CLTS: Enum = _SC_PII_OSI_COTS + 1;
pub const _SC_PII_OSI_M: Enum = _SC_PII_OSI_CLTS + 1;
pub const _SC_T_IOV_MAX: Enum = _SC_PII_OSI_M + 1;
/// Values according to POSIX 1003.1c (POSIX threads).
pub const _SC_THREADS: Enum = _SC_T_IOV_MAX + 1;
pub const _SC_THREAD_SAFE_FUNCTIONS: Enum = _SC_THREADS + 1;
pub const _SC_GETGR_R_SIZE_MAX: Enum = _SC_THREAD_SAFE_FUNCTIONS + 1;
pub const _SC_GETPW_R_SIZE_MAX: Enum = _SC_GETGR_R_SIZE_MAX + 1;
pub const _SC_LOGIN_NAME_MAX: Enum = _SC_GETPW_R_SIZE_MAX + 1;
pub const _SC_TTY_NAME_MAX: Enum = _SC_LOGIN_NAME_MAX + 1;
pub const _SC_THREAD_DESTRUCTOR_ITERATIONS: Enum = _SC_TTY_NAME_MAX + 1;
pub const _SC_THREAD_KEYS_MAX: Enum = _SC_THREAD_DESTRUCTOR_ITERATIONS + 1;
pub const _SC_THREAD_STACK_MIN: Enum = _SC_THREAD_KEYS_MAX + 1;
pub const _SC_THREAD_THREADS_MAX: Enum = _SC_THREAD_STACK_MIN + 1;
pub const _SC_THREAD_ATTR_STACKADDR: Enum = _SC_THREAD_THREADS_MAX + 1;
pub const _SC_THREAD_ATTR_STACKSIZE: Enum = _SC_THREAD_ATTR_STACKADDR + 1;
pub const _SC_THREAD_PRIORITY_SCHEDULING: Enum = _SC_THREAD_ATTR_STACKSIZE + 1;
pub const _SC_THREAD_PRIO_INHERIT: Enum = _SC_THREAD_PRIORITY_SCHEDULING + 1;
pub const _SC_THREAD_PRIO_PROTECT: Enum = _SC_THREAD_PRIO_INHERIT + 1;
pub const _SC_THREAD_PROCESS_SHARED: Enum = _SC_THREAD_PRIO_PROTECT + 1;
pub const _SC_NPROCESSORS_CONF: Enum = _SC_THREAD_PROCESS_SHARED + 1;
pub const _SC_NPROCESSORS_ONLN: Enum = _SC_NPROCESSORS_CONF + 1;
pub const _SC_PHYS_PAGES: Enum = _SC_NPROCESSORS_ONLN + 1;
pub const _SC_AVPHYS_PAGES: Enum = _SC_PHYS_PAGES + 1;
pub const _SC_ATEXIT_MAX: Enum = _SC_AVPHYS_PAGES + 1;
pub const _SC_PASS_MAX: Enum = _SC_ATEXIT_MAX + 1;
pub const _SC_XOPEN_VERSION: Enum = _SC_PASS_MAX + 1;
pub const _SC_XOPEN_XCU_VERSION: Enum = _SC_XOPEN_VERSION + 1;
pub const _SC_XOPEN_UNIX: Enum = _SC_XOPEN_XCU_VERSION + 1;
pub const _SC_XOPEN_CRYPT: Enum = _SC_XOPEN_UNIX + 1;
pub const _SC_XOPEN_ENH_I18N: Enum = _SC_XOPEN_CRYPT + 1;
pub const _SC_XOPEN_SHM: Enum = _SC_XOPEN_ENH_I18N + 1;
pub const _SC_2_CHAR_TERM: Enum = _SC_XOPEN_SHM + 1;
pub const _SC_2_C_VERSION: Enum = _SC_2_CHAR_TERM + 1;
pub const _SC_2_UPE: Enum = _SC_2_C_VERSION + 1;
pub const _SC_XOPEN_XPG2: Enum = _SC_2_UPE + 1;
pub const _SC_XOPEN_XPG3: Enum = _SC_XOPEN_XPG2 + 1;
pub const _SC_XOPEN_XPG4: Enum = _SC_XOPEN_XPG3 + 1;
pub const _SC_CHAR_BIT: Enum = _SC_XOPEN_XPG4 + 1;
pub const _SC_CHAR_MAX: Enum = _SC_CHAR_BIT + 1;
pub const _SC_CHAR_MIN: Enum = _SC_CHAR_MAX + 1;
pub const _SC_INT_MAX: Enum = _SC_CHAR_MIN + 1;
pub const _SC_INT_MIN: Enum = _SC_INT_MAX + 1;
pub const _SC_LONG_BIT: Enum = _SC_INT_MIN + 1;
pub const _SC_WORD_BIT: Enum = _SC_LONG_BIT + 1;
pub const _SC_MB_LEN_MAX: Enum = _SC_WORD_BIT + 1;
pub const _SC_NZERO: Enum = _SC_MB_LEN_MAX + 1;
pub const _SC_SSIZE_MAX: Enum = _SC_NZERO + 1;
pub const _SC_SCHAR_MAX: Enum = _SC_SSIZE_MAX + 1;
pub const _SC_SCHAR_MIN: Enum = _SC_SCHAR_MAX + 1;
pub const _SC_SHRT_MAX: Enum = _SC_SCHAR_MIN + 1;
pub const _SC_SHRT_MIN: Enum = _SC_SHRT_MAX + 1;
pub const _SC_UCHAR_MAX: Enum = _SC_SHRT_MIN + 1;
pub const _SC_UINT_MAX: Enum = _SC_UCHAR_MAX + 1;
pub const _SC_ULONG_MAX: Enum = _SC_UINT_MAX + 1;
pub const _SC_USHRT_MAX: Enum = _SC_ULONG_MAX + 1;
pub const _SC_NL_ARGMAX: Enum = _SC_USHRT_MAX + 1;
pub const _SC_NL_LANGMAX: Enum = _SC_NL_ARGMAX + 1;
pub const _SC_NL_MSGMAX: Enum = _SC_NL_LANGMAX + 1;
pub const _SC_NL_NMAX: Enum = _SC_NL_MSGMAX + 1;
pub const _SC_NL_SETMAX: Enum = _SC_NL_NMAX + 1;
pub const _SC_NL_TEXTMAX: Enum = _SC_NL_SETMAX + 1;
pub const _SC_XBS5_ILP32_OFF32: Enum = _SC_NL_TEXTMAX + 1;
pub const _SC_XBS5_ILP32_OFFBIG: Enum = _SC_XBS5_ILP32_OFF32 + 1;
pub const _SC_XBS5_LP64_OFF64: Enum = _SC_XBS5_ILP32_OFFBIG + 1;
pub const _SC_XBS5_LPBIG_OFFBIG: Enum = _SC_XBS5_LP64_OFF64 + 1;
pub const _SC_XOPEN_LEGACY: Enum = _SC_XBS5_LPBIG_OFFBIG + 1;
pub const _SC_XOPEN_REALTIME: Enum = _SC_XOPEN_LEGACY + 1;
pub const _SC_XOPEN_REALTIME_THREADS: Enum = _SC_XOPEN_REALTIME + 1;
pub const _SC_ADVISORY_INFO: Enum = _SC_XOPEN_REALTIME_THREADS + 1;
pub const _SC_BARRIERS: Enum = _SC_ADVISORY_INFO + 1;
pub const _SC_BASE: Enum = _SC_BARRIERS + 1;
pub const _SC_C_LANG_SUPPORT: Enum = _SC_BASE + 1;
pub const _SC_C_LANG_SUPPORT_R: Enum = _SC_C_LANG_SUPPORT + 1;
pub const _SC_CLOCK_SELECTION: Enum = _SC_C_LANG_SUPPORT_R + 1;
pub const _SC_CPUTIME: Enum = _SC_CLOCK_SELECTION + 1;
pub const _SC_THREAD_CPUTIME: Enum = _SC_CPUTIME + 1;
pub const _SC_DEVICE_IO: Enum = _SC_THREAD_CPUTIME + 1;
pub const _SC_DEVICE_SPECIFIC: Enum = _SC_DEVICE_IO + 1;
pub const _SC_DEVICE_SPECIFIC_R: Enum = _SC_DEVICE_SPECIFIC + 1;
pub const _SC_FD_MGMT: Enum = _SC_DEVICE_SPECIFIC_R + 1;
pub const _SC_FIFO: Enum = _SC_FD_MGMT + 1;
pub const _SC_PIPE: Enum = _SC_FIFO + 1;
pub const _SC_FILE_ATTRIBUTES: Enum = _SC_PIPE + 1;
pub const _SC_FILE_LOCKING: Enum = _SC_FILE_ATTRIBUTES + 1;
pub const _SC_FILE_SYSTEM: Enum = _SC_FILE_LOCKING + 1;
pub const _SC_MONOTONIC_CLOCK: Enum = _SC_FILE_SYSTEM + 1;
pub const _SC_MULTI_PROCESS: Enum = _SC_MONOTONIC_CLOCK + 1;
pub const _SC_SINGLE_PROCESS: Enum = _SC_MULTI_PROCESS + 1;
pub const _SC_NETWORKING: Enum = _SC_SINGLE_PROCESS + 1;
pub const _SC_READER_WRITER_LOCKS: Enum = _SC_NETWORKING + 1;
pub const _SC_SPIN_LOCKS: Enum = _SC_READER_WRITER_LOCKS + 1;
pub const _SC_REGEXP: Enum = _SC_SPIN_LOCKS + 1;
pub const _SC_REGEX_VERSION: Enum = _SC_REGEXP + 1;
pub const _SC_SHELL: Enum = _SC_REGEX_VERSION + 1;
pub const _SC_SIGNALS: Enum = _SC_SHELL + 1;
pub const _SC_SPAWN: Enum = _SC_SIGNALS + 1;
pub const _SC_SPORADIC_SERVER: Enum = _SC_SPAWN + 1;
pub const _SC_THREAD_SPORADIC_SERVER: Enum = _SC_SPORADIC_SERVER + 1;
pub const _SC_SYSTEM_DATABASE: Enum = _SC_THREAD_SPORADIC_SERVER + 1;
pub const _SC_SYSTEM_DATABASE_R: Enum = _SC_SYSTEM_DATABASE + 1;
pub const _SC_TIMEOUTS: Enum = _SC_SYSTEM_DATABASE_R + 1;
pub const _SC_TYPED_MEMORY_OBJECTS: Enum = _SC_TIMEOUTS + 1;
pub const _SC_USER_GROUPS: Enum = _SC_TYPED_MEMORY_OBJECTS + 1;
pub const _SC_USER_GROUPS_R: Enum = _SC_USER_GROUPS + 1;
pub const _SC_2_PBS: Enum = _SC_USER_GROUPS_R + 1;
pub const _SC_2_PBS_ACCOUNTING: Enum = _SC_2_PBS + 1;
pub const _SC_2_PBS_LOCATE: Enum = _SC_2_PBS_ACCOUNTING + 1;
pub const _SC_2_PBS_MESSAGE: Enum = _SC_2_PBS_LOCATE + 1;
pub const _SC_2_PBS_TRACK: Enum = _SC_2_PBS_MESSAGE + 1;
pub const _SC_SYMLOOP_MAX: Enum = _SC_2_PBS_TRACK + 1;
pub const _SC_STREAMS: Enum = _SC_SYMLOOP_MAX + 1;
pub const _SC_2_PBS_CHECKPOINT: Enum = _SC_STREAMS + 1;
pub const _SC_V6_ILP32_OFF32: Enum = _SC_2_PBS_CHECKPOINT + 1;
pub const _SC_V6_ILP32_OFFBIG: Enum = _SC_V6_ILP32_OFF32 + 1;
pub const _SC_V6_LP64_OFF64: Enum = _SC_V6_ILP32_OFFBIG + 1;
pub const _SC_V6_LPBIG_OFFBIG: Enum = _SC_V6_LP64_OFF64 + 1;
pub const _SC_HOST_NAME_MAX: Enum = _SC_V6_LPBIG_OFFBIG + 1;
pub const _SC_TRACE: Enum = _SC_HOST_NAME_MAX + 1;
pub const _SC_TRACE_EVENT_FILTER: Enum = _SC_TRACE + 1;
pub const _SC_TRACE_INHERIT: Enum = _SC_TRACE_EVENT_FILTER + 1;
pub const _SC_TRACE_LOG: Enum = _SC_TRACE_INHERIT + 1;
pub const _SC_LEVEL1_ICACHE_SIZE: Enum = _SC_TRACE_LOG + 1;
pub const _SC_LEVEL1_ICACHE_ASSOC: Enum = _SC_LEVEL1_ICACHE_SIZE + 1;
pub const _SC_LEVEL1_ICACHE_LINESIZE: Enum = _SC_LEVEL1_ICACHE_ASSOC + 1;
pub const _SC_LEVEL1_DCACHE_SIZE: Enum = _SC_LEVEL1_ICACHE_LINESIZE + 1;
pub const _SC_LEVEL1_DCACHE_ASSOC: Enum = _SC_LEVEL1_DCACHE_SIZE + 1;
pub const _SC_LEVEL1_DCACHE_LINESIZE: Enum = _SC_LEVEL1_DCACHE_ASSOC + 1;
pub const _SC_LEVEL2_CACHE_SIZE: Enum = _SC_LEVEL1_DCACHE_LINESIZE + 1;
pub const _SC_LEVEL2_CACHE_ASSOC: Enum = _SC_LEVEL2_CACHE_SIZE + 1;
pub const _SC_LEVEL2_CACHE_LINESIZE: Enum = _SC_LEVEL2_CACHE_ASSOC + 1;
pub const _SC_LEVEL3_CACHE_SIZE: Enum = _SC_LEVEL2_CACHE_LINESIZE + 1;
pub const _SC_LEVEL3_CACHE_ASSOC: Enum = _SC_LEVEL3_CACHE_SIZE + 1;
pub const _SC_LEVEL3_CACHE_LINESIZE: Enum = _SC_LEVEL3_CACHE_ASSOC + 1;
pub const _SC_LEVEL4_CACHE_SIZE: Enum = _SC_LEVEL3_CACHE_LINESIZE + 1;
pub const _SC_LEVEL4_CACHE_ASSOC: Enum = _SC_LEVEL4_CACHE_SIZE + 1;
pub const _SC_LEVEL4_CACHE_LINESIZE: Enum = _SC_LEVEL4_CACHE_ASSOC + 1;
// Leave room here, maybe we need a few more cache levels some day.

pub const _SC_IPV6: Enum = _SC_LEVEL1_ICACHE_SIZE.wrapping_add(50);
pub const _SC_RAW_SOCKETS: Enum = _SC_IPV6 + 1;
pub const _SC_V7_ILP32_OFF32: Enum = _SC_RAW_SOCKETS + 1;
pub const _SC_V7_ILP32_OFFBIG: Enum = _SC_V7_ILP32_OFF32 + 1;
pub const _SC_V7_LP64_OFF64: Enum = _SC_V7_ILP32_OFFBIG + 1;
pub const _SC_V7_LPBIG_OFFBIG: Enum = _SC_V7_LP64_OFF64 + 1;
pub const _SC_SS_REPL_MAX: Enum = _SC_V7_LPBIG_OFFBIG + 1;
pub const _SC_TRACE_EVENT_NAME_MAX: Enum = _SC_SS_REPL_MAX + 1;
pub const _SC_TRACE_NAME_MAX: Enum = _SC_TRACE_EVENT_NAME_MAX + 1;
pub const _SC_TRACE_SYS_MAX: Enum = _SC_TRACE_NAME_MAX + 1;
pub const _SC_TRACE_USER_EVENT_MAX: Enum = _SC_TRACE_SYS_MAX + 1;
pub const _SC_XOPEN_STREAMS: Enum = _SC_TRACE_USER_EVENT_MAX + 1;
pub const _SC_THREAD_ROBUST_PRIO_INHERIT: Enum = _SC_XOPEN_STREAMS + 1;
pub const _SC_THREAD_ROBUST_PRIO_PROTECT: Enum = _SC_THREAD_ROBUST_PRIO_INHERIT + 1;
