// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_Entry_ptr, op_sub_const_Entry_ptr};
use crate::src::copies::lib::deque::{__deque_iterator_i32_i32_ptr_4e4a, op_eq___deque_iterator_i32_i32_ptr_4e4a_ref};
use crate::src::wasm::function_body_decoder::{BytecodeIterator_offset_iterator, BytecodeIterator_opcode_iterator};
use crate::test_::unittests::copies::lib::__iterator::reverse_access::{
    __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_3e180, __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_d7547,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_3e77d,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_9077d,
    __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_67fa1, __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_f6c87,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_62df4,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_ee806, rbegin_vector_Block,
    rbegin_vector_Handle_FixedArray, rend_vector_Block, rend_vector_Handle_FixedArray,
};
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::{
    __Cr_reverse_iterator_LogEntry_ptr_72bbd, __Cr_reverse_iterator_LogEntry_ptr_c1a6e,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149, __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6,
    reverse_iterator___wrap_iter_Block_ptr, reverse_iterator_e03f,
};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_Block, vector_Handle_FixedArray};
use crate::test_::unittests::copies::lib::deque::op_sub;
use crate::test_::unittests::copies::src::base::vector::{base_Vector_LogEntry_0f1cb, base_Vector_LogEntry_e719f};
use crate::test_::unittests::copies::src::zone::zone_containers::{
    internal_ZoneVector_SnapshotData_ptr_23e63, internal_ZoneVector_SnapshotData_ptr_7f860,
};

