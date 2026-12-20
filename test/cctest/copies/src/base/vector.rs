// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::span::span_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{Vector_i8, Vector_u16};
use crate::src::copies::base::logging::CmpGEImpl_i32_usize;
use crate::src::copies::lib::array::array_i8_10;
use crate::test_::cctest::copies::lib::__algorithm::equal::equal_string_ptr_const_string_ptr;
use crate::test_::cctest::copies::lib::__iterator::data::data_vector_string;
use crate::test_::cctest::copies::lib::__iterator::size::size_vector_string;
use crate::test_::cctest::copies::lib::span::{span_const_i8_ptr, span_const_string, span_string};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_i8_ptr {
    pub span_: span_const_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_string {
    pub span_: span_const_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_string {
    pub span_: span_string,
}

impl Vector_const_i8_ptr {
    #[inline]
    pub unsafe fn new(data: *mut *const i8, length: usize) -> Self {
        Self { span_: span_const_i8_ptr::new_i8_ptr_ptr(data, length) }
    }
}

impl Vector_const_string {
    #[inline]
    pub unsafe fn new(data: *const string, length: usize) -> Self {
        Self { span_: span_const_string::new_const_string_ptr(data, length) }
    }
}

impl Vector_string {
    #[inline]
    pub unsafe fn new(data: *mut string, length: usize) -> Self {
        Self { span_: span_string::new_string_ptr(data, length) }
    }
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn new_i8_10(arr: *mut array_i8_10) -> Self { Self { span_: span_i8::new_i8_10(arr) } }
}

impl Vector_const_i8_ptr {
    // Returns the length of the vector. Only use this if you really need an
    // integer return value. Use {size()} otherwise.
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }

    // Returns the length of the vector as a size_t.
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }

    // Access individual vector elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut *const i8 { self.span_.op_index(index) }
}

impl Vector_const_string {
    // Returns a pointer to the start of the data in the vector.
    #[inline]
    pub unsafe fn begin(self) -> *const string { self.span_.data() }
}

impl Vector_string {
    #[inline]
    pub unsafe fn begin(self) -> *mut string { self.span_.data() }
}

impl Vector_const_string {
    // Returns a pointer past the end of the data in the vector.
    #[inline]
    pub unsafe fn end(self) -> *const string { self.span_.data().add(self.span_.size()) }
}

impl Vector_string {
    #[inline]
    pub unsafe fn end(self) -> *mut string { self.span_.data().add(self.span_.size()) }

    #[inline]
    pub unsafe fn op_eq_string(self, other: Vector_const_string) -> bool {
        equal_string_ptr_const_string_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

// For string literals, ArrayVector("foo") returns a vector ['f', 'o', 'o', \0]
// with length 4 and null-termination.
#[inline]
pub unsafe fn ArrayVector_const_i8_ptr_1(arr: *mut [*const i8; 1]) -> Vector_const_i8_ptr {
    Vector_const_i8_ptr::new(arr as *mut *const i8, 1)
}

#[inline]
pub unsafe fn ArrayVector_const_i8_ptr_2(arr: *mut [*const i8; 2]) -> Vector_const_i8_ptr {
    Vector_const_i8_ptr::new(arr as *mut *const i8, 2)
}

#[inline]
pub unsafe fn ArrayVector_const_i8_ptr_3(arr: *mut [*const i8; 3]) -> Vector_const_i8_ptr {
    Vector_const_i8_ptr::new(arr as *mut *const i8, 3)
}

#[inline]
pub unsafe fn ArrayVector_const_i8_ptr_4(arr: *mut [*const i8; 4]) -> Vector_const_i8_ptr {
    Vector_const_i8_ptr::new(arr as *mut *const i8, 4)
}

#[inline]
pub unsafe fn ArrayVector_const_i8_ptr_5(arr: *mut [*const i8; 5]) -> Vector_const_i8_ptr {
    Vector_const_i8_ptr::new(arr as *mut *const i8, 5)
}

#[inline]
pub unsafe fn ArrayVector_u16_3(arr: *mut [u16; 3]) -> Vector_u16 { Vector_u16::new(arr as *mut u16, 3) }

#[inline]
pub unsafe fn ArrayVector_u16_5(arr: *mut [u16; 5]) -> Vector_u16 { Vector_u16::new(arr as *mut u16, 5) }

// Construct a Vector from a start pointer and a size.
#[inline]
pub unsafe fn VectorOf_const_string(start: *const string, size: usize) -> Vector_const_string {
    Vector_const_string::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_string_string_ptr(start: *mut string, size: usize) -> Vector_string {
    Vector_string::new(start, size)
}

// Construct a Vector from anything compatible with std::data and std::size (ie,
// an array, or a container providing a {data()} and {size()} accessor).
#[inline]
pub unsafe fn VectorOf_vector_string_ref(c: *mut vector_string) -> Vector_string {
    VectorOf_string_string_ptr(data_vector_string(c), size_vector_string(c))
}

// Construct a Vector from an initializer list. The vector can obviously only be
// used as long as the initializer list is live. Valid uses include direct use
// in parameter lists: F(VectorOf({1, 2, 3}));
#[inline]
pub unsafe fn VectorOf_string(list: initializer_list_string) -> Vector_const_string {
    VectorOf_const_string(list.begin(), list.size())
}
