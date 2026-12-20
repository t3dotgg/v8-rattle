//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/ranges_fill.h

use crate::lib::__ranges::access::{begin, end};
use crate::src::copies::lib::__algorithm::fill_n::__fill_n_Entry_ptr_isize_Entry_0;
use crate::src::ic::stub_cache::StubCache_Entry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fill {
    pub _empty: u8,
}

impl __fill {
    #[inline]
    pub unsafe fn call_Entry_Entry_ptr_Entry_ptr(
        self,
        __first: *mut StubCache_Entry,
        __last: *mut StubCache_Entry,
        __value: *const StubCache_Entry,
    ) -> *mut StubCache_Entry {
        let n: isize = rt::ptr_diff(__last, __first);
        __fill_n_Entry_ptr_isize_Entry_0(__first, n, __value)
    }

    #[inline]
    pub unsafe fn ranges_call_Entry_Entry_array_ref_Entry_array_ref_Entry_ref_const_45_cb7c6(
        self,
        __range: *mut [StubCache_Entry; 1024],
        __value: *const StubCache_Entry,
    ) -> *mut StubCache_Entry {
        self.call_Entry_Entry_ptr_Entry_ptr(begin.call_Entry_1024(__range), end.call_Entry_1024(__range), __value)
    }

    #[inline]
    pub unsafe fn ranges_call_Entry_Entry_array_ref_Entry_array_ref_Entry_ref_const_45_6ae96(
        self,
        __range: *mut [StubCache_Entry; 4096],
        __value: *const StubCache_Entry,
    ) -> *mut StubCache_Entry {
        self.call_Entry_Entry_ptr_Entry_ptr(begin.call_Entry_4096(__range), end.call_Entry_4096(__range), __value)
    }
}

pub const fill: __fill = __fill { _empty: 0 };
