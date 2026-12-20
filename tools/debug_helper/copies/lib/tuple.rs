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

use crate::lib::tuple::{__Cr___tuple_leaf_0_usize_ref_0_0486f, __forward_args, __tuple_leaf_0_usize_0};
use crate::src::copies::lib::__utility::integer_sequence::__integer_sequence_usize_0_1_2;
use crate::src::copies::lib::tuple::__swallow_i32_i32_i32;
use crate::tools::debug_helper::copies::lib::__type_traits::type_list::__type_list_usize_isize_isize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_isize_ref_0 {
    pub __value_: *mut isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_isize_0 {
    pub __value_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_2_isize_ref_0 {
    pub __value_: *mut isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_2_isize_0 {
    pub __value_: isize,
}

impl __tuple_leaf_0_usize_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __value_: 0 } }
}

impl __tuple_leaf_1_isize_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __value_: 0 } }
}

impl __tuple_leaf_2_isize_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __value_: 0 } }
}

impl __tuple_leaf_0_usize_0 {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_0_usize_ref_373_39646(__t: usize) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_isize_ref_0 {
    #[inline]
    pub unsafe fn new_isize_ref_0(__t: *mut isize) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_isize_0 {
    #[inline]
    pub unsafe fn new_isize_ref_0(__t: isize) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_2_isize_ref_0 {
    #[inline]
    pub unsafe fn new_isize_ref_0(__t: *mut isize) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_2_isize_0 {
    #[inline]
    pub unsafe fn new_isize_ref_0(__t: isize) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_isize_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut isize { (*this).__value_ }
}

impl __tuple_leaf_1_isize_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut isize { &raw mut (*this).__value_ }
}

impl __tuple_leaf_2_isize_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut isize { (*this).__value_ }
}

impl __tuple_leaf_2_isize_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut isize { &raw mut (*this).__value_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_0448 {
    pub base___tuple_leaf_0_usize_ref_0: __Cr___tuple_leaf_0_usize_ref_0_0486f,
    pub base___tuple_leaf_1_isize_ref_0: __tuple_leaf_1_isize_ref_0,
    pub base___tuple_leaf_2_isize_ref_0: __tuple_leaf_2_isize_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_a571 {
    pub base___tuple_leaf_0_usize_0: __tuple_leaf_0_usize_0,
    pub base___tuple_leaf_1_isize_0: __tuple_leaf_1_isize_0,
    pub base___tuple_leaf_2_isize_0: __tuple_leaf_2_isize_0,
}

impl __tuple_impl_a571 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base___tuple_leaf_0_usize_0: __tuple_leaf_0_usize_0::new(),
            base___tuple_leaf_1_isize_0: __tuple_leaf_1_isize_0::new(),
            base___tuple_leaf_2_isize_0: __tuple_leaf_2_isize_0::new(),
        }
    }
}

impl __tuple_impl_0448 {
    #[inline]
    pub unsafe fn new_usize_ref_isize_ref_isize_ref(
        p1: __forward_args,
        __args: *mut usize,
        __args_3: *mut isize,
        __args_4: *mut isize,
    ) -> Self {
        Self {
            base___tuple_leaf_0_usize_ref_0:
                __Cr___tuple_leaf_0_usize_ref_0_0486f::__Cr_new_usize_ref_0_usize_ref_373_01601(__args),
            base___tuple_leaf_1_isize_ref_0: __tuple_leaf_1_isize_ref_0::new_isize_ref_0(__args_3),
            base___tuple_leaf_2_isize_ref_0: __tuple_leaf_2_isize_ref_0::new_isize_ref_0(__args_4),
        }
    }
}

impl __tuple_impl_a571 {
    #[inline]
    pub unsafe fn new_usize_ref_isize_ref_isize_ref(
        p1: __forward_args,
        __args: usize,
        __args_3: isize,
        __args_4: isize,
    ) -> Self {
        Self {
            base___tuple_leaf_0_usize_0: __tuple_leaf_0_usize_0::__Cr_new_usize_ref_0_usize_ref_373_39646(__args),
            base___tuple_leaf_1_isize_0: __tuple_leaf_1_isize_0::new_isize_ref_0(__args_3),
            base___tuple_leaf_2_isize_0: __tuple_leaf_2_isize_0::new_isize_ref_0(__args_4),
        }
    }
}

#[inline]
pub unsafe fn __memberwise_forward_assign_f3d2(
    __dest: *mut tuple_usize_ref_isize_ref_isize_ref,
    __source: *mut tuple_usize_isize_isize,
    p3: __type_list_usize_isize_isize,
    p4: __integer_sequence_usize_0_1_2,
) {
    *get_0_usize_ref_isize_ref_isize_ref(__dest) = *get_0_usize_isize_isize(__source);
    __swallow_i32_i32_i32(
        &mut 0,
        &mut {
            *get_1_usize_ref_isize_ref_isize_ref(__dest) = *get_1_usize_isize_isize(__source);
            0
        },
        &mut {
            *get_2_usize_ref_isize_ref_isize_ref(__dest) = *get_2_usize_isize_isize(__source);
            0
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_usize_ref_isize_ref_isize_ref {
    pub __base_: __tuple_impl_0448,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_usize_isize_isize {
    pub __base_: __tuple_impl_a571,
}

impl tuple_usize_isize_isize {
    // tuple() constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new_61d7() -> Self { Self { __base_: __tuple_impl_a571::new() } }
}

impl tuple_usize_ref_isize_ref_isize_ref {
    // tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new__And_0(__t: *mut usize, __t_2: *mut isize, __t_3: *mut isize) -> Self {
        Self {
            __base_: __tuple_impl_0448::new_usize_ref_isize_ref_isize_ref(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
                __t_3,
            ),
        }
    }
}

impl tuple_usize_isize_isize {
    #[inline]
    pub unsafe fn new_usize_ref_isize_ref_isize_ref_0(__u: usize, __u_2: isize, __u_3: isize) -> Self {
        Self {
            __base_: __tuple_impl_a571::new_usize_ref_isize_ref_isize_ref(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }
}

impl tuple_usize_ref_isize_ref_isize_ref {
    #[inline]
    pub unsafe fn op_assign_usize_isize_isize_0(this: *mut Self, __tuple: *mut tuple_usize_isize_isize) -> *mut Self {
        __memberwise_forward_assign_f3d2(
            this,
            __tuple,
            rt::zeroed!(__type_list_usize_isize_isize),
            rt::zeroed!(__integer_sequence_usize_0_1_2),
        );
        this
    }
}

#[inline]
pub unsafe fn get_0_usize_ref_isize_ref_isize_ref(__t: *mut tuple_usize_ref_isize_ref_isize_ref) -> *mut usize {
    __Cr___tuple_leaf_0_usize_ref_0_0486f::__Cr_get_40ac1(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_ref_0)
}

#[inline]
pub unsafe fn get_0_usize_isize_isize(__t: *mut tuple_usize_isize_isize) -> *mut usize {
    __tuple_leaf_0_usize_0::__Cr_get_0f54c(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_0)
}

#[inline]
pub unsafe fn get_1_usize_ref_isize_ref_isize_ref(__t: *mut tuple_usize_ref_isize_ref_isize_ref) -> *mut isize {
    __tuple_leaf_1_isize_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_isize_ref_0)
}

#[inline]
pub unsafe fn get_1_usize_isize_isize(__t: *mut tuple_usize_isize_isize) -> *mut isize {
    __tuple_leaf_1_isize_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_isize_0)
}

#[inline]
pub unsafe fn get_2_usize_ref_isize_ref_isize_ref(__t: *mut tuple_usize_ref_isize_ref_isize_ref) -> *mut isize {
    __tuple_leaf_2_isize_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_2_isize_ref_0)
}

#[inline]
pub unsafe fn get_2_usize_isize_isize(__t: *mut tuple_usize_isize_isize) -> *mut isize {
    __tuple_leaf_2_isize_0::get(&raw mut (*__t).__base_.base___tuple_leaf_2_isize_0)
}

#[inline]
pub unsafe fn tie_usize_isize_isize(
    __t: *mut usize,
    __t_2: *mut isize,
    __t_3: *mut isize,
) -> tuple_usize_ref_isize_ref_isize_ref {
    tuple_usize_ref_isize_ref_isize_ref::new__And_0(__t, __t_2, __t_3)
}

#[inline]
pub unsafe fn make_tuple_usize_ref_isize_ref_isize_ref(
    __t: usize,
    __t_2: isize,
    __t_3: isize,
) -> tuple_usize_isize_isize {
    tuple_usize_isize_isize::new_usize_ref_isize_ref_isize_ref_0(__t, __t_2, __t_3)
}
