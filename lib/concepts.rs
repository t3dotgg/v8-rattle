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
use crate::lib::utility::exchange_2;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::copies::lib::utility::exchange;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    /// 2.3   Otherwise, if `E1` and `E2` are lvalues of the same type `T` that models...
    #[inline]
    pub unsafe fn call_i32(self, __x: *mut i32, __y: *mut i32) { *__y = exchange_2(__x, *__y); }

    #[inline]
    pub unsafe fn call_loop_info(self, __x: *mut LoopInfo, __y: *mut LoopInfo) {
        {
            let mut t = rt::room!(LoopInfo);
            exchange(&raw mut t, __x, __y);
            LoopInfo::assign_move(__y, &raw mut t);
        }
    }
}

rt::forward!(__fn as CallWithValue<i32>: call(this: Self, __x: *mut i32, __y: *mut i32) = Self::call_i32);
rt::forward!(__fn as CallWithValue<LoopInfo>: call(this: Self, __x: *mut LoopInfo, __y: *mut LoopInfo) = Self::call_loop_info);

pub const SWAP: __fn = __fn { _empty: 0 };
