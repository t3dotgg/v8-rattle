// Define struct rusage.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/types/struct_rusage.h

use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;

// Structure which says how much of each resource has been used.  If
// the system does not keep track of a particular value, the struct
// field is always zero.

/// The purpose of all the unions is to have the kernel-compatible layout
/// while keeping the API type as 'long int', and among machines where
/// __syscall_slong_t is not 'long int', this only does the right thing
/// for little-endian ones, like x32.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct rusage {
    /// Total amount of user time used.
    pub ru_utime: timeval,
    /// Total amount of system time used.
    pub ru_stime: timeval,
    pub ru_maxrss: isize,
    pub ru_ixrss: isize,
    pub ru_idrss: isize,
    pub ru_isrss: isize,
    pub ru_minflt: isize,
    pub ru_majflt: isize,
    pub ru_nswap: isize,
    pub ru_inblock: isize,
    pub ru_oublock: isize,
    pub ru_msgsnd: isize,
    pub ru_msgrcv: isize,
    pub ru_nsignals: isize,
    pub ru_nvcsw: isize,
    pub ru_nivcsw: isize,
}

impl rusage {
    #[inline(always)]
    pub unsafe fn __ru_maxrss_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(32) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_ixrss_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(40) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_idrss_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(48) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_isrss_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(56) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_minflt_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(64) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_majflt_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(72) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_nswap_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(80) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_inblock_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(88) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_oublock_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(96) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_msgsnd_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(104) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_msgrcv_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(112) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_nsignals_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(120) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_nvcsw_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(128) as *mut isize }

    #[inline(always)]
    pub unsafe fn __ru_nivcsw_word(&self) -> *mut isize { (&raw const *self as *mut u8).add(136) as *mut isize }
}
