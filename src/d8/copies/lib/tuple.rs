// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::lib::tuple::{TuplePromise, get_mut_0, get_mut_1, get_mut_2_2};
use crate::lib::type_traits::TypeListPromise;
use crate::src::copies::lib::tuple::__swallow;
use crate::src::copies::lib::utility::__integer_sequence_3;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __memberwise_forward_assign(
    __dest: Ptr<TuplePromise>,
    __source: Ptr<TuplePromise>,
    p3: TypeListPromise,
    p4: __integer_sequence_3,
) {
    get_mut_0(__dest).assign(get_mut_0(__source));
    __swallow(
        Ptr::to(&mut 0),
        Ptr::to(&mut {
            get_mut_1(__dest).assign(get_mut_1(__source));
            0
        }),
        Ptr::to(&mut {
            get_mut_2_2(__dest).assign(get_mut_2_2(__source));
            0
        }),
    );
}

impl TuplePromise {
    #[inline]
    pub unsafe fn assign_move(&self, __tuple: Ptr<Self>) -> Ptr<Self> {
        __memberwise_forward_assign(self.p(), __tuple, rt::zeroed!(TypeListPromise), rt::zeroed!(__integer_sequence_3));
        self.p()
    }
}
