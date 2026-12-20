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

use crate::lib::tuple::{__Cr___tuple_leaf_ee905, tuple_const_i8_ptr_usize_usize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_109d {
    pub base___tuple_leaf_0_const_i8_ptr_0: __Cr___tuple_leaf_ee905<0, *const i8>,
    pub base___tuple_leaf_1_usize_0: __Cr___tuple_leaf_ee905<1, usize>,
    pub base___tuple_leaf_2_usize_0: __Cr___tuple_leaf_ee905<2, usize>,
}

#[inline]
pub unsafe fn get_0_const_i8_ptr_usize_usize(__t: *const tuple_const_i8_ptr_usize_usize) -> *const *const i8 {
    __Cr___tuple_leaf_ee905::<0, *const i8>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_0_const_i8_ptr_0,
    )
}

#[inline]
pub unsafe fn get_1_const_i8_ptr_usize_usize(__t: *const tuple_const_i8_ptr_usize_usize) -> *const usize {
    __Cr___tuple_leaf_ee905::<1, usize>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_1_usize_0)
}

#[inline]
pub unsafe fn get_2_const_i8_ptr_usize_usize(__t: *const tuple_const_i8_ptr_usize_usize) -> *const usize {
    __Cr___tuple_leaf_ee905::<2, usize>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_2_usize_0)
}
