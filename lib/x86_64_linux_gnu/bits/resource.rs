// Bit values & structures for resource limits.  Linux version.
// Copyright (C) 1994-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/resource.h

// Kinds of resource limit.
pub type __rlimit_resource = u32;
pub const RLIMIT_CPU: __rlimit_resource = 0;
pub const RLIMIT_FSIZE: __rlimit_resource = 1;
pub const RLIMIT_DATA: __rlimit_resource = 2;
pub const RLIMIT_STACK: __rlimit_resource = 3;
pub const RLIMIT_CORE: __rlimit_resource = 4;
pub const __RLIMIT_RSS: __rlimit_resource = 5;
pub const RLIMIT_NOFILE: __rlimit_resource = 7;
pub const __RLIMIT_OFILE: __rlimit_resource = RLIMIT_NOFILE;
pub const RLIMIT_AS: __rlimit_resource = 9;
pub const __RLIMIT_NPROC: __rlimit_resource = 6;
pub const __RLIMIT_MEMLOCK: __rlimit_resource = 8;
pub const __RLIMIT_LOCKS: __rlimit_resource = 10;
pub const __RLIMIT_SIGPENDING: __rlimit_resource = 11;
pub const __RLIMIT_MSGQUEUE: __rlimit_resource = 12;
pub const __RLIMIT_NICE: __rlimit_resource = 13;
pub const __RLIMIT_RTPRIO: __rlimit_resource = 14;
pub const __RLIMIT_RTTIME: __rlimit_resource = 15;
pub const __RLIMIT_NLIMITS: __rlimit_resource = 16;
pub const __RLIM_NLIMITS: __rlimit_resource = __RLIMIT_NLIMITS;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct rlimit {
    // The current (soft) limit.
    pub rlim_cur: usize,
    // The hard limit.
    pub rlim_max: usize,
}

// Whose usage statistics do you want?
pub type __rusage_who = i32;
pub const RUSAGE_SELF: __rusage_who = 0;
pub const RUSAGE_CHILDREN: __rusage_who = -1;
pub const RUSAGE_THREAD: __rusage_who = 1;

// The type of the WHICH argument to `getpriority' and `setpriority',
// indicating what flavor of entity the WHO argument specifies.
pub type __priority_which = u32;
pub const PRIO_PROCESS: __priority_which = 0;
pub const PRIO_PGRP: __priority_which = 1;
pub const PRIO_USER: __priority_which = 2;
