//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::codegen::tnode::TNode;
use crate::src::objects::union::JSAny;

#[inline]
pub unsafe fn op_ne_TNode_JSAny_TNode_JSAny_0(
    __x: *const __Cr_optional_15d95<TNode<JSAny>>,
    __v: *const TNode<JSAny>,
) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return (*__Cr_optional_15d95::<TNode<JSAny>>::__Cr_op_deref_const_d5249(__x)).to_Node_ptr()
            != (*__v).to_Node_ptr();
    }
    true
}
