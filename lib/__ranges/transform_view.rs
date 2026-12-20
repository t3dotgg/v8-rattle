// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/transform_view.h

use crate::lib::__functional::invoke::{
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_1ca6a, __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_98fe0,
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_b93e1, __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_ba51c,
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_cab9e, invoke_i32_ref,
};
use crate::lib::__ranges::access::{begin, end};
use crate::lib::__ranges::iota_view::{iota_view_i32_i32, iota_view_i32_i32___iterator};
use crate::lib::__ranges::movable_box::__movable_box;
use crate::lib::__utility::in_place::in_place;
use crate::src::maglev::maglev_ir::{
    Call, CallBuiltin_stack_args_Lambda, CallForwardVarargs, CallKnownApiFunction, CallKnownBuiltin,
    CallKnownJSFunction, CallRuntime, CallSelf, CallWithSpread_args_no_spread_Lambda, ConstInput, Construct,
    ConstructForwardVarargs, ConstructWithSpread_args_no_spread_Lambda, Input, NodeBase_inputs_Lambda_2206,
    NodeBase_inputs_Lambda_2212, VarargsNodeTMixin_args_from_to_Lambda,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct transform_view<_Fn> {
    pub __func_: __movable_box<_Fn>,
    pub __base_: iota_view_i32_i32,
}

pub type ranges_transform_view_iota_view_i32_i32_Lambda_36afc =
    transform_view<VarargsNodeTMixin_args_from_to_Lambda<4, CallKnownBuiltin>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda_0f59d =
    transform_view<VarargsNodeTMixin_args_from_to_Lambda<1, CallKnownApiFunction>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda_f3d51 =
    transform_view<VarargsNodeTMixin_args_from_to_Lambda<3, ConstructForwardVarargs>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda_e8d4e =
    transform_view<VarargsNodeTMixin_args_from_to_Lambda<1, CallRuntime>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda_c552a =
    transform_view<VarargsNodeTMixin_args_from_to_Lambda<4, CallSelf>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda_7d220 =
    transform_view<VarargsNodeTMixin_args_from_to_Lambda<3, Construct>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda_7688c =
    transform_view<VarargsNodeTMixin_args_from_to_Lambda<2, Call>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda_fa815 =
    transform_view<VarargsNodeTMixin_args_from_to_Lambda<4, CallKnownJSFunction>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda_6f327 =
    transform_view<VarargsNodeTMixin_args_from_to_Lambda<2, CallForwardVarargs>>;

impl<_Fn: Copy> transform_view<_Fn> {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: _Fn) -> Self {
        Self { __func_: __movable_box::<_Fn>::new(in_place, &raw mut __func), __base_: __base }
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> transform_view___iterator<_Fn> {
        transform_view___iterator::<_Fn>::new(this, begin.call_iota_view_i32_i32_ref((*this).__base_))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> transform_view___iterator<_Fn> {
        transform_view___iterator::<_Fn>::new(this, end.call_iota_view_i32_i32_ref((*this).__base_))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct transform_view___iterator<_Fn> {
    pub __parent_: *mut transform_view<_Fn>,
    pub __current_: iota_view_i32_i32___iterator,
}

pub type ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80 =
    transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<4, CallKnownBuiltin>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_166de =
    transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<1, CallRuntime>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626 =
    transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<2, Call>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0 =
    transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<1, CallKnownApiFunction>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95 =
    transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<3, Construct>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6 =
    transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<3, ConstructForwardVarargs>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2 =
    transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<2, CallForwardVarargs>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39 =
    transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<4, CallKnownJSFunction>>;

pub type ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867 =
    transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<4, CallSelf>>;

impl<_Fn: Copy> transform_view___iterator<_Fn> {
    #[inline]
    pub unsafe fn new(__parent: *mut transform_view<_Fn>, __current: iota_view_i32_i32___iterator) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_inc(&raw mut (*this).__current_);
        this
    }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_dec(&raw mut (*this).__current_);
        this
    }
}

impl transform_view___iterator<CallBuiltin_stack_args_Lambda> {
    #[inline]
    pub unsafe fn ranges_op_deref_const_024fd(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_98fe0(
            __movable_box::<CallBuiltin_stack_args_Lambda>::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl transform_view___iterator<CallWithSpread_args_no_spread_Lambda> {
    #[inline]
    pub unsafe fn ranges_op_deref_const_1564e(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_b93e1(
            __movable_box::<CallWithSpread_args_no_spread_Lambda>::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl transform_view___iterator<ConstructWithSpread_args_no_spread_Lambda> {
    #[inline]
    pub unsafe fn ranges_op_deref_const_97f99(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_1ca6a(
            __movable_box::<ConstructWithSpread_args_no_spread_Lambda>::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl transform_view___iterator<NodeBase_inputs_Lambda_2206> {
    #[inline]
    pub unsafe fn ranges_op_deref_const_27c54(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_cab9e(
            __movable_box::<NodeBase_inputs_Lambda_2206>::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl transform_view___iterator<NodeBase_inputs_Lambda_2212> {
    #[inline]
    pub unsafe fn ranges_op_deref_const_433e7(self) -> ConstInput {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_ba51c(
            __movable_box::<NodeBase_inputs_Lambda_2212>::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl<const N: usize, T: Copy> transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<N, T>> {
    #[inline]
    pub unsafe fn ranges_op_deref_const_09d0d<const M: usize>(self) -> Input {
        invoke_i32_ref::<N, T, M>(
            __movable_box::<VarargsNodeTMixin_args_from_to_Lambda<N, T>>::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

#[inline]
pub unsafe fn op_eq<_Fn: Copy>(__x: transform_view___iterator<_Fn>, __y: transform_view___iterator<_Fn>) -> bool {
    crate::lib::__ranges::iota_view::op_eq(__x.__current_, __y.__current_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    #[inline]
    pub unsafe fn call<_Fn: Copy>(self, __range: iota_view_i32_i32, __f: *mut _Fn) -> transform_view<_Fn> {
        transform_view::<_Fn>::new(__range, *__f)
    }
}

pub const transform: __fn = __fn { _empty: 0 };
