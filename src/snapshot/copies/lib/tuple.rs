// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::lib::tuple::__forward_args;
use crate::src::roots::roots::RootIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_RootIndex_ref_0 {
    pub __value_: *mut RootIndex,
}

impl __tuple_leaf_0_RootIndex_ref_0 {
    #[inline]
    pub unsafe fn new_RootIndex_0(__t: *mut RootIndex) -> Self { Self { __value_: __t } }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut RootIndex { (*this).__value_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_602a {
    pub base: __tuple_leaf_0_RootIndex_ref_0,
}

impl __tuple_impl_602a {
    #[inline]
    pub unsafe fn new_RootIndex(p1: __forward_args, __args: *mut RootIndex) -> Self {
        Self { base: __tuple_leaf_0_RootIndex_ref_0::new_RootIndex_0(__args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_RootIndex_ref {
    pub __base_: __tuple_impl_602a,
}

impl tuple_RootIndex_ref {
    #[inline]
    pub unsafe fn new_RootIndex_0(__u: *mut RootIndex) -> Self {
        Self { __base_: __tuple_impl_602a::new_RootIndex(__forward_args { _empty: 0 }, __u) }
    }
}

#[inline]
pub unsafe fn get_0_RootIndex_ref(__t: *mut tuple_RootIndex_ref) -> *mut RootIndex {
    __tuple_leaf_0_RootIndex_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn forward_as_tuple_RootIndex(__t: *mut RootIndex) -> tuple_RootIndex_ref {
    tuple_RootIndex_ref::new_RootIndex_0(__t)
}
