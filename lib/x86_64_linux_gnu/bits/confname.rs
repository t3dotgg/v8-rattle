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
pub const _SC_PII_INTERNET_STREAM: Enum = 61;
pub const _SC_PII_INTERNET_DGRAM: Enum = 62;
pub const _SC_PII_OSI_COTS: Enum = 63;
pub const _SC_PII_OSI_CLTS: Enum = 64;
pub const _SC_PII_OSI_M: Enum = 65;
pub const _SC_T_IOV_MAX: Enum = 66;
/// Values according to POSIX 1003.1c (POSIX threads).
pub const _SC_THREADS: Enum = 67;
pub const _SC_THREAD_SAFE_FUNCTIONS: Enum = 68;
pub const _SC_GETGR_R_SIZE_MAX: Enum = 69;
pub const _SC_GETPW_R_SIZE_MAX: Enum = 70;
pub const _SC_LOGIN_NAME_MAX: Enum = 71;
pub const _SC_TTY_NAME_MAX: Enum = 72;
pub const _SC_THREAD_DESTRUCTOR_ITERATIONS: Enum = 73;
pub const _SC_THREAD_KEYS_MAX: Enum = 74;
pub const _SC_THREAD_STACK_MIN: Enum = 75;
pub const _SC_THREAD_THREADS_MAX: Enum = 76;
pub const _SC_THREAD_ATTR_STACKADDR: Enum = 77;
pub const _SC_THREAD_ATTR_STACKSIZE: Enum = 78;
pub const _SC_THREAD_PRIORITY_SCHEDULING: Enum = 79;
pub const _SC_THREAD_PRIO_INHERIT: Enum = 80;
pub const _SC_THREAD_PRIO_PROTECT: Enum = 81;
pub const _SC_THREAD_PROCESS_SHARED: Enum = 82;
pub const _SC_NPROCESSORS_CONF: Enum = 83;
pub const _SC_NPROCESSORS_ONLN: Enum = 84;
pub const _SC_PHYS_PAGES: Enum = 85;
pub const _SC_AVPHYS_PAGES: Enum = 86;
pub const _SC_ATEXIT_MAX: Enum = 87;
pub const _SC_PASS_MAX: Enum = 88;
pub const _SC_XOPEN_VERSION: Enum = 89;
pub const _SC_XOPEN_XCU_VERSION: Enum = 90;
pub const _SC_XOPEN_UNIX: Enum = 91;
pub const _SC_XOPEN_CRYPT: Enum = 92;
pub const _SC_XOPEN_ENH_I18N: Enum = 93;
pub const _SC_XOPEN_SHM: Enum = 94;
pub const _SC_2_CHAR_TERM: Enum = 95;
pub const _SC_2_C_VERSION: Enum = 96;
pub const _SC_2_UPE: Enum = 97;
pub const _SC_XOPEN_XPG2: Enum = 98;
pub const _SC_XOPEN_XPG3: Enum = 99;
pub const _SC_XOPEN_XPG4: Enum = 100;
pub const _SC_CHAR_BIT: Enum = 101;
pub const _SC_CHAR_MAX: Enum = 102;
pub const _SC_CHAR_MIN: Enum = 103;
pub const _SC_INT_MAX: Enum = 104;
pub const _SC_INT_MIN: Enum = 105;
pub const _SC_LONG_BIT: Enum = 106;
pub const _SC_WORD_BIT: Enum = 107;
pub const _SC_MB_LEN_MAX: Enum = 108;
pub const _SC_NZERO: Enum = 109;
pub const _SC_SSIZE_MAX: Enum = 110;
pub const _SC_SCHAR_MAX: Enum = 111;
pub const _SC_SCHAR_MIN: Enum = 112;
pub const _SC_SHRT_MAX: Enum = 113;
pub const _SC_SHRT_MIN: Enum = 114;
pub const _SC_UCHAR_MAX: Enum = 115;
pub const _SC_UINT_MAX: Enum = 116;
pub const _SC_ULONG_MAX: Enum = 117;
pub const _SC_USHRT_MAX: Enum = 118;
pub const _SC_NL_ARGMAX: Enum = 119;
pub const _SC_NL_LANGMAX: Enum = 120;
pub const _SC_NL_MSGMAX: Enum = 121;
pub const _SC_NL_NMAX: Enum = 122;
pub const _SC_NL_SETMAX: Enum = 123;
pub const _SC_NL_TEXTMAX: Enum = 124;
pub const _SC_XBS5_ILP32_OFF32: Enum = 125;
pub const _SC_XBS5_ILP32_OFFBIG: Enum = 126;
pub const _SC_XBS5_LP64_OFF64: Enum = 127;
pub const _SC_XBS5_LPBIG_OFFBIG: Enum = 128;
pub const _SC_XOPEN_LEGACY: Enum = 129;
pub const _SC_XOPEN_REALTIME: Enum = 130;
pub const _SC_XOPEN_REALTIME_THREADS: Enum = 131;
pub const _SC_ADVISORY_INFO: Enum = 132;
pub const _SC_BARRIERS: Enum = 133;
pub const _SC_BASE: Enum = 134;
pub const _SC_C_LANG_SUPPORT: Enum = 135;
pub const _SC_C_LANG_SUPPORT_R: Enum = 136;
pub const _SC_CLOCK_SELECTION: Enum = 137;
pub const _SC_CPUTIME: Enum = 138;
pub const _SC_THREAD_CPUTIME: Enum = 139;
pub const _SC_DEVICE_IO: Enum = 140;
pub const _SC_DEVICE_SPECIFIC: Enum = 141;
pub const _SC_DEVICE_SPECIFIC_R: Enum = 142;
pub const _SC_FD_MGMT: Enum = 143;
pub const _SC_FIFO: Enum = 144;
pub const _SC_PIPE: Enum = 145;
pub const _SC_FILE_ATTRIBUTES: Enum = 146;
pub const _SC_FILE_LOCKING: Enum = 147;
pub const _SC_FILE_SYSTEM: Enum = 148;
pub const _SC_MONOTONIC_CLOCK: Enum = 149;
pub const _SC_MULTI_PROCESS: Enum = 150;
pub const _SC_SINGLE_PROCESS: Enum = 151;
pub const _SC_NETWORKING: Enum = 152;
pub const _SC_READER_WRITER_LOCKS: Enum = 153;
pub const _SC_SPIN_LOCKS: Enum = 154;
pub const _SC_REGEXP: Enum = 155;
pub const _SC_REGEX_VERSION: Enum = 156;
pub const _SC_SHELL: Enum = 157;
pub const _SC_SIGNALS: Enum = 158;
pub const _SC_SPAWN: Enum = 159;
pub const _SC_SPORADIC_SERVER: Enum = 160;
pub const _SC_THREAD_SPORADIC_SERVER: Enum = 161;
pub const _SC_SYSTEM_DATABASE: Enum = 162;
pub const _SC_SYSTEM_DATABASE_R: Enum = 163;
pub const _SC_TIMEOUTS: Enum = 164;
pub const _SC_TYPED_MEMORY_OBJECTS: Enum = 165;
pub const _SC_USER_GROUPS: Enum = 166;
pub const _SC_USER_GROUPS_R: Enum = 167;
pub const _SC_2_PBS: Enum = 168;
pub const _SC_2_PBS_ACCOUNTING: Enum = 169;
pub const _SC_2_PBS_LOCATE: Enum = 170;
pub const _SC_2_PBS_MESSAGE: Enum = 171;
pub const _SC_2_PBS_TRACK: Enum = 172;
pub const _SC_SYMLOOP_MAX: Enum = 173;
pub const _SC_STREAMS: Enum = 174;
pub const _SC_2_PBS_CHECKPOINT: Enum = 175;
pub const _SC_V6_ILP32_OFF32: Enum = 176;
pub const _SC_V6_ILP32_OFFBIG: Enum = 177;
pub const _SC_V6_LP64_OFF64: Enum = 178;
pub const _SC_V6_LPBIG_OFFBIG: Enum = 179;
pub const _SC_HOST_NAME_MAX: Enum = 180;
pub const _SC_TRACE: Enum = 181;
pub const _SC_TRACE_EVENT_FILTER: Enum = 182;
pub const _SC_TRACE_INHERIT: Enum = 183;
pub const _SC_TRACE_LOG: Enum = 184;
pub const _SC_LEVEL1_ICACHE_SIZE: Enum = 185;
pub const _SC_LEVEL1_ICACHE_ASSOC: Enum = 186;
pub const _SC_LEVEL1_ICACHE_LINESIZE: Enum = 187;
pub const _SC_LEVEL1_DCACHE_SIZE: Enum = 188;
pub const _SC_LEVEL1_DCACHE_ASSOC: Enum = 189;
pub const _SC_LEVEL1_DCACHE_LINESIZE: Enum = 190;
pub const _SC_LEVEL2_CACHE_SIZE: Enum = 191;
pub const _SC_LEVEL2_CACHE_ASSOC: Enum = 192;
pub const _SC_LEVEL2_CACHE_LINESIZE: Enum = 193;
pub const _SC_LEVEL3_CACHE_SIZE: Enum = 194;
pub const _SC_LEVEL3_CACHE_ASSOC: Enum = 195;
pub const _SC_LEVEL3_CACHE_LINESIZE: Enum = 196;
pub const _SC_LEVEL4_CACHE_SIZE: Enum = 197;
pub const _SC_LEVEL4_CACHE_ASSOC: Enum = 198;
pub const _SC_LEVEL4_CACHE_LINESIZE: Enum = 199;
// Leave room here, maybe we need a few more cache levels some day.

pub const _SC_IPV6: Enum = (_SC_LEVEL1_ICACHE_SIZE as i32 + 50) as u32;
pub const _SC_RAW_SOCKETS: Enum = 236;
pub const _SC_V7_ILP32_OFF32: Enum = 237;
pub const _SC_V7_ILP32_OFFBIG: Enum = 238;
pub const _SC_V7_LP64_OFF64: Enum = 239;
pub const _SC_V7_LPBIG_OFFBIG: Enum = 240;
pub const _SC_SS_REPL_MAX: Enum = 241;
pub const _SC_TRACE_EVENT_NAME_MAX: Enum = 242;
pub const _SC_TRACE_NAME_MAX: Enum = 243;
pub const _SC_TRACE_SYS_MAX: Enum = 244;
pub const _SC_TRACE_USER_EVENT_MAX: Enum = 245;
pub const _SC_XOPEN_STREAMS: Enum = 246;
pub const _SC_THREAD_ROBUST_PRIO_INHERIT: Enum = 247;
pub const _SC_THREAD_ROBUST_PRIO_PROTECT: Enum = 248;
