// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/distance.h

use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_node};
use crate::lib::__iterator::move_iterator::{__Cr_op_sub_T_T_306_1586b, __Cr_op_sub_T_T_306_e1eab, move_iterator};
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_cf9af, __Cr_op_sub_T_T_218_d2053, __wrap_iter};
use crate::lib::__tree::{__Cr_op_ne_T_T_76893, __tree_const_iterator, __tree_iterator};
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator};
use crate::opaque::__value_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_raw_hash_set_iterator_4711d,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;

#[inline]
pub unsafe fn __Cr___distance_T_T_48_44de3<T: Copy>(__first: *mut T, __last: *mut T) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __Cr___distance_T_T_48_845f3<T: Copy>(__first: *const T, __last: *const T) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __Cr___distance_T_T_48_d4e93<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
) -> isize {
    __Cr_op_sub_T_T_218_cf9af::<T>(__last, __first)
}

#[inline]
pub unsafe fn __Cr___distance_T_T_48_62b6b<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
) -> isize {
    __Cr_op_sub_T_T_218_d2053::<T>(__last, __first)
}

#[inline]
pub unsafe fn __Cr___distance_T_T_48_43e5d<T: Copy>(
    __first: move_iterator<*mut T>,
    __last: move_iterator<*mut T>,
) -> isize {
    __Cr_op_sub_T_T_306_1586b::<T>(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __Cr___distance_T_T_48_b371d<T: Copy>(
    __first: move_iterator<__wrap_iter<*mut T>>,
    __last: move_iterator<__wrap_iter<*mut T>>,
) -> isize {
    __Cr_op_sub_T_T_306_e1eab::<T>(&raw const __last, &raw const __first)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __distance_iterator<T: Copy>(
    mut __first: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<T>, T>,
    __last: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<T>, T>,
) -> isize {
    let mut r: isize = 0;
    while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<FlatHashSetPolicy<T>, T>(
        &raw const __first,
        &raw const __last,
    ) {
        r = r.wrapping_add(1);
        container_internal_raw_hash_set_iterator_4711d::<FlatHashSetPolicy<T>, T>::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __Cr___distance_T_T_54_c3d4b<T: Copy>(
    mut __first: __hash_const_iterator<*mut __hash_node<T, T>>,
    __last: __hash_const_iterator<*mut __hash_node<T, T>>,
) -> isize {
    let mut r: isize = 0;
    while __Cr_op_ne_T_T_abc4b::<T, T>(__first, __last) {
        r = r.wrapping_add(1);
        __hash_const_iterator::<*mut __hash_node<T, T>>::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __Cr___distance_T_T_54_12e73<T: Copy, U: Copy, V: Copy>(
    mut __first: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
    __last: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
) -> isize {
    let mut r: isize = 0;
    while __Cr_op_ne_T_T_c0603::<T, U, V>(__first, __last) {
        r = r.wrapping_add(1);
        __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __Cr___distance_T_T_54_7ff3f<T: Copy, U: Copy>(
    mut __first: __tree_const_iterator<T, *mut U>,
    __last: __tree_const_iterator<T, *mut U>,
) -> isize {
    let mut r: isize = 0;
    while __Cr_op_ne_T_T_76893::<T, U>(__first, __last) {
        r = r.wrapping_add(1);
        __tree_const_iterator::<T, *mut U>::op_inc(&raw mut __first);
    }
    r
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn distance_iterator<T: Copy>(
    __first: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<T>, T>,
    __last: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<T>, T>,
) -> isize {
    __distance_iterator::<T>(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_T_T_73_f178b<T: Copy>(__first: *mut T, __last: *mut T) -> isize {
    __Cr___distance_T_T_48_44de3::<T>(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_T_T_73_8171f<T: Copy>(__first: *const T, __last: *const T) -> isize {
    __Cr___distance_T_T_48_845f3::<T>(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_T_T_73_ce009<T: Copy>(
    __first: __hash_const_iterator<*mut __hash_node<T, T>>,
    __last: __hash_const_iterator<*mut __hash_node<T, T>>,
) -> isize {
    __Cr___distance_T_T_54_c3d4b::<T>(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_T_T_73_0369b<T: Copy, U: Copy, V: Copy>(
    __first: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
    __last: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
) -> isize {
    __Cr___distance_T_T_54_12e73::<T, U, V>(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_T_T_73_ddf07<T: Copy, U: Copy>(
    __first: __tree_const_iterator<T, *mut U>,
    __last: __tree_const_iterator<T, *mut U>,
) -> isize {
    __Cr___distance_T_T_54_7ff3f::<T, U>(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_T_T_73_d2a2d<T: Copy>(__first: __wrap_iter<*mut T>, __last: __wrap_iter<*mut T>) -> isize {
    __Cr___distance_T_T_48_d4e93::<T>(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_T_T_73_c1179<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
) -> isize {
    __Cr___distance_T_T_48_62b6b::<T>(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_T_T_73_400bf<T: Copy>(
    __first: move_iterator<*mut T>,
    __last: move_iterator<*mut T>,
) -> isize {
    __Cr___distance_T_T_48_43e5d::<T>(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_T_T_73_268cb<T: Copy>(
    __first: move_iterator<__wrap_iter<*mut T>>,
    __last: move_iterator<__wrap_iter<*mut T>>,
) -> isize {
    __Cr___distance_T_T_48_b371d::<T>(__first, __last)
}

// [range.iter.op.distance]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___distance {
    pub _empty: u8,
}

pub const __cpo_distance: ranges___distance = ranges___distance { _empty: 0 };
