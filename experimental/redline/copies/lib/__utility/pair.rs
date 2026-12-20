//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::engine::fuzzer::Fuzzer_SignatureInfo;
use crate::experimental::redline::mutators::explore::Action;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{
    pair, pair_const_string_Action, pair_const_string_const_string, pair_const_string_map_string_usize,
    pair_const_string_vector_Hit, pair_const_string_view_BindingInfo, pair_string_JsonValue,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::vector_Hit;
use crate::lib::map::map_string_usize;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_c4d50};

impl pair_const_string_Action {
    #[inline]
    pub unsafe fn __Cr_dtor_34bdb(this: *mut Self) {
        Action::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_47a90(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_ed2de(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_ed2de(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        Action::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_map_string_usize {
    #[inline]
    pub unsafe fn __Cr_dtor_a5052(this: *mut Self) {
        map_string_usize::__Cr_dtor_10063(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_bac97(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_3c923(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_3c923(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        map_string_usize::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_vector_Hit {
    #[inline]
    pub unsafe fn __Cr_dtor_a2ff9(this: *mut Self) {
        vector_Hit::__Cr_dtor_2beac(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_80b83(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_fd564(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_fd564(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        (*this).second = vector_Hit::new();
    }
}

impl pair_const_string_view_BindingInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_705e9(this: *mut Self) { BindingInfo::dtor(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn new_string_view_ref_BindingInfo_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_view_ref_c4d50,
        mut __second_args: __Cr_tuple_39ed7<*mut BindingInfo>,
    ) -> Self {
        Self::new_string_view_ref_b0db(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }

    #[inline]
    pub unsafe fn new_string_view_ref_b0db(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_view_ref_c4d50,
        __second_args: *mut __Cr_tuple_39ed7<*mut BindingInfo>,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut basic_string_view<i8, char_traits_i8>>(__first_args),
            second: BindingInfo::new_BindingInfo_ref(__Cr_get_T_1086_dd313::<*mut BindingInfo>(__second_args)),
        }
    }
}

impl pair<usize, Fuzzer_SignatureInfo> {
    #[inline]
    pub unsafe fn __Cr_dtor_85bb3(this: *mut Self) { Fuzzer_SignatureInfo::dtor(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn ctor_usize_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const usize>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::ctor_usize_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn ctor_usize_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const usize>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const usize>(__first_args);
        Fuzzer_SignatureInfo::ctor(&raw mut (*this).second);
    }
}

impl pair_string_JsonValue {
    #[inline]
    pub unsafe fn __Cr_dtor_c2212(this: *mut Self) {
        JsonValue::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_pair_string_JsonValue_ref_9fda3(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        JsonValue::redline_ctor_JsonValue_ref_034e9(&raw mut (*this).second, &raw const (*p1).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_pair_string_JsonValue_ref_bed9e(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        JsonValue::redline_ctor_JsonValue_ref_db0df(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_string_JsonValue_0_string_ref(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *mut JsonValue,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        JsonValue::redline_ctor_JsonValue_ref_db0df(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn op_assign_pair_string_JsonValue_ref(this: *mut Self, __p: *const Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).first, &raw const (*__p).first);
        JsonValue::redline_op_assign_JsonValue_ref_4cc56(&raw mut (*this).second, &raw const (*__p).second);
        this
    }
}

impl pair_const_string_const_string {
    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_string_ref_0_i8_array_ref_string_ref_155_a9099(
        this: *mut Self,
        __u1: *const [i8; 7],
        __u2: *const basic_string<i8>,
    ) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_string_ref_0_i8_array_ref_string_ref_155_2ddeb(
        this: *mut Self,
        __u1: *const [i8; 9],
        __u2: *mut basic_string<i8>,
    ) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_string_ref_0_string_ref_string_ref_155_6f193(
        this: *mut Self,
        __u1: *const basic_string<i8>,
        __u2: *mut basic_string<i8>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_string_ref_string_0(
        this: *mut Self,
        __u1: *const basic_string<i8>,
        __u2: *mut basic_string<i8>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_ee84e(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_87669(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_pair_string_string_ref_21d8c(this: *mut Self, __p: *const Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).first, &raw const (*__p).first);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).second, &raw const (*__p).second);
        this
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_87669(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__first_args),
        );
        <basic_string<i8>>::ctor(&raw mut (*this).second);
    }
}

impl pair<u32, u8> {
    #[inline]
    pub unsafe fn __Cr_new_i32_i32_0_i32_ref_i32_ref_155_b6240(__u1: i32, __u2: i32) -> Self {
        Self { first: __u1 as u32, second: __u2 as u8 }
    }
}
