//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/ranges_min_element.h

use crate::lib::__functional::identity::identity;
use crate::lib::__functional::ranges_operations::less;
use crate::lib::__ranges::access::{begin, end};
use crate::src::copies::lib::__algorithm::min_element::__min_element_less_isize_ptr_3872;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __min_element {
    pub _empty: u8,
}

impl __min_element {
    #[inline]
    pub unsafe fn call_isize_array_ref_identity_less(
        self,
        __r: *mut [isize; 4],
        __comp: less,
        __proj: identity,
    ) -> *mut isize {
        __min_element_less_isize_ptr_3872(begin.call::<isize, 4>(__r), end.call::<isize, 4>(__r), __comp, __proj)
    }
}

pub const min_element: __min_element = __min_element { _empty: 0 };
