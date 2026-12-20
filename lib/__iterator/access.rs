// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::base::iterator::iterator_range;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::{base_SmallVector_cb3a9, base_SmallVector_fb147};
#[cfg(feature = "v8")]
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneVector};

#[inline]
pub unsafe fn __Cr_begin_T_23_2e67b<_Tp: Copy, const _Np: usize>(__array: *const [_Tp; _Np]) -> *const _Tp {
    __array as *const _Tp
}

#[inline]
pub unsafe fn __Cr_begin_T_23_a9371<_Tp: Copy, const _Np: usize>(__array: *mut [_Tp; _Np]) -> *mut _Tp {
    __array as *mut _Tp
}

#[inline]
pub unsafe fn __Cr_end_T_28_45b61<_Tp: Copy, const _Np: usize>(__array: *const [_Tp; _Np]) -> *const _Tp {
    (__array as *const _Tp).add(_Np)
}

#[inline]
pub unsafe fn __Cr_end_T_28_6c3bd<_Tp: Copy, const _Np: usize>(__array: *mut [_Tp; _Np]) -> *mut _Tp {
    (__array as *mut _Tp).add(_Np)
}

#[inline]
pub unsafe fn __Cr_begin_T_35_12849<T: Copy>(__c: __Cr_span_af3c9<u8, T>) -> __wrap_iter<T> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn __Cr_begin_T_35_91639<T: Copy>(__c: *mut __Cr_vector_a38e9<T, allocator<T>>) -> __wrap_iter<*mut T> {
    // --------
    __Cr_vector_a38e9::<T, allocator<T>>::begin(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_begin_T_35_7404d<T: Copy, const N: usize, const M: usize>(
    __c: *mut base_SmallVector_fb147<T, N, M>,
) -> *mut T {
    // --------
    base_SmallVector_fb147::<T, N, M>::begin(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_begin_T_35_e94f3<T: Copy>(__c: base_Vector_d161b<T>) -> *const T {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn __Cr_begin_T_35_944f9<T: Copy>(__c: *mut iterator_range<T>) -> T {
    // --------
    iterator_range::<T>::base_begin_const_1eae7(__c)
}

#[inline]
pub unsafe fn __Cr_begin_T_42_275bd<T: Copy, const N: usize>(
    __c: *const __Cr_array_b7f31<T, N>,
) -> __wrap_iter<*const T> {
    // --------
    __Cr_array_b7f31::<T, N>::begin_const(__c)
}

#[inline]
pub unsafe fn __Cr_begin_T_42_2d1ad<T: Copy>(__c: initializer_list<T>) -> *const T {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn __Cr_begin_T_42_ce755<T: Copy>(__c: *const __Cr_vector_a38e9<T, allocator<T>>) -> __wrap_iter<*const T> {
    // --------
    __Cr_vector_a38e9::<T, allocator<T>>::begin_const(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_begin_T_42_2cdf5<T: Copy>(__c: base_Vector_d161b<T>) -> *const T {
    // --------
    __c.begin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_begin_T_42_cfe99<T: Copy>(__c: base_Vector_02473<T>) -> *mut T {
    // --------
    __c.begin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_begin_T_42_7ba89<T: Copy, const N: usize, const M: usize>(
    __c: *const SmallZoneVector<T, N, M>,
) -> *const T {
    // --------
    base_SmallVector_cb3a9::<T, N, M>::begin_const(__c as *const base_SmallVector_cb3a9<T, N, M>)
}

#[inline]
pub unsafe fn __Cr_end_T_50_592b3<T: Copy>(__c: *mut __Cr_vector_a38e9<T, allocator<T>>) -> __wrap_iter<*mut T> {
    // --------
    __Cr_vector_a38e9::<T, allocator<T>>::end(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_end_T_50_18a4d<T: Copy, const N: usize, const M: usize>(
    __c: *mut base_SmallVector_fb147<T, N, M>,
) -> *mut T {
    // --------
    base_SmallVector_fb147::<T, N, M>::end(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_end_T_50_0357b<T: Copy>(__c: base_Vector_d161b<T>) -> *const T {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn __Cr_end_T_50_3c7cd<T: Copy>(__c: *mut iterator_range<T>) -> T {
    // --------
    iterator_range::<T>::base_end_const_5cd47(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_end_T_50_197eb<T: Copy>(__c: *mut ZoneVector<T>) -> *mut T {
    // --------
    ZoneVector::<T>::end(__c)
}

#[inline]
pub unsafe fn __Cr_end_T_57_d37cf<T: Copy, const N: usize>(
    __c: *const __Cr_array_b7f31<T, N>,
) -> __wrap_iter<*const T> {
    // --------
    __Cr_array_b7f31::<T, N>::end_const(__c)
}

#[inline]
pub unsafe fn __Cr_end_T_57_dd621<T: Copy>(__c: initializer_list<T>) -> *const T {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn __Cr_end_T_57_eb96f<T: Copy>(__c: *const __Cr_vector_a38e9<T, allocator<T>>) -> __wrap_iter<*const T> {
    // --------
    __Cr_vector_a38e9::<T, allocator<T>>::end_const(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_end_T_57_b3359<T: Copy>(__c: base_Vector_d161b<T>) -> *const T {
    // --------
    __c.end()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_end_T_57_b37cf<T: Copy>(__c: base_Vector_02473<T>) -> *mut T {
    // --------
    __c.end()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_end_T_57_2fee9<T: Copy, const N: usize, const M: usize>(
    __c: *const SmallZoneVector<T, N, M>,
) -> *const T {
    // --------
    base_SmallVector_cb3a9::<T, N, M>::end_const(__c as *const base_SmallVector_cb3a9<T, N, M>)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn cbegin<T: Copy>(__c: base_Vector_d161b<T>) -> *const T { __Cr_begin_T_42_2cdf5::<T>(__c) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn cend<T: Copy>(__c: base_Vector_d161b<T>) -> *const T { __Cr_end_T_57_b3359::<T>(__c) }
