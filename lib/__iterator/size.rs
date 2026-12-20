// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/size.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::span::__Cr_span_af3c9;
#[cfg(feature = "v8")]
use crate::lib::array::__Cr_array_8103f;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::{base_SmallVector_cb3a9, base_SmallVector_fb147};
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::DoubleEndedSplitVector;
#[cfg(feature = "v8")]
use crate::src::handles::handles::DirectHandleSmallVector;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneVector};

#[inline]
pub unsafe fn __Cr_size_T_29_1b741<T: Copy, const N: usize>(__c: *const __Cr_array_b7f31<T, N>) -> usize {
    __Cr_array_b7f31::<T, N>::__Cr_size_const_4e757(__c)
}

#[inline]
pub unsafe fn __Cr_size_T_29_5ec93<T: Copy, const N: usize>(__c: __Cr_array_b7f31<T, N>) -> usize {
    __c.__Cr_size_const_2ee19()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_size_T_29_0350b<T: Copy>(__c: __Cr_array_8103f<T, 1>) -> usize { __c.size() }

#[inline]
pub unsafe fn __Cr_size_T_29_1840f<T: Copy>(__c: __Cr_span_af3c9<T, *const T>) -> usize { __c.size() }

#[inline]
pub unsafe fn __Cr_size_T_29_8d5b5<T: Copy>(__c: *const __Cr_vector_a38e9<T, allocator<T>>) -> usize {
    __Cr_vector_a38e9::<T, allocator<T>>::size(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_size_T_29_462f9<T: Copy, const N: usize, const M: usize>(
    __c: *const base_SmallVector_fb147<T, N, M>,
) -> usize {
    base_SmallVector_fb147::<T, N, M>::size(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_size_T_29_4e249<T: Copy, U: Copy>(__c: *const UniqueArray<T, U>) -> usize {
    UniqueArray::<T, U>::size(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_size_T_29_b1df7<T: Copy>(__c: base_Vector_d161b<T>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_size_T_29_d889f<T: Copy>(__c: base_Vector_02473<T>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_size_T_29_aa825<T: Copy, const N: usize, const M: usize>(
    __c: *const DirectHandleSmallVector<T, N, M>,
) -> usize {
    DirectHandleSmallVector::<T, N, M>::size(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_size_T_29_60165<T: Copy, const N: usize, const M: usize>(
    __c: *const SmallZoneVector<T, N, M>,
) -> usize {
    base_SmallVector_cb3a9::<T, N, M>::size(__c as *const base_SmallVector_cb3a9<T, N, M>)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_size_T_29_9d331<T: Copy>(__c: *const ZoneVector<T>) -> usize { ZoneVector::<T>::size(__c) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_size_T_29_20b03<T: Copy>(__c: *const DoubleEndedSplitVector<T>) -> usize {
    DoubleEndedSplitVector::<T>::size(__c)
}

#[inline]
pub unsafe fn size_34<_Tp: Copy, const _Sz: usize>(p1: *const [_Tp; _Sz]) -> usize { _Sz }
