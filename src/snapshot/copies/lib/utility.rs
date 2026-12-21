//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::tuple::{get_mut_tuple_ref_2, tuple_0, tuple_1};
use crate::lib::utility::{PairU32ConstRootIndex, __integer_sequence, __integer_sequence_0, piecewise_construct_t};
use rt::{Place as _, Ptr, Text as _};

impl PairU32ConstRootIndex {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy::<()>(); }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<u32>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        self.m().first = *get_mut_tuple_ref_2(__first_args);
        self.second.construct();
    }
}
