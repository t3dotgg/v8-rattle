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
use crate::src::copies::lib::tuple::{__tuple_leaf_0_const_i8_ptr_0, __tuple_leaf_1_usize_0, __tuple_leaf_2_usize_0};

impl __tuple_leaf_0_const_i8_ptr_0 {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_0_i8_array_ref_373_12ead(__t: *const [i8; 3]) -> Self {
        Self { __value_: __t as *const i8 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_0_i8_array_ref_373_bd771(__t: *const [i8; 4]) -> Self {
        Self { __value_: __t as *const i8 }
    }
}

impl __tuple_leaf_2_usize_0 {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const usize { &raw const (*this).__value_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_109d {
    pub base___tuple_leaf_0_const_i8_ptr_0: __tuple_leaf_0_const_i8_ptr_0,
    pub base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0,
    pub base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0,
}

impl __tuple_impl_109d {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_i32___forward_args_i8_array_ref_i32_ref_i32_ref_496_e4b35(
        p1: __forward_args,
        __args: *const [i8; 3],
        __args_3: i32,
        __args_4: i32,
    ) -> Self {
        Self {
            base___tuple_leaf_0_const_i8_ptr_0:
                __tuple_leaf_0_const_i8_ptr_0::__Cr_new_i8_array_ref_0_i8_array_ref_373_12ead(__args),
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0::new_i32_0(__args_3),
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0::new_i32_0(__args_4),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_i32___forward_args_i8_array_ref_i32_ref_i32_ref_496_a7686(
        p1: __forward_args,
        __args: *const [i8; 4],
        __args_3: i32,
        __args_4: i32,
    ) -> Self {
        Self {
            base___tuple_leaf_0_const_i8_ptr_0:
                __tuple_leaf_0_const_i8_ptr_0::__Cr_new_i8_array_ref_0_i8_array_ref_373_bd771(__args),
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0::new_i32_0(__args_3),
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0::new_i32_0(__args_4),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_i32___forward_args_i8_array_ref_i32_ref_i32_ref_496_37d5f(
        p1: __forward_args,
        __args: *const [i8; 5],
        __args_3: i32,
        __args_4: i32,
    ) -> Self {
        Self {
            base___tuple_leaf_0_const_i8_ptr_0:
                __tuple_leaf_0_const_i8_ptr_0::__Cr_new_i8_array_ref_0_i8_array_ref_373_77c39(__args),
            base___tuple_leaf_1_usize_0: __tuple_leaf_1_usize_0::new_i32_0(__args_3),
            base___tuple_leaf_2_usize_0: __tuple_leaf_2_usize_0::new_i32_0(__args_4),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_const_i8_ptr_usize_usize {
    pub __base_: __tuple_impl_109d,
}

impl tuple_const_i8_ptr_usize_usize {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_i32_0_i8_array_ref_i32_ref_i32_ref_617_c3986(
        __u: *const [i8; 3],
        __u_2: i32,
        __u_3: i32,
    ) -> Self {
        Self {
            __base_:
                __tuple_impl_109d::__Cr_new_i8_array_ref_i32_i32___forward_args_i8_array_ref_i32_ref_i32_ref_496_e4b35(
                    __forward_args { _empty: 0 },
                    __u,
                    __u_2,
                    __u_3,
                ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_i32_0_i8_array_ref_i32_ref_i32_ref_617_620a2(
        __u: *const [i8; 4],
        __u_2: i32,
        __u_3: i32,
    ) -> Self {
        Self {
            __base_:
                __tuple_impl_109d::__Cr_new_i8_array_ref_i32_i32___forward_args_i8_array_ref_i32_ref_i32_ref_496_a7686(
                    __forward_args { _empty: 0 },
                    __u,
                    __u_2,
                    __u_3,
                ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_i32_0_i8_array_ref_i32_ref_i32_ref_617_eb1cf(
        __u: *const [i8; 5],
        __u_2: i32,
        __u_3: i32,
    ) -> Self {
        Self {
            __base_:
                __tuple_impl_109d::__Cr_new_i8_array_ref_i32_i32___forward_args_i8_array_ref_i32_ref_i32_ref_496_37d5f(
                    __forward_args { _empty: 0 },
                    __u,
                    __u_2,
                    __u_3,
                ),
        }
    }
}

#[inline]
pub unsafe fn get_0_const_i8_ptr_usize_usize(__t: *const tuple_const_i8_ptr_usize_usize) -> *const *const i8 {
    __tuple_leaf_0_const_i8_ptr_0::get_const(&raw const (*__t).__base_.base___tuple_leaf_0_const_i8_ptr_0)
}

#[inline]
pub unsafe fn get_1_const_i8_ptr_usize_usize(__t: *const tuple_const_i8_ptr_usize_usize) -> *const usize {
    __tuple_leaf_1_usize_0::get_const(&raw const (*__t).__base_.base___tuple_leaf_1_usize_0)
}

#[inline]
pub unsafe fn get_2_const_i8_ptr_usize_usize(__t: *const tuple_const_i8_ptr_usize_usize) -> *const usize {
    __tuple_leaf_2_usize_0::get_const(&raw const (*__t).__base_.base___tuple_leaf_2_usize_0)
}
