//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h

use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::src::builtins::copies::lib::__optional::optional::{optional_TNode_JSAny, optional_TNode_Smi};
use crate::src::codegen::tnode::TNode_JSAny;

#[inline]
pub unsafe fn op_eq_TNode_Smi(__x: optional_TNode_Smi, p2: nullopt_t) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_ne_TNode_JSAny_TNode_JSAny_0(__x: *const optional_TNode_JSAny, __v: *const TNode_JSAny) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return (*optional_TNode_JSAny::op_deref(__x)).to_Node_ptr() != (*__v).to_Node_ptr();
    }
    true
}
