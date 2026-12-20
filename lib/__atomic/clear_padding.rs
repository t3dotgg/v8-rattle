//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/clear_padding.h

use crate::lib::__atomic::support::c11::{
    __Cr___cxx_atomic_base_impl_4cd1b, __Cr___cxx_atomic_base_impl_a07a1, __cxx_atomic_compare_exchange_strong_Lambda,
    __cxx_atomic_compare_exchange_weak_Lambda,
};
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_FreelistHead;

/// clang fails to inline the function when the memory order is a constant
#[inline(always)]
pub unsafe fn __Cr___atomic_cas_with_clear_padding_T_T_Lambda_ref_45_3c6cb<_Tp: Copy>(
    __expected: *mut _Tp,
    __value: _Tp,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_Lambda<_Tp>,
) -> bool {
    __cxx_atomic_compare_exchange_weak_Lambda::<_Tp>::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __Cr___atomic_cas_with_clear_padding_T_T_Lambda_ref_45_a9efd<_Tp: Copy>(
    __expected: *mut _Tp,
    __value: _Tp,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_Lambda<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>,
) -> bool {
    __cxx_atomic_compare_exchange_strong_Lambda::<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>::call(
        __cas_func, __expected, __value,
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_FreelistHead_ptr<T: Copy, const N: usize>(
    __expected: *mut SegmentedTable_FreelistHead<T, N>,
    __value: SegmentedTable_FreelistHead<T, N>,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_Lambda<
        SegmentedTable_FreelistHead<T, N>,
        __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
    >,
) -> bool {
    __cxx_atomic_compare_exchange_strong_Lambda::<
        SegmentedTable_FreelistHead<T, N>,
        __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
    >::call_FreelistHead_ptr(__cas_func, __expected, __value)
}
