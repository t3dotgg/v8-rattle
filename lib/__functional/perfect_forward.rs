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
use crate::lib::tuple::{
    __Cr___tuple_impl_03b83, __Cr_get_T_1086_50eef, __Cr_get_T_1086_db03f, __Cr_tuple_273e7, tuple_member_9dce,
};
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalEquality, TypeCanonicalizer_CanonicalType};
use crate::src::wasm::value_type::CanonicalValueType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __perfect_forward_impl<_BoundArgs1, T = __Cr___tuple_impl_03b83> {
    pub __bound_args_: __Cr_tuple_273e7<rt::MemberFn, _BoundArgs1, T>,
    pub _of: std::marker::PhantomData<_BoundArgs1>,
}

impl __perfect_forward_impl<*const TypeCanonicalizer_CanonicalEquality> {
    #[inline]
    pub unsafe fn new(
        __bound_args: *mut rt::MemberFn,
        __bound_args_2: *const TypeCanonicalizer_CanonicalEquality,
    ) -> Self {
        Self {
            __bound_args_: tuple_member_9dce::new_member_ref(__bound_args, __bound_args_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn call_eb76(
        this: *mut Self,
        __args: *const TypeCanonicalizer_CanonicalType,
        __args_2: *const TypeCanonicalizer_CanonicalType,
    ) -> bool {
        rt::zeroed!(__bind_front_op).call_member_ref_4898(
            __Cr_get_T_1086_50eef(&raw mut (*this).__bound_args_),
            *__Cr_get_T_1086_db03f(&raw mut (*this).__bound_args_),
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn call_8482(this: *mut Self, __args: CanonicalValueType, __args_2: CanonicalValueType) -> bool {
        rt::zeroed!(__bind_front_op).call_member_ref_a98d(
            __Cr_get_T_1086_50eef(&raw mut (*this).__bound_args_),
            *__Cr_get_T_1086_db03f(&raw mut (*this).__bound_args_),
            __args,
            __args_2,
        )
    }
}
