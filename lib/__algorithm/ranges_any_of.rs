//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/ranges_any_of.h

use crate::lib::__algorithm::any_of::__any_of_a2ca;
use crate::lib::__functional::identity::identity;
use crate::lib::__ranges::access::{begin, end};
use crate::src::base::vector::base_Vector_02473;
use crate::src::maglev::maglev_ir::ValueNode;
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
        __range: base_Vector_02473<*mut ValueNode>,
        mut __pred: IsSmallFunction_Lambda,
        __proj: identity,
    ) -> bool {
        __any_of_a2ca(
            begin.call_Vector_ValueNode_ptr_ref(__range),
            end.call_Vector_ValueNode_ptr_ref(__range),
            &raw mut __pred,
            __proj,
        )
    }
}

pub const any_of: __any_of = __any_of { _empty: 0 };
