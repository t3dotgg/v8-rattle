//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exchange.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::ParallelMoveResolver_GapMoveTargets;

#[inline(always)]
pub unsafe fn __Cr___exchange_T_mutrtcvoid_ref_32_ca139<T: Copy>(
    __obj: *mut *mut T,
    __new_value: *mut *mut rt::c_void,
) -> *mut T {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<T>();
    old_value
}

#[inline(always)]
pub unsafe fn __Cr___exchange_T_mutrtcvoid_ref_32_8c8cb<T: Copy>(
    __obj: *mut *const T,
    __new_value: *mut *mut rt::c_void,
) -> *const T {
    let old_value = *__obj;
    *__obj = std::ptr::null::<T>();
    old_value
}

#[inline(always)]
pub unsafe fn __Cr___exchange_T_T_32_b3635<_T1: Copy>(__obj: *mut _T1, __new_value: _T1) -> _T1 {
    let old_value = *__obj;
    *__obj = __new_value;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_isize_i32(__obj: *mut isize, __new_value: i32) -> isize {
    let old_value = *__obj;
    *__obj = __new_value as isize;
    old_value
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn __Cr___exchange_T_T_32_db753<T: Copy>(
    ret: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __obj: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __new_value: *mut __Cr_vector_a38e9<T, allocator<T>>,
) where
    __Cr_vector_a38e9<T, allocator<T>>: rt::Destroy,
{
    *ret = __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(__obj);
    let ___old_value = rt::guard(ret);
    __Cr_vector_a38e9::<T, allocator<T>>::__Cr_op_assign_T_3184f(__obj, __new_value);
    core::mem::forget(___old_value);
}

#[inline(always)]
pub unsafe fn __exchange_usize_ref(__obj: *mut usize, __new_value: i32) -> usize {
    let old_value = *__obj;
    *__obj = __new_value as usize;
    old_value
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn __exchange_GapMoveTargets_ref<T: Copy>(
    ret: *mut ParallelMoveResolver_GapMoveTargets<T>,
    __obj: *mut ParallelMoveResolver_GapMoveTargets<T>,
    __new_value: *mut ParallelMoveResolver_GapMoveTargets<T>,
) {
    ParallelMoveResolver_GapMoveTargets::<T>::ctor_GapMoveTargets_ref(ret, __obj);
    let ___old_value = rt::guard(ret);
    ParallelMoveResolver_GapMoveTargets::<T>::op_assign(__obj, __new_value);
    core::mem::forget(___old_value);
}

#[inline]
pub unsafe fn __Cr_exchange_T_mutrtcvoid_ref_42_9923b<T: Copy>(
    __obj: *mut *const T,
    __new_value: *mut *mut rt::c_void,
) -> *const T {
    __Cr___exchange_T_mutrtcvoid_ref_32_8c8cb::<T>(__obj, __new_value)
}

#[inline]
pub unsafe fn __Cr_exchange_T_mutrtcvoid_ref_42_f4029<T: Copy>(
    __obj: *mut *mut T,
    __new_value: *mut *mut rt::c_void,
) -> *mut T {
    __Cr___exchange_T_mutrtcvoid_ref_32_ca139::<T>(__obj, __new_value)
}

#[inline]
pub unsafe fn __Cr_exchange_T_T_42_637ed<_T1: Copy>(__obj: *mut _T1, __new_value: _T1) -> _T1 {
    __Cr___exchange_T_T_32_b3635::<_T1>(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_isize_i32(__obj: *mut isize, __new_value: i32) -> isize {
    __exchange_isize_i32(__obj, __new_value)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_exchange_T_T_42_dec93<T: Copy>(
    ret: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __obj: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __new_value: *mut __Cr_vector_a38e9<T, allocator<T>>,
) where
    __Cr_vector_a38e9<T, allocator<T>>: rt::Destroy,
{
    __Cr___exchange_T_T_32_db753::<T>(ret, __obj, __new_value);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn exchange_GapMoveTargets_ref<T: Copy>(
    ret: *mut ParallelMoveResolver_GapMoveTargets<T>,
    __obj: *mut ParallelMoveResolver_GapMoveTargets<T>,
    __new_value: *mut ParallelMoveResolver_GapMoveTargets<T>,
) {
    __exchange_GapMoveTargets_ref::<T>(ret, __obj, __new_value);
}
