//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__concepts/swappable.h

use crate::lib::__utility::exchange::__Cr_exchange_T_T_42_637ed;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::copies::lib::__utility::exchange::exchange_LoopInfo_LoopInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    /// 2.3   Otherwise, if `E1` and `E2` are lvalues of the same type `T` that models...
    #[inline]
    pub unsafe fn call_i32(self, __x: *mut i32, __y: *mut i32) { *__y = __Cr_exchange_T_T_42_637ed::<i32>(__x, *__y); }

    #[inline]
    pub unsafe fn call_LoopInfo(self, __x: *mut LoopInfo, __y: *mut LoopInfo) {
        {
            let mut t_1 = rt::room!(LoopInfo);
            exchange_LoopInfo_LoopInfo(&raw mut t_1, __x, __y);
            LoopInfo::op_assign(__y, &raw mut t_1);
        }
    }
}

pub const swap: __fn = __fn { _empty: 0 };
