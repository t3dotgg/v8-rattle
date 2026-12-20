// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_access.h

use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::{__Cr___tree_16ad7, __Cr___tree_node_51565, __tree_const_iterator};
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::set::set;
use crate::src::base::iterator::{DerefPtrIterator, iterator_range};
#[cfg(feature = "v8")]
use crate::src::base::small_vector::base_SmallVector_fb147;
#[cfg(feature = "v8")]
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
#[cfg(feature = "v8")]
use crate::src::codegen::reglist_base::{RegListBase, RegListBase_ReverseIterator};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTable_LogEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_Segment;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;

#[inline]
pub unsafe fn rbegin<_Tp: Copy>(__array: *const [_Tp; 6]) -> reverse_iterator<*const _Tp> {
    reverse_iterator::<*const _Tp>::new((__array as *const _Tp).add(6))
}

#[inline]
pub unsafe fn rend<_Tp: Copy>(__array: *const [_Tp; 6]) -> reverse_iterator<*const _Tp> {
    reverse_iterator::<*const _Tp>::new(__array as *const _Tp)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_set_Segment_ref<T: Copy, const N: usize>(
    __c: *mut set<
        SegmentedTable_Segment<T, N>,
        __Cr_less_755af<SegmentedTable_Segment<T, N>>,
        allocator<SegmentedTable_Segment<T, N>>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >,
    >,
) -> reverse_iterator<
    __tree_const_iterator<
        SegmentedTable_Segment<T, N>,
        *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
    >,
> {
    // --------
    set::<
        SegmentedTable_Segment<T, N>,
        __Cr_less_755af<SegmentedTable_Segment<T, N>>,
        allocator<SegmentedTable_Segment<T, N>>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >,
    >::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_T_50_96cbd<T: Copy>(
    __c: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> reverse_iterator<__wrap_iter<*mut T>> {
    // --------
    __Cr_vector_a38e9::<T, allocator<T>>::rbegin(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_rbegin_T_50_4b6e1<T: Copy, const N: usize, const M: usize>(
    __c: *mut base_SmallVector_fb147<T, N, M>,
) -> reverse_iterator<*mut T> {
    // --------
    base_SmallVector_fb147::<T, N, M>::rbegin(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_rbegin_T_50_e47e1<T: Copy>(__c: base_Vector_d161b<T>) -> reverse_iterator<*const T> {
    // --------
    __c.rbegin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_Vector_LogEntry_ref<T: Copy, U: Copy, V: Copy>(
    __c: base_Vector_02473<SnapshotTable_LogEntry<T, U, V>>,
) -> reverse_iterator<*mut SnapshotTable_LogEntry<T, U, V>> {
    // --------
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_T_50_aab0b<T: Copy>(__c: *mut iterator_range<T>) -> reverse_iterator<T> {
    // --------
    iterator_range::<T>::base_rbegin_const_a117b(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_rbegin_T_50_a94bd<T: Copy>(__c: *mut ZoneVector<T>) -> reverse_iterator<*mut T> {
    // --------
    ZoneVector::<T>::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_T_57_e4473<T: Copy>(
    __c: *const __Cr_vector_a38e9<T, allocator<T>>,
) -> reverse_iterator<__wrap_iter<*const T>> {
    // --------
    __Cr_vector_a38e9::<T, allocator<T>>::rbegin_const(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_T_57_94589<T: Copy>(
    __c: iterator_range<DerefPtrIterator<T>>,
) -> reverse_iterator<DerefPtrIterator<T>> {
    // --------
    __c.base_rbegin_const_841eb()
}

#[inline]
pub unsafe fn __Cr_rbegin_T_57_e764d<T: Copy>(__c: *const iterator_range<T>) -> reverse_iterator<T> {
    // --------
    iterator_range::<T>::base_rbegin_const_a117b(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_rbegin_T_57_d514f<T: Copy>(__c: RegListBase<T>) -> RegListBase_ReverseIterator<T> {
    // --------
    __c.rbegin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_set_Segment_ref<T: Copy, const N: usize>(
    __c: *mut set<
        SegmentedTable_Segment<T, N>,
        __Cr_less_755af<SegmentedTable_Segment<T, N>>,
        allocator<SegmentedTable_Segment<T, N>>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >,
    >,
) -> reverse_iterator<
    __tree_const_iterator<
        SegmentedTable_Segment<T, N>,
        *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
    >,
> {
    // --------
    set::<
        SegmentedTable_Segment<T, N>,
        __Cr_less_755af<SegmentedTable_Segment<T, N>>,
        allocator<SegmentedTable_Segment<T, N>>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >,
    >::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_T_64_7f7bb<T: Copy>(
    __c: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> reverse_iterator<__wrap_iter<*mut T>> {
    // --------
    __Cr_vector_a38e9::<T, allocator<T>>::rend(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_rend_T_64_be621<T: Copy, const N: usize, const M: usize>(
    __c: *mut base_SmallVector_fb147<T, N, M>,
) -> reverse_iterator<*mut T> {
    // --------
    base_SmallVector_fb147::<T, N, M>::rend(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_rend_T_64_fcc33<T: Copy>(__c: base_Vector_d161b<T>) -> reverse_iterator<*const T> {
    // --------
    __c.rend()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_Vector_LogEntry_ref<T: Copy, U: Copy, V: Copy>(
    __c: base_Vector_02473<SnapshotTable_LogEntry<T, U, V>>,
) -> reverse_iterator<*mut SnapshotTable_LogEntry<T, U, V>> {
    // --------
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_T_64_e8be5<T: Copy>(__c: *mut iterator_range<T>) -> reverse_iterator<T> {
    // --------
    iterator_range::<T>::base_rend_const_5328d(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_rend_T_64_e88bb<T: Copy>(__c: *mut ZoneVector<T>) -> reverse_iterator<*mut T> {
    // --------
    ZoneVector::<T>::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_T_71_52f89<T: Copy>(
    __c: *const __Cr_vector_a38e9<T, allocator<T>>,
) -> reverse_iterator<__wrap_iter<*const T>> {
    // --------
    __Cr_vector_a38e9::<T, allocator<T>>::rend_const(__c)
}

#[inline]
pub unsafe fn __Cr_rend_T_71_a28af<T: Copy>(
    __c: iterator_range<DerefPtrIterator<T>>,
) -> reverse_iterator<DerefPtrIterator<T>> {
    // --------
    __c.base_rend_const_4ca6f()
}

#[inline]
pub unsafe fn __Cr_rend_T_71_29dd7<T: Copy>(__c: *const iterator_range<T>) -> reverse_iterator<T> {
    // --------
    iterator_range::<T>::base_rend_const_5328d(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_rend_T_71_110b1<T: Copy>(__c: RegListBase<T>) -> RegListBase_ReverseIterator<T> {
    // --------
    __c.rend()
}
