// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-meta-programming/string-literal.h

use crate::src::copies::lib::array::{array_i8_11, array_i8_13, array_i8_17, array_i8_25};

// This class provides a way to pass compile time string literals to templates
// using extended non-type template parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteral_11 {
    // `data_` cannot be private to satisify requirements of a structural type.
    pub data_: array_i8_11,
}

pub static StringLiteral_11_value: rt::Const<StringLiteral_11> =
    rt::Const::new(StringLiteral_11 { data_: array_i8_11 { __elems_: rt::chars(b"graph-zone") } });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteral_13 {
    // `data_` cannot be private to satisify requirements of a structural type.
    pub data_: array_i8_13,
}

pub static StringLiteral_13_value: rt::Const<StringLiteral_13> =
    rt::Const::new(StringLiteral_13 { data_: array_i8_13 { __elems_: rt::chars(b"codegen-zone") } });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteral_17 {
    // `data_` cannot be private to satisify requirements of a structural type.
    pub data_: array_i8_17,
}

pub static StringLiteral_17_value: rt::Const<StringLiteral_17> =
    rt::Const::new(StringLiteral_17 { data_: array_i8_17 { __elems_: rt::chars(b"instruction-zone") } });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteral_25 {
    // `data_` cannot be private to satisify requirements of a structural type.
    pub data_: array_i8_25,
}

pub static StringLiteral_25_value: rt::Const<StringLiteral_25> =
    rt::Const::new(StringLiteral_25 { data_: array_i8_25 { __elems_: rt::chars(b"register-allocation-zone") } });

impl StringLiteral_11 {
    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i8 { array_i8_11::data_const(&raw const (*this).data_) }
}

impl StringLiteral_13 {
    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i8 { array_i8_13::data_const(&raw const (*this).data_) }
}

impl StringLiteral_17 {
    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i8 { array_i8_17::data(&raw const (*this).data_) }
}

impl StringLiteral_25 {
    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i8 { array_i8_25::data(&raw const (*this).data_) }
}
