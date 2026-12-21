//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__concepts/swappable.h

use crate::lib::iterator::CallWithValue;
use crate::lib::utility::{exchange, exchange_2, exchange_move};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::UsedNode;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    /// 2.3   Otherwise, if `E1` and `E2` are lvalues of the same type `T` that models...
    #[inline]
    pub unsafe fn call_i32(self, __x: Ptr<i32>, __y: Ptr<i32>) { *__y.m() = exchange_2(__x, *__y); }

    #[inline]
    pub unsafe fn call_loop_info(self, __x: Ptr<LoopInfo>, __y: Ptr<LoopInfo>) {
        let mut t = rt::room!(LoopInfo);
        __y.assign_move({
            exchange_move(t.p(), __x, __y);
            t.p()
        });
    }

    #[inline]
    pub unsafe fn call_used_node(self, __x: Ptr<UsedNode>, __y: Ptr<UsedNode>) { *__y.m() = exchange(__x, __y); }
}

rt::forward!(__fn as CallWithValue<i32>: call(self, __x: Ptr<i32>, __y: Ptr<i32>) = Self::call_i32);
rt::forward!(__fn as CallWithValue<LoopInfo>: call(self, __x: Ptr<LoopInfo>, __y: Ptr<LoopInfo>) = Self::call_loop_info);
rt::forward!(__fn as CallWithValue<UsedNode>: call(self, __x: Ptr<UsedNode>, __y: Ptr<UsedNode>) = Self::call_used_node);

pub const SWAP: __fn = __fn { _empty: 0 };