// The intention of the base::iterator_range class is to encapsulate two
// iterators so that the range defined by the iterators can be used like
// a regular STL container (actually only a subset of the full container
// functionality is available usually).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_i8_ptr {
    pub begin_: *mut i8,
    pub end_: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_i32_ptr {
    pub begin_: *mut i32,
    pub end_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_41c1 {
    pub begin_: __deque_iterator_i32_i32_ptr_4e4a,
    pub end_: __deque_iterator_i32_i32_ptr_4e4a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range___wrap_iter_const_Entry_ptr {
    pub begin_: __wrap_iter_const_Entry_ptr,
    pub end_: __wrap_iter_const_Entry_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_d7ac {
    pub begin_: reverse_iterator_e03f,
    pub end_: reverse_iterator_e03f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_74a1 {
    pub begin_: reverse_iterator___wrap_iter_Block_ptr,
    pub end_: reverse_iterator___wrap_iter_Block_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_1d7ac {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_72bbd,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_72bbd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_1d90 {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_462d5 {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_c1a6e,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_c1a6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_9fe2 {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_offset_iterator {
    pub begin_: BytecodeIterator_offset_iterator,
    pub end_: BytecodeIterator_offset_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_opcode_iterator {
    pub begin_: BytecodeIterator_opcode_iterator,
    pub end_: BytecodeIterator_opcode_iterator,
}

impl iterator_range_i8_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { begin_: std::ptr::null_mut::<i8>(), end_: std::ptr::null_mut::<i8>() } }

    #[inline]
    pub unsafe fn new_i8_ptr(begin: *mut i8, end: *mut i8) -> Self { Self { begin_: begin, end_: end } }
}

impl iterator_range_i32_ptr {
    #[inline]
    pub unsafe fn new(begin: *mut i32, end: *mut i32) -> Self { Self { begin_: begin, end_: end } }
}

impl iterator_range_41c1 {
    #[inline]
    pub unsafe fn new(begin: __deque_iterator_i32_i32_ptr_4e4a, end: __deque_iterator_i32_i32_ptr_4e4a) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range___wrap_iter_const_Entry_ptr {
    #[inline]
    pub unsafe fn new(begin: __wrap_iter_const_Entry_ptr, end: __wrap_iter_const_Entry_ptr) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_d7ac {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_e03f, end: reverse_iterator_e03f) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_74a1 {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator___wrap_iter_Block_ptr,
        end: reverse_iterator___wrap_iter_Block_ptr,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_1d7ac {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_72bbd,
        end: __Cr_reverse_iterator_LogEntry_ptr_72bbd,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_1d90 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_462d5 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_c1a6e,
        end: __Cr_reverse_iterator_LogEntry_ptr_c1a6e,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_9fe2 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_offset_iterator {
    #[inline]
    pub unsafe fn new(begin: BytecodeIterator_offset_iterator, end: BytecodeIterator_offset_iterator) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_opcode_iterator {
    #[inline]
    pub unsafe fn new(begin: BytecodeIterator_opcode_iterator, end: BytecodeIterator_opcode_iterator) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_i8_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut i8 { self.begin_ }
}

impl iterator_range_i32_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut i32 { self.begin_ }
}

impl iterator_range_41c1 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __deque_iterator_i32_i32_ptr_4e4a { (*this).begin_ }
}

impl iterator_range___wrap_iter_const_Entry_ptr {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_Entry_ptr { self.begin_ }
}

impl iterator_range_d7ac {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_e03f { self.begin_ }
}

impl iterator_range_74a1 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator___wrap_iter_Block_ptr { self.begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_1d7ac {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_72bbd { self.begin_ }
}

impl iterator_range_1d90 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 { self.begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_462d5 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_c1a6e { self.begin_ }
}

impl iterator_range_9fe2 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 { self.begin_ }
}

impl iterator_range_offset_iterator {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> BytecodeIterator_offset_iterator { (*this).begin_ }
}

impl iterator_range_opcode_iterator {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> BytecodeIterator_opcode_iterator { (*this).begin_ }
}

impl iterator_range_i8_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut i8 { self.end_ }
}

impl iterator_range_i32_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut i32 { self.end_ }
}

impl iterator_range_41c1 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __deque_iterator_i32_i32_ptr_4e4a { (*this).end_ }
}

impl iterator_range___wrap_iter_const_Entry_ptr {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_Entry_ptr { self.end_ }
}

impl iterator_range_d7ac {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_e03f { self.end_ }
}

impl iterator_range_74a1 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator___wrap_iter_Block_ptr { self.end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_1d7ac {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_72bbd { self.end_ }
}

impl iterator_range_1d90 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 { self.end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_462d5 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_c1a6e { self.end_ }
}

impl iterator_range_9fe2 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 { self.end_ }
}

impl iterator_range_offset_iterator {
    #[inline]
    pub unsafe fn end(this: *const Self) -> BytecodeIterator_offset_iterator { (*this).end_ }
}

impl iterator_range_opcode_iterator {
    #[inline]
    pub unsafe fn end(this: *const Self) -> BytecodeIterator_opcode_iterator { (*this).end_ }
}

impl iterator_range_i8_ptr {
    #[inline]
    pub unsafe fn cbegin(self) -> *mut i8 { self.begin_ }
}

impl iterator_range_i32_ptr {
    #[inline]
    pub unsafe fn cbegin(self) -> *mut i32 { self.begin_ }
}

impl iterator_range_41c1 {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __deque_iterator_i32_i32_ptr_4e4a { (*this).begin_ }
}

impl iterator_range___wrap_iter_const_Entry_ptr {
    #[inline]
    pub unsafe fn cbegin(self) -> __wrap_iter_const_Entry_ptr { self.begin_ }
}

impl iterator_range_i8_ptr {
    #[inline]
    pub unsafe fn cend(self) -> *mut i8 { self.end_ }
}

impl iterator_range_i32_ptr {
    #[inline]
    pub unsafe fn cend(self) -> *mut i32 { self.end_ }
}

impl iterator_range_41c1 {
    #[inline]
    pub unsafe fn cend(this: *const Self) -> __deque_iterator_i32_i32_ptr_4e4a { (*this).end_ }
}

impl iterator_range___wrap_iter_const_Entry_ptr {
    #[inline]
    pub unsafe fn cend(self) -> __wrap_iter_const_Entry_ptr { self.end_ }
}

impl iterator_range_i8_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.cbegin() == self.cend() }
}

impl iterator_range_i32_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.cbegin() == self.cend() }
}

impl iterator_range_41c1 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        op_eq___deque_iterator_i32_i32_ptr_4e4a_ref(Self::cbegin(this), Self::cend(this))
    }
}

impl iterator_range_i32_ptr {
    // Random Access iterators only.
    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: isize) -> *mut i32 { (*this).begin().offset(n) }
}

impl iterator_range_i8_ptr {
    #[inline]
    pub unsafe fn size(self) -> isize { rt::ptr_diff(self.cend(), self.cbegin()) }
}

impl iterator_range_i32_ptr {
    #[inline]
    pub unsafe fn size(self) -> isize { rt::ptr_diff(self.cend(), self.cbegin()) }
}

impl iterator_range_41c1 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> isize { op_sub(Self::cend(this), Self::cbegin(this)) }
}

