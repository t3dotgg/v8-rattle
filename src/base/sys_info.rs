// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/sys-info.cc, src/base/sys-info.h

use crate::imports::{getrlimit, sysconf};
use crate::lib::x86_64_linux_gnu::bits::confname::{_SC_NPROCESSORS_ONLN, _SC_PAGESIZE, _SC_PHYS_PAGES};
use crate::lib::x86_64_linux_gnu::bits::resource::{RLIMIT_DATA, rlimit};

impl SysInfo {
    // static
    pub unsafe fn NumberOfProcessors() -> i32 {
        let result = sysconf(_SC_NPROCESSORS_ONLN as i32);
        if result == -1 {
            return 1;
        }
        result as i32
    }

    // static
    pub unsafe fn AmountOfPhysicalMemory() -> isize {
        let pages = sysconf(_SC_PHYS_PAGES as i32);
        let page_size = sysconf(_SC_PAGESIZE as i32);
        if pages == -1 || page_size == -1 {
            return 0;
        }
        pages.wrapping_mul(page_size)
    }

    // static
    pub unsafe fn AmountOfVirtualMemory() -> isize {
        let mut rlim = rt::room!(rlimit);
        let result = getrlimit(RLIMIT_DATA as i32, &raw mut rlim);
        if result != 0 {
            return 0;
        }
        (if rlim.rlim_cur == 0xffffffffffffffff { 0usize } else { rlim.rlim_cur }) as isize
    }

    // static
    pub unsafe fn AddressSpaceEnd() -> usize {
        // We don't query POSIX rlimits here (e.g. RLIMIT_AS) as they limit the size
        // of memory mappings, but not the address space (e.g. even with a small
        // RLIMIT_AS, a process can still map pages at high addresses).
        usize::MAX
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfo {
    pub _empty: u8,
}
