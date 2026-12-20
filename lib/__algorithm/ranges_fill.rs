//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/ranges_fill.h

use crate::lib::__algorithm::fill_n::__Cr___fill_n_T_isize_T_39_d75cd;
use crate::lib::__ranges::access::{begin, end};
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
        __Cr___fill_n_T_isize_T_39_d75cd::<StubCache_Entry>(__first, n, __value)
    }

    #[inline]
    pub unsafe fn call<const N: usize>(
        self,
        __range: *mut [StubCache_Entry; N],
        __value: *const StubCache_Entry,
    ) -> *mut StubCache_Entry {
        self.call_Entry_Entry_ptr_Entry_ptr(
            begin.call::<StubCache_Entry, N>(__range),
            end.call::<StubCache_Entry, N>(__range),
            __value,
        )
    }
}

pub const fill: __fill = __fill { _empty: 0 };
