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

use crate::lib::__functional::invoke::{invoke_member_ref_535d, invoke_member_ref_f65a};
use crate::lib::__functional::perfect_forward::__perfect_forward_impl;
use crate::lib::tuple::__Cr___tuple_impl_03b83;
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
pub struct __bind_front_t<_BoundArgs0, T> {
    pub base: __perfect_forward_impl<_BoundArgs0, T>,
    pub _of: std::marker::PhantomData<_BoundArgs0>,
}

impl __bind_front_t<*const TypeCanonicalizer_CanonicalEquality, __Cr___tuple_impl_03b83> {
    #[inline]
    pub unsafe fn new_CanonicalEquality_ptr_ref(
        p1: *mut rt::MemberFn,
        p2: *const TypeCanonicalizer_CanonicalEquality,
    ) -> Self {
        Self {
            base: __perfect_forward_impl::<*const TypeCanonicalizer_CanonicalEquality, __Cr___tuple_impl_03b83>::new(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

#[inline]
pub unsafe fn bind_front(
    __f: *mut rt::MemberFn,
    __args: *const TypeCanonicalizer_CanonicalEquality,
) -> __bind_front_t<*const TypeCanonicalizer_CanonicalEquality, __Cr___tuple_impl_03b83> {
    __bind_front_t::<*const TypeCanonicalizer_CanonicalEquality, __Cr___tuple_impl_03b83>::new_CanonicalEquality_ptr_ref(
        __f, __args,
    )
}
