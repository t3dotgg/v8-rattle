// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::src::builtins::copies::lib::__iterator::reverse_access::{
    rbegin_RegListBase_XMMRegister, rbegin_Register, rbegin_const_Register_6, rbegin_const_XMMRegister_6,
    rbegin_vector_pair_const_i8_ptr_i32, rend_RegListBase_XMMRegister, rend_Register, rend_const_Register_6,
    rend_const_XMMRegister_6, rend_vector_pair_const_i8_ptr_i32,
};
use crate::src::builtins::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_b256, reverse_iterator_const_Register_ptr, reverse_iterator_const_XMMRegister_ptr,
};
use crate::src::builtins::copies::src::codegen::reglist_base::RegListBase_XMMRegister_ReverseIterator;
use crate::src::codegen::reglist_base::RegListBase_XMMRegister;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::copies::lib::__vector::vector::vector_pair_const_i8_ptr_i32;
use crate::src::copies::lib::initializer_list::initializer_list_Register;

// The intention of the base::iterator_range class is to encapsulate two
// iterators so that the range defined by the iterators can be used like
// a regular STL container (actually only a subset of the full container
// functionality is available usually).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_c354 {
    pub begin_: reverse_iterator_const_Register_ptr,
    pub end_: reverse_iterator_const_Register_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_5b52 {
    pub begin_: reverse_iterator_const_XMMRegister_ptr,
    pub end_: reverse_iterator_const_XMMRegister_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_dcdc {
    pub begin_: reverse_iterator_b256,
    pub end_: reverse_iterator_b256,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_ReverseIterator {
    pub begin_: RegListBase_XMMRegister_ReverseIterator,
    pub end_: RegListBase_XMMRegister_ReverseIterator,
}

impl iterator_range_c354 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_const_Register_ptr, end: reverse_iterator_const_Register_ptr) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_5b52 {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator_const_XMMRegister_ptr,
        end: reverse_iterator_const_XMMRegister_ptr,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_dcdc {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_b256, end: reverse_iterator_b256) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_ReverseIterator {
    #[inline]
    pub unsafe fn new(
        begin: RegListBase_XMMRegister_ReverseIterator,
        end: RegListBase_XMMRegister_ReverseIterator,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_c354 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_const_Register_ptr { self.begin_ }
}

impl iterator_range_5b52 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_const_XMMRegister_ptr { self.begin_ }
}

impl iterator_range_dcdc {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_b256 { self.begin_ }
}

impl iterator_range_ReverseIterator {
    #[inline]
    pub unsafe fn begin(self) -> RegListBase_XMMRegister_ReverseIterator { self.begin_ }
}

impl iterator_range_c354 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_const_Register_ptr { self.end_ }
}

impl iterator_range_5b52 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_const_XMMRegister_ptr { self.end_ }
}

impl iterator_range_dcdc {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_b256 { self.end_ }
}

impl iterator_range_ReverseIterator {
    #[inline]
    pub unsafe fn end(self) -> RegListBase_XMMRegister_ReverseIterator { self.end_ }
}

pub unsafe fn make_iterator_range_9f75(
    begin: reverse_iterator_const_Register_ptr,
    end: reverse_iterator_const_Register_ptr,
) -> iterator_range_c354 {
    iterator_range_c354::new(begin, end)
}

pub unsafe fn make_iterator_range_8dd0(
    begin: reverse_iterator_const_XMMRegister_ptr,
    end: reverse_iterator_const_XMMRegister_ptr,
) -> iterator_range_5b52 {
    iterator_range_5b52::new(begin, end)
}

pub unsafe fn make_iterator_range_619f(
    begin: reverse_iterator_b256,
    end: reverse_iterator_b256,
) -> iterator_range_dcdc {
    iterator_range_dcdc::new(begin, end)
}

pub unsafe fn make_iterator_range_ReverseIterator(
    begin: RegListBase_XMMRegister_ReverseIterator,
    end: RegListBase_XMMRegister_ReverseIterator,
) -> iterator_range_ReverseIterator {
    iterator_range_ReverseIterator::new(begin, end)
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
pub unsafe fn Reversed_const_initializer_list_Register(t: initializer_list_Register) -> iterator_range_c354 {
    make_iterator_range_9f75(rbegin_Register(t), rend_Register(t))
}

pub unsafe fn Reversed_c54f(t: *const vector_pair_const_i8_ptr_i32) -> iterator_range_dcdc {
    make_iterator_range_619f(rbegin_vector_pair_const_i8_ptr_i32(t), rend_vector_pair_const_i8_ptr_i32(t))
}

pub unsafe fn Reversed_const_RegListBase_XMMRegister(t: RegListBase_XMMRegister) -> iterator_range_ReverseIterator {
    make_iterator_range_ReverseIterator(rbegin_RegListBase_XMMRegister(t), rend_RegListBase_XMMRegister(t))
}

pub unsafe fn Reversed_const_Register_array(t: *const [Register; 6]) -> iterator_range_c354 {
    make_iterator_range_9f75(rbegin_const_Register_6(t), rend_const_Register_6(t))
}

pub unsafe fn Reversed_const_XMMRegister_array(t: *const [XMMRegister; 6]) -> iterator_range_5b52 {
    make_iterator_range_8dd0(rbegin_const_XMMRegister_6(t), rend_const_XMMRegister_6(t))
}
