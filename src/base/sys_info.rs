// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/sys-info.cc, src/base/sys-info.h

use crate::imports::{getrlimit, sysconf};
use crate::lib::x86_64_linux_gnu::bits::confname::{_SC_NPROCESSORS_ONLN, _SC_PAGESIZE, _SC_PHYS_PAGES};
use crate::lib::x86_64_linux_gnu::bits::resource::{RLIMIT_DATA, rlimit};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfo {
    pub _empty: u8,
}

impl SysInfo {
    /// Returns the number of logical processors/core on the current machine.
    pub unsafe fn number_of_processors() -> i32 {
        let result = sysconf(_SC_NPROCESSORS_ONLN as i32); // NOLINT(runtime/int)
        if result == -1 {
            return 1;
        }
        result as i32
    }

    /// Returns the number of bytes of physical memory on the current machine.
    pub unsafe fn amount_of_physical_memory() -> isize {
        let pages = sysconf(_SC_PHYS_PAGES as i32); // NOLINT(runtime/int)
        let page_size = sysconf(_SC_PAGESIZE as i32); // NOLINT(runtime/int)
        if pages == -1 || page_size == -1 {
            return 0;
        }
        pages.wrapping_mul(page_size)
    }

    /// Returns the number of bytes of virtual memory of this process. A return
    /// value of zero means that there is no limit on the available virtual memory.
    pub unsafe fn amount_of_virtual_memory() -> isize {
        let mut rlim = rt::room!(rlimit);
        let result = getrlimit(RLIMIT_DATA as i32, rlim.p().raw());
        if result != 0 {
            return 0;
        }
        (if rlim.rlim_cur == 0xffffffffffffffff { 0usize } else { rlim.rlim_cur }) as isize
    }

    /// Returns the end of the virtual address space available to this process.
    /// Memory mappings at or above this address cannot be addressed by this
    /// process, so all pointer values will be below this value.
    /// If the virtual address space is not limited, this will return -1.
    pub unsafe fn address_space_end() -> usize {
        // We don't query POSIX rlimits here (e.g. RLIMIT_AS) as they limit the size
        // of memory mappings, but not the address space (e.g. even with a small
        // RLIMIT_AS, a process can still map pages at high addresses).
        usize::MAX
    }
}
