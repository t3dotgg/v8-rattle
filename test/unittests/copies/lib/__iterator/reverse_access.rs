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

use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::{
    __Cr_reverse_iterator_LogEntry_ptr_72bbd, __Cr_reverse_iterator_LogEntry_ptr_c1a6e,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149, __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6,
    reverse_iterator___wrap_iter_Block_ptr, reverse_iterator_e03f,
};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_Block, vector_Handle_FixedArray};
use crate::test_::unittests::copies::src::base::vector::{base_Vector_LogEntry_0f1cb, base_Vector_LogEntry_e719f};
use crate::test_::unittests::copies::src::zone::zone_containers::{
    internal_ZoneVector_SnapshotData_ptr_23e63, internal_ZoneVector_SnapshotData_ptr_7f860,
};

#[inline]
pub unsafe fn rbegin_vector_Block(__c: *mut vector_Block) -> reverse_iterator___wrap_iter_Block_ptr {
    vector_Block::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_3e180(
    __c: base_Vector_LogEntry_e719f,
) -> __Cr_reverse_iterator_LogEntry_ptr_72bbd {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_d7547(
    __c: base_Vector_LogEntry_0f1cb,
) -> __Cr_reverse_iterator_LogEntry_ptr_c1a6e {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_3e77d(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_23e63,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 {
    internal_ZoneVector_SnapshotData_ptr_23e63::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_9077d(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_7f860,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 {
    internal_ZoneVector_SnapshotData_ptr_7f860::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_vector_Handle_FixedArray(__c: *const vector_Handle_FixedArray) -> reverse_iterator_e03f {
    vector_Handle_FixedArray::rbegin(__c)
}

#[inline]
pub unsafe fn rend_vector_Block(__c: *mut vector_Block) -> reverse_iterator___wrap_iter_Block_ptr {
    vector_Block::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_67fa1(
    __c: base_Vector_LogEntry_e719f,
) -> __Cr_reverse_iterator_LogEntry_ptr_72bbd {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_f6c87(
    __c: base_Vector_LogEntry_0f1cb,
) -> __Cr_reverse_iterator_LogEntry_ptr_c1a6e {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_ee806(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_23e63,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 {
    internal_ZoneVector_SnapshotData_ptr_23e63::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_62df4(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_7f860,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 {
    internal_ZoneVector_SnapshotData_ptr_7f860::rend(__c)
}

#[inline]
pub unsafe fn rend_vector_Handle_FixedArray(__c: *const vector_Handle_FixedArray) -> reverse_iterator_e03f {
    vector_Handle_FixedArray::rend(__c)
}
