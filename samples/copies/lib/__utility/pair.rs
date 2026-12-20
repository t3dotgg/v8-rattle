//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{pair_const_string_string, pair_string_string};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::copies::lib::tuple::__Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51;

impl pair_string_string {
    #[inline]
    pub unsafe fn ctor_const_string_string_0(this: *mut Self, __p: *const pair_const_string_string) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*__p).first);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, &raw const (*__p).second);
    }
}

impl pair_const_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_1b98c(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_8faca(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_8faca(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__first_args),
        );
        string::ctor(&raw mut (*this).second);
    }
}
