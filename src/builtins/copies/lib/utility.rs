//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::utility::{PairObjectTNodeBoolean, PairObjectTNodeObjectCheckedNode, pair};
use crate::src::compiler::code_assembler::CodeAssemblerCheckedNode;
use crate::src::objects::objects::Object;

impl pair<*const i8, i32> {
    #[inline]
    pub unsafe fn with_u1_str(__u1: *const i8, __u2: usize) -> Self { Self { first: __u1, second: __u2 as i32 } }
}

impl PairObjectTNodeBoolean {
    #[inline]
    pub unsafe fn from_pair_move_object(__p: *mut PairObjectTNodeObjectCheckedNode) -> Self {
        Self {
            first: (*__p).first,
            second: <CodeAssemblerCheckedNode<Object, true>>::to_boolean_t_node(&raw mut (*__p).second),
        }
    }
}
