//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::lib::tree::TreeIteratorBool;
use crate::lib::utility::{PairObject, __priority_tag_1, pair};
use crate::src::codegen::tnode::TNode;
use crate::src::compiler::code_assembler::CodeAssemblerCheckedNode;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;

impl pair<*const i8, i32> {
    #[inline]
    pub unsafe fn with_u1_str(__u1: *const i8, __u2: usize) -> Self { Self { first: __u1, second: __u2 as i32 } }
}

impl pair<TNode<Object>, TNode<Boolean>> {
    #[inline]
    pub unsafe fn from_pair(__p: *mut PairObject) -> Self {
        Self { first: (*__p).first, second: CodeAssemblerCheckedNode::to_t_node(&raw mut (*__p).second) }
    }
}

pub unsafe fn __try_key_extraction_impl(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const pair<usize, usize>, *mut pair<pair<usize, usize>, bool>) -> pair<TreeIteratorBool, bool>
    + Copy,
    p3: impl Fn(*mut pair<pair<usize, usize>, bool>) -> pair<TreeIteratorBool, bool> + Copy,
    __arg: *mut pair<pair<usize, usize>, bool>,
) -> pair<TreeIteratorBool, bool> {
    __with_key(&raw const (*__arg).first, __arg)
}
