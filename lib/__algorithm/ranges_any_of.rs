//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/ranges_any_of.h

use crate::lib::__functional::identity::identity;
use crate::lib::__ranges::access::{begin, end};
use crate::src::base::vector::Vector_ValueNode_ptr;
use crate::src::copies::lib::__algorithm::any_of::__any_of_a2ca;
use crate::src::maglev::maglev_reducer::IsSmallFunction_Lambda;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __any_of {
    pub _empty: u8,
}

impl __any_of {
    #[inline]
    pub unsafe fn call_7a03(
        self,
        __range: Vector_ValueNode_ptr,
        mut __pred: IsSmallFunction_Lambda,
        mut __proj: identity,
    ) -> bool {
        __any_of_a2ca(
            begin.call_Vector_ValueNode_ptr_ref(__range),
            end.call_Vector_ValueNode_ptr_ref(__range),
            &raw mut __pred,
            &raw mut __proj,
        )
    }
}

pub const any_of: __any_of = __any_of { _empty: 0 };
