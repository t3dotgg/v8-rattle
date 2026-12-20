// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/perfect_forward.h

use crate::lib::__functional::bind_front::__bind_front_op;
use crate::src::copies::lib::tuple::{
    get_0_member_1189, get_0_member_bdea, get_1_member_09c8, get_1_member_df83, tuple_member_9dce, tuple_member_ac7f,
};
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalEquality, TypeCanonicalizer_CanonicalType};
use crate::src::wasm::value_type::CanonicalValueType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __perfect_forward_impl___bind_front_op_2092 {
    pub __bound_args_: tuple_member_9dce,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __perfect_forward_impl___bind_front_op_7509 {
    pub __bound_args_: tuple_member_ac7f,
}

impl __perfect_forward_impl___bind_front_op_2092 {
    #[inline]
    pub unsafe fn new_member_9a9e(
        __bound_args: *mut rt::MemberFn,
        __bound_args_2: *const TypeCanonicalizer_CanonicalEquality,
    ) -> Self {
        Self { __bound_args_: tuple_member_9dce::new_member_4e8c(__bound_args, __bound_args_2) }
    }
}

impl __perfect_forward_impl___bind_front_op_7509 {
    #[inline]
    pub unsafe fn new_member_cfd0(
        __bound_args: *mut rt::MemberFn,
        __bound_args_2: *const TypeCanonicalizer_CanonicalEquality,
    ) -> Self {
        Self { __bound_args_: tuple_member_ac7f::new_member_2faf(__bound_args, __bound_args_2) }
    }
}

impl __perfect_forward_impl___bind_front_op_2092 {
    #[inline]
    pub unsafe fn call_eb76(
        this: *mut Self,
        __args: *const TypeCanonicalizer_CanonicalType,
        __args_2: *const TypeCanonicalizer_CanonicalType,
    ) -> bool {
        rt::zeroed!(__bind_front_op).call_member_ref_4898(
            get_0_member_bdea(&raw mut (*this).__bound_args_),
            *get_1_member_09c8(&raw mut (*this).__bound_args_),
            __args,
            __args_2,
        )
    }
}

impl __perfect_forward_impl___bind_front_op_7509 {
    #[inline]
    pub unsafe fn call_8482(this: *mut Self, __args: CanonicalValueType, __args_2: CanonicalValueType) -> bool {
        rt::zeroed!(__bind_front_op).call_member_ref_a98d(
            get_0_member_1189(&raw mut (*this).__bound_args_),
            *get_1_member_df83(&raw mut (*this).__bound_args_),
            __args,
            __args_2,
        )
    }
}
