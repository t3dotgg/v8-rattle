//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/ranges_max_element.h

use crate::lib::__functional::identity::identity;
use crate::lib::__functional::ranges_operations::less;
use crate::lib::__ranges::access::{begin, end};
use crate::src::copies::lib::__algorithm::min_element::__min_element_Lambda_isize_ptr_9de4;
use crate::src::copies::lib::__functional::invoke::invoke_less_ref_isize_ref_isize_ref;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __max_element {
    pub _empty: u8,
}

impl __max_element {
    #[inline]
    pub unsafe fn call_isize_array_ref_identity_less(
        self,
        __r: *mut [isize; 4],
        mut __comp: less,
        __proj: identity,
    ) -> *mut isize {
        let mut comp_lhs_rhs_swapped =
            __max_element_call_isize_array_ref_identity_less_Lambda { __comp: &raw mut __comp };
        __min_element_Lambda_isize_ptr_9de4(
            begin.call_isize_4(__r),
            end.call_isize_4(__r),
            &raw mut comp_lhs_rhs_swapped,
            __proj,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __max_element_call_isize_array_ref_identity_less_Lambda {
    pub __comp: *mut less,
}

impl __max_element_call_isize_array_ref_identity_less_Lambda {
    #[inline]
    pub unsafe fn call_isize_ref_isize_ref(this: *const Self, __lhs: isize, __rhs: isize) -> bool {
        invoke_less_ref_isize_ref_isize_ref(*(*this).__comp, __rhs, __lhs)
    }
}

pub const max_element: __max_element = __max_element { _empty: 0 };
