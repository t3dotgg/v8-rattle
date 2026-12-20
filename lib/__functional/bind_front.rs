// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/bind_front.h

use crate::lib::__functional::perfect_forward::{
    __perfect_forward_impl___bind_front_op_2092, __perfect_forward_impl___bind_front_op_7509,
};
use crate::src::copies::lib::__functional::invoke::{invoke_member_ref_535d, invoke_member_ref_f65a};
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalEquality, TypeCanonicalizer_CanonicalType};
use crate::src::wasm::value_type::CanonicalValueType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bind_front_op {
    pub _empty: u8,
}

impl __bind_front_op {
    #[inline]
    pub unsafe fn call_member_ref_4898(
        self,
        __args: *mut rt::MemberFn,
        __args_2: *const TypeCanonicalizer_CanonicalEquality,
        __args_3: *const TypeCanonicalizer_CanonicalType,
        __args_4: *const TypeCanonicalizer_CanonicalType,
    ) -> bool {
        invoke_member_ref_f65a(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn call_member_ref_a98d(
        self,
        __args: *mut rt::MemberFn,
        __args_2: *const TypeCanonicalizer_CanonicalEquality,
        __args_3: CanonicalValueType,
        __args_4: CanonicalValueType,
    ) -> bool {
        invoke_member_ref_535d(__args, __args_2, __args_3, __args_4)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bind_front_t_member_448a {
    pub base: __perfect_forward_impl___bind_front_op_2092,
}

impl __bind_front_t_member_448a {
    #[inline]
    pub unsafe fn new(p1: *mut rt::MemberFn, p2: *const TypeCanonicalizer_CanonicalEquality) -> Self {
        Self { base: __perfect_forward_impl___bind_front_op_2092::new_member_9a9e(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bind_front_t_member_4648 {
    pub base: __perfect_forward_impl___bind_front_op_7509,
}

impl __bind_front_t_member_4648 {
    #[inline]
    pub unsafe fn new(p1: *mut rt::MemberFn, p2: *const TypeCanonicalizer_CanonicalEquality) -> Self {
        Self { base: __perfect_forward_impl___bind_front_op_7509::new_member_cfd0(p1, p2) }
    }
}

#[inline]
pub unsafe fn bind_front_member_5c18(
    __f: *mut rt::MemberFn,
    __args: *const TypeCanonicalizer_CanonicalEquality,
) -> __bind_front_t_member_448a {
    __bind_front_t_member_448a::new(__f, __args)
}

#[inline]
pub unsafe fn bind_front_member_bf5a(
    __f: *mut rt::MemberFn,
    __args: *const TypeCanonicalizer_CanonicalEquality,
) -> __bind_front_t_member_4648 {
    __bind_front_t_member_4648::new(__f, __args)
}
