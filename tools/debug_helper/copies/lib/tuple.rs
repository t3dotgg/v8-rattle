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

use crate::lib::tuple::{__Cr___tuple_leaf_ee905, __forward_args, tuple_usize_isize_isize};

impl __Cr___tuple_leaf_ee905<0, usize> {
    #[inline]
    pub unsafe fn __Cr_new_f37c5() -> Self { Self { __value_: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_a571 {
    pub base___tuple_leaf_0_usize_0: __Cr___tuple_leaf_ee905<0, usize>,
    pub base___tuple_leaf_1_isize_0: __Cr___tuple_leaf_ee905<1, isize>,
    pub base___tuple_leaf_2_isize_0: __Cr___tuple_leaf_ee905<2, isize>,
}

impl __tuple_impl_a571 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base___tuple_leaf_0_usize_0: __Cr___tuple_leaf_ee905::<0, usize>::__Cr_new_f37c5(),
            base___tuple_leaf_1_isize_0: __Cr___tuple_leaf_ee905::<1, isize>::__Cr_new_bdbdf(),
            base___tuple_leaf_2_isize_0: __Cr___tuple_leaf_ee905::<2, isize>::__Cr_new_bdbdf(),
        }
    }

    #[inline]
    pub unsafe fn new_usize_ref_isize_ref_isize_ref(
        p1: __forward_args,
        __args: usize,
        __args_3: isize,
        __args_4: isize,
    ) -> Self {
        Self {
            base___tuple_leaf_0_usize_0: __Cr___tuple_leaf_ee905::<0, usize>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_isize_0: __Cr___tuple_leaf_ee905::<1, isize>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_isize_0: __Cr___tuple_leaf_ee905::<2, isize>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

impl tuple_usize_isize_isize {
    // What `std::get` gives of each of them.
    #[inline(always)]
    pub unsafe fn parts_c1f96(self) -> (usize, isize, isize) {
        (
            self.__base_.base___tuple_leaf_0_usize_0.__value_,
            self.__base_.base___tuple_leaf_1_isize_0.__value_,
            self.__base_.base___tuple_leaf_2_isize_0.__value_,
        )
    }

    // [tuple.cnstr]

    /// tuple() constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new_61d7() -> Self { Self { __base_: __tuple_impl_a571::new(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn new_usize_ref_isize_ref_isize_ref_0(__u: usize, __u_2: isize, __u_3: isize) -> Self {
        Self {
            __base_: __tuple_impl_a571::new_usize_ref_isize_ref_isize_ref(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

// get

#[inline]
pub unsafe fn get_1_usize_isize_isize(__t: *mut tuple_usize_isize_isize) -> *mut isize {
    __Cr___tuple_leaf_ee905::<1, isize>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_isize_0)
}

#[inline]
pub unsafe fn get_2_usize_isize_isize(__t: *mut tuple_usize_isize_isize) -> *mut isize {
    __Cr___tuple_leaf_ee905::<2, isize>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_isize_0)
}

#[inline]
pub unsafe fn make_tuple_usize_ref_isize_ref_isize_ref(
    __t: usize,
    __t_2: isize,
    __t_3: isize,
) -> tuple_usize_isize_isize {
    tuple_usize_isize_isize::new_usize_ref_isize_ref_isize_ref_0(__t, __t_2, __t_3)
}
