// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/movable_box.h

use crate::lib::__utility::in_place::in_place_t;
use crate::src::maglev::maglev_ir::{
    Call, CallForwardVarargs, CallKnownApiFunction, CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf,
    Construct, ConstructForwardVarargs, VarargsNodeTMixin_args_from_to_Lambda,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __movable_box_holder<_Tp> {
    pub __val_: _Tp,
}

pub type ranges___movable_box_holder_Lambda_3bf72 =
    __movable_box_holder<VarargsNodeTMixin_args_from_to_Lambda<4, CallKnownBuiltin>>;

pub type ranges___movable_box_holder_Lambda_d10a0 =
    __movable_box_holder<VarargsNodeTMixin_args_from_to_Lambda<3, Construct>>;

pub type ranges___movable_box_holder_Lambda_3a411 =
    __movable_box_holder<VarargsNodeTMixin_args_from_to_Lambda<4, CallSelf>>;

pub type ranges___movable_box_holder_Lambda_942c9 =
    __movable_box_holder<VarargsNodeTMixin_args_from_to_Lambda<1, CallRuntime>>;

pub type ranges___movable_box_holder_Lambda_0f518 =
    __movable_box_holder<VarargsNodeTMixin_args_from_to_Lambda<1, CallKnownApiFunction>>;

pub type ranges___movable_box_holder_Lambda_11a25 =
    __movable_box_holder<VarargsNodeTMixin_args_from_to_Lambda<3, ConstructForwardVarargs>>;

pub type ranges___movable_box_holder_Lambda_d5ebd =
    __movable_box_holder<VarargsNodeTMixin_args_from_to_Lambda<2, Call>>;

pub type ranges___movable_box_holder_Lambda_2cb8c =
    __movable_box_holder<VarargsNodeTMixin_args_from_to_Lambda<4, CallKnownJSFunction>>;

pub type ranges___movable_box_holder_Lambda_8694a =
    __movable_box_holder<VarargsNodeTMixin_args_from_to_Lambda<2, CallForwardVarargs>>;

impl<_Tp: Copy> __movable_box_holder<_Tp> {
    #[inline]
    pub unsafe fn new(p1: in_place_t, __args: *mut _Tp) -> Self { Self { __val_: *__args } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __movable_box<_Tp> {
    pub __holder_: __movable_box_holder<_Tp>,
}

pub type ranges___movable_box_Lambda_27e4f =
    __movable_box<VarargsNodeTMixin_args_from_to_Lambda<3, ConstructForwardVarargs>>;

pub type ranges___movable_box_Lambda_a7e33 =
    __movable_box<VarargsNodeTMixin_args_from_to_Lambda<4, CallKnownJSFunction>>;

pub type ranges___movable_box_Lambda_4a4c7 = __movable_box<VarargsNodeTMixin_args_from_to_Lambda<4, CallSelf>>;

pub type ranges___movable_box_Lambda_2265e = __movable_box<VarargsNodeTMixin_args_from_to_Lambda<1, CallRuntime>>;

pub type ranges___movable_box_Lambda_03e39 =
    __movable_box<VarargsNodeTMixin_args_from_to_Lambda<2, CallForwardVarargs>>;

pub type ranges___movable_box_Lambda_d8c32 =
    __movable_box<VarargsNodeTMixin_args_from_to_Lambda<1, CallKnownApiFunction>>;

pub type ranges___movable_box_Lambda_68f0c = __movable_box<VarargsNodeTMixin_args_from_to_Lambda<2, Call>>;

pub type ranges___movable_box_Lambda_7abea = __movable_box<VarargsNodeTMixin_args_from_to_Lambda<3, Construct>>;

pub type ranges___movable_box_Lambda_ddf19 = __movable_box<VarargsNodeTMixin_args_from_to_Lambda<4, CallKnownBuiltin>>;

impl<_Tp: Copy> __movable_box<_Tp> {
    #[inline]
    pub unsafe fn new(__inplace: in_place_t, __args: *mut _Tp) -> Self {
        Self { __holder_: __movable_box_holder::<_Tp>::new(__inplace, __args) }
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut _Tp { &raw mut (*this).__holder_.__val_ }
}
