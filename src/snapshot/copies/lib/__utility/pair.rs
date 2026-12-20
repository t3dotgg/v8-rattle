//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{pair, pair_const_string_i32};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::list::list_RootIndex;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173};

impl pair<u32, list_RootIndex> {
    #[inline]
    pub unsafe fn __Cr_dtor_231b7(this: *mut Self) { list_RootIndex::__Cr_dtor_abdb5(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn ctor_u32_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const u32>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::ctor_u32_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn ctor_u32_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const u32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const u32>(__first_args);
        list_RootIndex::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_i32 {
    #[inline]
    pub unsafe fn ctor_const_i8_ptr_i32_0(this: *mut Self, __p: *mut pair<*const i8, i32>) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, (*__p).first, rt::zeroed!(allocator<i8>));
        (*this).second = (*__p).second;
    }
}
