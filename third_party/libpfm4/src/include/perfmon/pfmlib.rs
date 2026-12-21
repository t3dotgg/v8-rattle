//
// Copyright (c) 2009 Google, Inc
// Contributed by Stephane Eranian <eranian@gmail.com>
//
// Copyright (c) 2022-2026, NVIDIA CORPORATION & AFFILIATES.
// Contributed by John Linford <jlinford@nvidia.com>
// Contributed by Thomas Makin <tmakin@nvidia.com>
//
// Based on:
// Copyright (c) 2001-2007 Hewlett-Packard Development Company, L.P.
// Contributed by Stephane Eranian <eranian@hpl.hp.com>
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
// of the Software, and to permit persons to whom the Software is furnished to do so,
// subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED,
// INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
// PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
// HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF
// CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE
// OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
//
// From third_party/libpfm4/src/include/perfmon/pfmlib.h

use rt::{Place as _, Ptr, Text as _};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum pfm_os_t {
    PFM_OS_NONE = 0,
    PFM_OS_PERF_EVENT,
    PFM_OS_PERF_EVENT_EXT,
    PFM_OS_MAX,
}

/// initialization, configuration, errors
pub unsafe fn pfm_initialize() -> i32 {
    unsafe extern "C" {
        #[link_name = "pfm_initialize"]
        fn imported() -> i32;
    }
    imported()
}

/// event encoding API
///
/// content of args depends on value of os (refer to man page)
pub unsafe fn pfm_get_os_event_encoding(p0: Ptr<i8>, p1: i32, p2: pfm_os_t, p3: Ptr<rt::c_void>) -> i32 {
    unsafe extern "C" {
        #[link_name = "pfm_get_os_event_encoding"]
        fn imported(p0: *const rt::c_void, p1: i32, p2: u32, p3: *mut rt::c_void) -> i32;
    }
    imported(p0.raw() as *const rt::c_void, p1, p2 as u32, p3.raw())
}
