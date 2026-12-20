// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_iterator.h

use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_i8_ptr_ref;
use crate::src::copies::lib::__utility::pair::pair_usize_i32;
use crate::src::handles::handles::Handle_FixedArray;
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_7f91;
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
use crate::test_::shared::copies::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_i8_ptr;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_void_ptr_ptr_7ee15, __wrap_iter_Block_ptr, __wrap_iter_const_Handle_FixedArray_ptr,
    __wrap_iter_pair_usize_i32_ptr, op_eq___wrap_iter_7f91_ref, op_eq___wrap_iter_Block_ptr_ref,
    op_eq___wrap_iter_const_Handle_FixedArray_ptr_ref, op_eq___wrap_iter_const_void_ptr_ptr_ref,
    op_eq___wrap_iter_pair_usize_i32_ptr_ref,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTable_bool_KeyData_LogEntry, SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_LogEntry,
    SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_i32_ptr {
    pub current: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_6255 {
    pub current: __wrap_iter_7f91,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_e03f {
    pub current: __wrap_iter_const_Handle_FixedArray_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_const_void_ptr_ptr {
    pub current: __Cr___wrap_iter_const_void_ptr_ptr_7ee15,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_Block_ptr {
    pub current: __wrap_iter_Block_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_pair_usize_i32_ptr {
    pub current: __wrap_iter_pair_usize_i32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_pair_usize_i32_ptr {
    pub current: *mut pair_usize_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_NonTrivial_i32_ptr {
    pub current: *mut NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_72bbd {
    pub current: *mut SnapshotTable_bool_KeyData_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 {
    pub current: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_c1a6e {
    pub current: *mut SnapshotTable_i32_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 {
    pub current: *mut *mut SnapshotTable_i32_SnapshotData,
}

impl reverse_iterator_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut i32) -> Self { Self { current: __x } }
}

impl reverse_iterator_6255 {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_7f91) -> Self { Self { current: __x } }
}

impl reverse_iterator_e03f {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_const_Handle_FixedArray_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_const_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: __Cr___wrap_iter_const_void_ptr_ptr_7ee15) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_Block_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_Block_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_pair_usize_i32_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_usize_i32) -> Self { Self { current: __x } }
}

impl reverse_iterator_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut NonTrivial_i32) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_LogEntry_ptr_72bbd {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotTable_bool_KeyData_LogEntry) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SnapshotTable_bool_KeyData_SnapshotData) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_LogEntry_ptr_c1a6e {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotTable_i32_LogEntry) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SnapshotTable_i32_SnapshotData) -> Self { Self { current: __x } }
}

impl reverse_iterator_i32_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut i32 { self.current }
}

impl reverse_iterator_6255 {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_7f91 { self.current }
}

impl reverse_iterator_e03f {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_const_Handle_FixedArray_ptr { self.current }
}

impl reverse_iterator___wrap_iter_const_void_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> __Cr___wrap_iter_const_void_ptr_ptr_7ee15 { self.current }
}

impl reverse_iterator___wrap_iter_Block_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_Block_ptr { self.current }
}

impl reverse_iterator___wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_pair_usize_i32_ptr { self.current }
}

impl reverse_iterator_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut pair_usize_i32 { self.current }
}

