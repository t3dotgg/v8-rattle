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
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn __ru_maxrss_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_maxrss as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_ixrss_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_ixrss as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_idrss_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_idrss as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_isrss_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_isrss as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_minflt_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_minflt as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_majflt_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_majflt as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_nswap_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_nswap as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_inblock_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_inblock as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_oublock_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_oublock as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_msgsnd_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_msgsnd as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_msgrcv_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_msgrcv as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_nsignals_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_nsignals as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_nvcsw_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_nvcsw as *mut isize) }

    #[inline(always)]
    pub unsafe fn __ru_nivcsw_word(&self) -> Ptr<isize> { Ptr::new(&raw const self.ru_nivcsw as *mut isize) }
}
