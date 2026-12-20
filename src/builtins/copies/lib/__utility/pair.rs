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
use crate::lib::__utility::pair::{
    pair, pair_TNode_JSArray_1f9d, pair_TNode_Object_50ef, pair_TNode_Object_TNode_Boolean, pair_const_string_757d,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
use crate::src::codegen::tnode::TNode;
use crate::src::compiler::code_assembler::CodeAssembler_CheckedNode;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::objects::Object;

impl pair_const_string_757d {
    #[inline]
    pub unsafe fn __Cr_dtor_666f8(this: *mut Self) {
        ProfileDataFromFileInternal::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_40ae8(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_14b0a(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_14b0a(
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
        (*this).second = rt::zeroed!(ProfileDataFromFileInternal);
        ProfileDataFromFileInternal::ctor(&raw mut (*this).second);
    }
}

impl pair<*const i8, i32> {
    #[inline]
    pub unsafe fn new_const_i8_ptr_usize_0(__u1: *const i8, __u2: usize) -> Self {
        Self { first: __u1, second: __u2 as i32 }
    }
}

impl pair_TNode_JSArray_1f9d {
    #[inline]
    pub unsafe fn new_TNode_JSArray_26e2(__u1: TNode<JSArray>, __u2: TNode<FixedArray>) -> Self {
        Self { first: __u1, second: TNode::<FixedArrayBase>::new_T::<FixedArray>(__u2) }
    }
}

impl pair_TNode_Object_TNode_Boolean {
    #[inline]
    pub unsafe fn new_TNode_Object_af3d(__p: *mut pair_TNode_Object_50ef) -> Self {
        Self {
            first: (*__p).first,
            second: <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Boolean(&raw mut (*__p).second),
        }
    }
}