impl reverse_iterator_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut NonTrivial_i32 { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_72bbd {
    #[inline]
    pub unsafe fn base(self) -> *mut SnapshotTable_bool_KeyData_LogEntry { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_c1a6e {
    #[inline]
    pub unsafe fn base(self) -> *mut SnapshotTable_i32_LogEntry { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut SnapshotTable_i32_SnapshotData { self.current }
}

impl reverse_iterator_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut i32 {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_e03f {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Handle_FixedArray {
        let mut tmp = self.current;
        (*__wrap_iter_const_Handle_FixedArray_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator___wrap_iter_const_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *const rt::c_void {
        let mut tmp = self.current;
        (*__Cr___wrap_iter_const_void_ptr_ptr_7ee15::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator___wrap_iter_Block_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Block {
        let mut tmp = self.current;
        (*__wrap_iter_Block_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator___wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_usize_i32 {
        let mut tmp = self.current;
        (*__wrap_iter_pair_usize_i32_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_usize_i32 {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut NonTrivial_i32 {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_72bbd {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_bool_KeyData_LogEntry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_c1a6e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_i32_LogEntry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut SnapshotTable_i32_SnapshotData {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_6255 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const shared_ptr_ExpectationBase {
        let mut tmp = self.current;
        __wrap_iter_7f91::op_dec(&raw mut tmp);
        tmp.op_arrow()
    }
}

impl reverse_iterator_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut NonTrivial_i32 {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_6255 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_7f91::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_e03f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_const_Handle_FixedArray_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_const_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __Cr___wrap_iter_const_void_ptr_ptr_7ee15::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_Block_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_Block_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_pair_usize_i32_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_72bbd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_c1a6e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_i32_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.add(1);
        this
    }
}

impl reverse_iterator_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.add(1);
        this
    }
}

#[inline]
pub unsafe fn op_eq_i32_ptr_i32_ptr(__x: reverse_iterator_i32_ptr, __y: reverse_iterator_i32_ptr) -> bool {
    __x.base() == __y.base()
}

#[inline]
pub unsafe fn op_eq_279f(
    __x: reverse_iterator___wrap_iter_pair_usize_i32_ptr,
    __y: reverse_iterator___wrap_iter_pair_usize_i32_ptr,
) -> bool {
    op_eq___wrap_iter_pair_usize_i32_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_eq_3a43(__x: reverse_iterator_NonTrivial_i32_ptr, __y: reverse_iterator_NonTrivial_i32_ptr) -> bool {
    __x.base() == __y.base()
}

#[inline]
pub unsafe fn op_ne_b498(__x: reverse_iterator___wrap_iter_i8_ptr, __y: reverse_iterator___wrap_iter_i8_ptr) -> bool {
    !op_eq___wrap_iter_i8_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_5d7c(__x: reverse_iterator_6255, __y: reverse_iterator_6255) -> bool {
    !op_eq___wrap_iter_7f91_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_b04a(__x: reverse_iterator_e03f, __y: reverse_iterator_e03f) -> bool {
    !op_eq___wrap_iter_const_Handle_FixedArray_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_5cbe(
    __x: reverse_iterator___wrap_iter_const_void_ptr_ptr,
    __y: reverse_iterator___wrap_iter_const_void_ptr_ptr,
) -> bool {
    !op_eq___wrap_iter_const_void_ptr_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_7b46(
    __x: reverse_iterator___wrap_iter_Block_ptr,
    __y: reverse_iterator___wrap_iter_Block_ptr,
) -> bool {
    !op_eq___wrap_iter_Block_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_5c63(__x: reverse_iterator_pair_usize_i32_ptr, __y: reverse_iterator_pair_usize_i32_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_1916f(
    __x: __Cr_reverse_iterator_LogEntry_ptr_72bbd,
    __y: __Cr_reverse_iterator_LogEntry_ptr_72bbd,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_87f6(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_b5ba0(
    __x: __Cr_reverse_iterator_LogEntry_ptr_c1a6e,
    __y: __Cr_reverse_iterator_LogEntry_ptr_c1a6e,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_73ad(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn make_reverse_iterator_i32_ptr(__i: *mut i32) -> reverse_iterator_i32_ptr {
    reverse_iterator_i32_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_NonTrivial_i32_ptr(
    __i: *mut NonTrivial_i32,
) -> reverse_iterator_NonTrivial_i32_ptr {
    reverse_iterator_NonTrivial_i32_ptr::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_70b4a(
    __i: *mut SnapshotTable_bool_KeyData_LogEntry,
) -> __Cr_reverse_iterator_LogEntry_ptr_72bbd {
    __Cr_reverse_iterator_LogEntry_ptr_72bbd::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_312bf(
    __i: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_bcfb0(
    __i: *mut SnapshotTable_i32_LogEntry,
) -> __Cr_reverse_iterator_LogEntry_ptr_c1a6e {
    __Cr_reverse_iterator_LogEntry_ptr_c1a6e::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_579f4(
    __i: *mut *mut SnapshotTable_i32_SnapshotData,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6::new(__i)
}
