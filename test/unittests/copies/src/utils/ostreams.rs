// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/ostreams.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::vector::Vector_i32;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::{Float32, op_shl};
use crate::test_::unittests::copies::lib::__iterator::access::{
    begin_Vector_Float32, begin_Vector_Simd128, begin_Vector_i32, begin_vector_FieldType, begin_vector_SubType,
    begin_vector_ValType, end_Vector_Float32, end_Vector_Simd128, end_Vector_i32, end_vector_FieldType,
    end_vector_SubType, end_vector_ValType,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_FieldType_ptr, __wrap_iter_const_SubType_ptr, __wrap_iter_const_ValType_ptr,
    op_eq___wrap_iter_const_FieldType_ptr_ref, op_eq___wrap_iter_const_SubType_ptr_ref,
    op_eq___wrap_iter_const_ValType_ptr_ref,
};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_FieldType, vector_SubType, vector_ValType};
use crate::test_::unittests::copies::src::base::vector::{Vector_Float32, Vector_Simd128};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{op_shl_FieldType, op_shl_SubType, op_shl_ValType};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintIteratorRange_i32_ptr {
    pub start: *mut i32,
    pub end: *mut i32,
    pub separator: *const i8,
    pub startBracket: *const i8,
    pub endBracket: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintIteratorRange___wrap_iter_const_FieldType_ptr {
    pub start: __wrap_iter_const_FieldType_ptr,
    pub end: __wrap_iter_const_FieldType_ptr,
    pub separator: *const i8,
    pub startBracket: *const i8,
    pub endBracket: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintIteratorRange___wrap_iter_const_SubType_ptr {
    pub start: __wrap_iter_const_SubType_ptr,
    pub end: __wrap_iter_const_SubType_ptr,
    pub separator: *const i8,
    pub startBracket: *const i8,
    pub endBracket: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintIteratorRange___wrap_iter_const_ValType_ptr {
    pub start: __wrap_iter_const_ValType_ptr,
    pub end: __wrap_iter_const_ValType_ptr,
    pub separator: *const i8,
    pub startBracket: *const i8,
    pub endBracket: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintIteratorRange_Float32_ptr {
    pub start: *mut Float32,
    pub end: *mut Float32,
    pub separator: *const i8,
    pub startBracket: *const i8,
    pub endBracket: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintIteratorRange_Simd128_ptr {
    pub start: *mut Simd128,
    pub end: *mut Simd128,
    pub separator: *const i8,
    pub startBracket: *const i8,
    pub endBracket: *const i8,
}

impl PrintIteratorRange_i32_ptr {
    #[inline]
    pub unsafe fn new(start: *mut i32, end: *mut i32) -> Self {
        Self { start, end, separator: c", ".as_ptr(), startBracket: c"[".as_ptr(), endBracket: c"]".as_ptr() }
    }
}

impl PrintIteratorRange___wrap_iter_const_FieldType_ptr {
    #[inline]
    pub unsafe fn new(start: __wrap_iter_const_FieldType_ptr, end: __wrap_iter_const_FieldType_ptr) -> Self {
        Self { start, end, separator: c", ".as_ptr(), startBracket: c"[".as_ptr(), endBracket: c"]".as_ptr() }
    }
}

impl PrintIteratorRange___wrap_iter_const_SubType_ptr {
    #[inline]
    pub unsafe fn new(start: __wrap_iter_const_SubType_ptr, end: __wrap_iter_const_SubType_ptr) -> Self {
        Self { start, end, separator: c", ".as_ptr(), startBracket: c"[".as_ptr(), endBracket: c"]".as_ptr() }
    }
}

impl PrintIteratorRange___wrap_iter_const_ValType_ptr {
    #[inline]
    pub unsafe fn new(start: __wrap_iter_const_ValType_ptr, end: __wrap_iter_const_ValType_ptr) -> Self {
        Self { start, end, separator: c", ".as_ptr(), startBracket: c"[".as_ptr(), endBracket: c"]".as_ptr() }
    }
}

impl PrintIteratorRange_Float32_ptr {
    #[inline]
    pub unsafe fn new(start: *mut Float32, end: *mut Float32) -> Self {
        Self { start, end, separator: c", ".as_ptr(), startBracket: c"[".as_ptr(), endBracket: c"]".as_ptr() }
    }
}

impl PrintIteratorRange_Simd128_ptr {
    #[inline]
    pub unsafe fn new(start: *mut Simd128, end: *mut Simd128) -> Self {
        Self { start, end, separator: c", ".as_ptr(), startBracket: c"[".as_ptr(), endBracket: c"]".as_ptr() }
    }
}

impl PrintIteratorRange___wrap_iter_const_FieldType_ptr {
    #[inline]
    pub unsafe fn WithoutBrackets(this: *mut Self) -> *mut Self {
        (*this).startBracket = rt::EMPTY.as_ptr();
        (*this).endBracket = rt::EMPTY.as_ptr();
        this
    }
}

impl PrintIteratorRange___wrap_iter_const_SubType_ptr {
    #[inline]
    pub unsafe fn WithoutBrackets(this: *mut Self) -> *mut Self {
        (*this).startBracket = rt::EMPTY.as_ptr();
        (*this).endBracket = rt::EMPTY.as_ptr();
        this
    }
}

impl PrintIteratorRange___wrap_iter_const_ValType_ptr {
    #[inline]
    pub unsafe fn WithoutBrackets(this: *mut Self) -> *mut Self {
        (*this).startBracket = rt::EMPTY.as_ptr();
        (*this).endBracket = rt::EMPTY.as_ptr();
        this
    }
}

// Print any collection which can be iterated via std::begin and std::end.
// {Iterator} is the common type of {std::begin} and {std::end} called on a
// {const T&}. This function is only instantiable if that type exists.
pub unsafe fn PrintCollection_vector_FieldType(
    collection: *const vector_FieldType,
) -> PrintIteratorRange___wrap_iter_const_FieldType_ptr {
    PrintIteratorRange___wrap_iter_const_FieldType_ptr::new(
        begin_vector_FieldType(collection),
        end_vector_FieldType(collection),
    )
}

pub unsafe fn PrintCollection_vector_SubType(
    collection: *const vector_SubType,
) -> PrintIteratorRange___wrap_iter_const_SubType_ptr {
    PrintIteratorRange___wrap_iter_const_SubType_ptr::new(
        begin_vector_SubType(collection),
        end_vector_SubType(collection),
    )
}

pub unsafe fn PrintCollection_vector_ValType(
    collection: *const vector_ValType,
) -> PrintIteratorRange___wrap_iter_const_ValType_ptr {
    PrintIteratorRange___wrap_iter_const_ValType_ptr::new(
        begin_vector_ValType(collection),
        end_vector_ValType(collection),
    )
}

pub unsafe fn PrintCollection_Vector_i32(collection: Vector_i32) -> PrintIteratorRange_i32_ptr {
    PrintIteratorRange_i32_ptr::new(begin_Vector_i32(collection), end_Vector_i32(collection))
}

pub unsafe fn PrintCollection_Vector_Float32(collection: Vector_Float32) -> PrintIteratorRange_Float32_ptr {
    PrintIteratorRange_Float32_ptr::new(begin_Vector_Float32(collection), end_Vector_Float32(collection))
}

pub unsafe fn PrintCollection_Vector_Simd128(collection: Vector_Simd128) -> PrintIteratorRange_Simd128_ptr {
    PrintIteratorRange_Simd128_ptr::new(begin_Vector_Simd128(collection), end_Vector_Simd128(collection))
}

pub unsafe fn op_shl_i32_ptr(os: *mut ostream, range: *const PrintIteratorRange_i32_ptr) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while it != (*range).end {
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, separator), *it);
        it = it.add(1);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}

pub unsafe fn op_shl___wrap_iter_const_FieldType_ptr(
    os: *mut ostream,
    range: *const PrintIteratorRange___wrap_iter_const_FieldType_ptr,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while !op_eq___wrap_iter_const_FieldType_ptr_ref(it, (*range).end) {
        op_shl_FieldType(op_shl_char_traits_i8_i8_ptr(os, separator), it.op_deref());
        __wrap_iter_const_FieldType_ptr::op_inc(&raw mut it);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}

pub unsafe fn op_shl___wrap_iter_const_SubType_ptr(
    os: *mut ostream,
    range: *const PrintIteratorRange___wrap_iter_const_SubType_ptr,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while !op_eq___wrap_iter_const_SubType_ptr_ref(it, (*range).end) {
        op_shl_SubType(op_shl_char_traits_i8_i8_ptr(os, separator), it.op_deref());
        __wrap_iter_const_SubType_ptr::op_inc(&raw mut it);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}

pub unsafe fn op_shl___wrap_iter_const_ValType_ptr(
    os: *mut ostream,
    range: *const PrintIteratorRange___wrap_iter_const_ValType_ptr,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while !op_eq___wrap_iter_const_ValType_ptr_ref(it, (*range).end) {
        op_shl_ValType(op_shl_char_traits_i8_i8_ptr(os, separator), it.op_deref());
        __wrap_iter_const_ValType_ptr::op_inc(&raw mut it);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}

pub unsafe fn op_shl_Float32_ptr(os: *mut ostream, range: *const PrintIteratorRange_Float32_ptr) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while it != (*range).end {
        op_shl(op_shl_char_traits_i8_i8_ptr(os, separator), it);
        it = it.add(1);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}

pub unsafe fn op_shl_Simd128_ptr(os: *mut ostream, range: *const PrintIteratorRange_Simd128_ptr) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while it != (*range).end {
        crate::src::common::simd128::op_shl(op_shl_char_traits_i8_i8_ptr(os, separator), it);
        it = it.add(1);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}
