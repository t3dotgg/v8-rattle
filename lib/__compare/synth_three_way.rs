//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/synth_three_way.h

use crate::lib::__compare::ordering::strong_ordering;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda {
    pub _empty: u8,
}

impl Lambda {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_28_aacb5(this: *const Self, __t: i32, __u: i32) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_28_7435d<T: Copy>(
        this: *const Self,
        __t: *mut T,
        __u: *mut T,
    ) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }
}

// [expos.only.func]

pub const __synth_three_way: Lambda = Lambda { _empty: 0 };

pub static __synth_three_way_: rt::Const<Lambda> = rt::Const::new(__synth_three_way);
