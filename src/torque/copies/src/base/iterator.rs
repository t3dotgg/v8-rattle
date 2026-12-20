// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__vector::vector::vector_string;
use crate::src::torque::copies::lib::__iterator::reverse_access::{
    rbegin_map_string_Symbol, rbegin_vector_const_Type_ptr, rbegin_vector_string, rbegin_vector_string_57,
    rend_map_string_Symbol, rend_vector_const_Type_ptr, rend_vector_string, rend_vector_string_71,
};
use crate::src::torque::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator___wrap_iter_const_Type_ptr_ptr, reverse_iterator___wrap_iter_const_string_ptr,
    reverse_iterator_b9e7,
};
use crate::src::torque::copies::lib::__vector::vector::vector_const_Type_ptr;
use crate::src::torque::copies::lib::map::map_string_Symbol;

// The intention of the base::iterator_range class is to encapsulate two
// iterators so that the range defined by the iterators can be used like
// a regular STL container (actually only a subset of the full container
// functionality is available usually).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_150e {
    pub begin_: reverse_iterator_b9e7,
    pub end_: reverse_iterator_b9e7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_51f0 {
    pub begin_: reverse_iterator___wrap_iter_const_string_ptr,
    pub end_: reverse_iterator___wrap_iter_const_string_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_6e64 {
    pub begin_: reverse_iterator___wrap_iter_const_Type_ptr_ptr,
    pub end_: reverse_iterator___wrap_iter_const_Type_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_4f5c {
    pub begin_: reverse_iterator___wrap_iter_string_ptr,
    pub end_: reverse_iterator___wrap_iter_string_ptr,
}

impl iterator_range_150e {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_b9e7, end: reverse_iterator_b9e7) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_51f0 {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator___wrap_iter_const_string_ptr,
        end: reverse_iterator___wrap_iter_const_string_ptr,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_6e64 {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator___wrap_iter_const_Type_ptr_ptr,
        end: reverse_iterator___wrap_iter_const_Type_ptr_ptr,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_4f5c {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator___wrap_iter_string_ptr,
        end: reverse_iterator___wrap_iter_string_ptr,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_150e {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_b9e7 { self.begin_ }
}

impl iterator_range_51f0 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator___wrap_iter_const_string_ptr { self.begin_ }
}

impl iterator_range_6e64 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator___wrap_iter_const_Type_ptr_ptr { self.begin_ }
}

impl iterator_range_4f5c {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator___wrap_iter_string_ptr { self.begin_ }
}

impl iterator_range_150e {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_b9e7 { self.end_ }
}

impl iterator_range_51f0 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator___wrap_iter_const_string_ptr { self.end_ }
}

impl iterator_range_6e64 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator___wrap_iter_const_Type_ptr_ptr { self.end_ }
}

impl iterator_range_4f5c {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator___wrap_iter_string_ptr { self.end_ }
}

pub unsafe fn make_iterator_range_de9e(
    begin: reverse_iterator_b9e7,
    end: reverse_iterator_b9e7,
) -> iterator_range_150e {
    iterator_range_150e::new(begin, end)
}

pub unsafe fn make_iterator_range_c927(
    begin: reverse_iterator___wrap_iter_const_string_ptr,
    end: reverse_iterator___wrap_iter_const_string_ptr,
) -> iterator_range_51f0 {
    iterator_range_51f0::new(begin, end)
}

pub unsafe fn make_iterator_range_4a8b(
    begin: reverse_iterator___wrap_iter_const_Type_ptr_ptr,
    end: reverse_iterator___wrap_iter_const_Type_ptr_ptr,
) -> iterator_range_6e64 {
    iterator_range_6e64::new(begin, end)
}

pub unsafe fn make_iterator_range_2c78(
    begin: reverse_iterator___wrap_iter_string_ptr,
    end: reverse_iterator___wrap_iter_string_ptr,
) -> iterator_range_4f5c {
    iterator_range_4f5c::new(begin, end)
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
pub unsafe fn Reversed_const_vector_const_Type_ptr(t: *const vector_const_Type_ptr) -> iterator_range_6e64 {
    make_iterator_range_4a8b(rbegin_vector_const_Type_ptr(t), rend_vector_const_Type_ptr(t))
}

pub unsafe fn Reversed_const_vector_string(t: *const vector_string) -> iterator_range_51f0 {
    make_iterator_range_c927(rbegin_vector_string_57(t), rend_vector_string_71(t))
}

pub unsafe fn Reversed_map_string_Symbol(t: *mut map_string_Symbol) -> iterator_range_150e {
    make_iterator_range_de9e(rbegin_map_string_Symbol(t), rend_map_string_Symbol(t))
}

pub unsafe fn Reversed_vector_string(t: *mut vector_string) -> iterator_range_4f5c {
    make_iterator_range_2c78(rbegin_vector_string(t), rend_vector_string(t))
}