impl iterator_range___wrap_iter_const_Entry_ptr {
    #[inline]
    pub unsafe fn size(self) -> isize { op_sub_const_Entry_ptr(self.cend(), self.cbegin()) }
}

pub unsafe fn make_iterator_range_i8_ptr(begin: *mut i8, end: *mut i8) -> iterator_range_i8_ptr {
    iterator_range_i8_ptr::new_i8_ptr(begin, end)
}

pub unsafe fn make_iterator_range___wrap_iter_const_Entry_ptr(
    begin: __wrap_iter_const_Entry_ptr,
    end: __wrap_iter_const_Entry_ptr,
) -> iterator_range___wrap_iter_const_Entry_ptr {
    iterator_range___wrap_iter_const_Entry_ptr::new(begin, end)
}

pub unsafe fn make_iterator_range_74c7(
    begin: reverse_iterator_e03f,
    end: reverse_iterator_e03f,
) -> iterator_range_d7ac {
    iterator_range_d7ac::new(begin, end)
}

pub unsafe fn make_iterator_range_0961(
    begin: reverse_iterator___wrap_iter_Block_ptr,
    end: reverse_iterator___wrap_iter_Block_ptr,
) -> iterator_range_74a1 {
    iterator_range_74a1::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__85909(
    begin: __Cr_reverse_iterator_LogEntry_ptr_72bbd,
    end: __Cr_reverse_iterator_LogEntry_ptr_72bbd,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_1d7ac {
    base_iterator_range_reverse_iterator_LogEntry_ptr_1d7ac::new(begin, end)
}

pub unsafe fn make_iterator_range_d5a0(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149,
) -> iterator_range_1d90 {
    iterator_range_1d90::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__16db1(
    begin: __Cr_reverse_iterator_LogEntry_ptr_c1a6e,
    end: __Cr_reverse_iterator_LogEntry_ptr_c1a6e,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_462d5 {
    base_iterator_range_reverse_iterator_LogEntry_ptr_462d5::new(begin, end)
}

pub unsafe fn make_iterator_range_93a3(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6,
) -> iterator_range_9fe2 {
    iterator_range_9fe2::new(begin, end)
}

// {Reversed} returns a container adapter usable in a range-based "for"
// statement for iterating a reversible container in reverse order.
//
// Example:
//
//   std::vector<int> v = ...;
//   for (int i : base::Reversed(v)) {
//     // iterates through v from back to front
//   }
//
// The signature avoids binding to temporaries (T&& / const T&) on purpose. The
// lifetime of a temporary would not extend to a range-based for loop using it.
pub unsafe fn Reversed_const_vector_Handle_FixedArray(t: *const vector_Handle_FixedArray) -> iterator_range_d7ac {
    make_iterator_range_74c7(rbegin_vector_Handle_FixedArray(t), rend_vector_Handle_FixedArray(t))
}

pub unsafe fn Reversed_vector_Block(t: *mut vector_Block) -> iterator_range_74a1 {
    make_iterator_range_0961(rbegin_vector_Block(t), rend_vector_Block(t))
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_6e5bf(
    t: base_Vector_LogEntry_e719f,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_1d7ac {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__85909(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_3e180(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_67fa1(t),
    )
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_94e25(
    t: base_Vector_LogEntry_0f1cb,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_462d5 {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__16db1(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_d7547(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_f6c87(t),
    )
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_b1b94(
    t: *mut internal_ZoneVector_SnapshotData_ptr_23e63,
) -> iterator_range_1d90 {
    make_iterator_range_d5a0(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_3e77d(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_ee806(t),
    )
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_67821(
    t: *mut internal_ZoneVector_SnapshotData_ptr_7f860,
) -> iterator_range_9fe2 {
    make_iterator_range_93a3(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_9077d(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_62df4(t),
    )
}
