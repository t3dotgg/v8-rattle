// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-meta-programming/string-literal.h

use crate::lib::array::array;

/// This class provides a way to pass compile time string literals to templates
/// using extended non-type template parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteral<const N: usize> {
    /// `data` cannot be private to satisify requirements of a structural type.
    pub data: array<i8, N>,
}

impl<const N: usize> StringLiteral<N> {
    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i8 { array::<i8, N>::data_const(&raw const (*this).data) }
}

pub static STRING_LITERAL_11_VALUE: rt::Const<StringLiteral<11>> =
    rt::Const::new(StringLiteral::<11> { data: array::<i8, 11> { __elems: rt::chars(b"graph-zone") } });

pub static STRING_LITERAL_13_VALUE: rt::Const<StringLiteral<13>> =
    rt::Const::new(StringLiteral::<13> { data: array::<i8, 13> { __elems: rt::chars(b"codegen-zone") } });

pub static STRING_LITERAL_17_VALUE: rt::Const<StringLiteral<17>> =
    rt::Const::new(StringLiteral::<17> { data: array::<i8, 17> { __elems: rt::chars(b"instruction-zone") } });

pub static STRING_LITERAL_25_VALUE: rt::Const<StringLiteral<25>> =
    rt::Const::new(StringLiteral::<25> { data: array::<i8, 25> { __elems: rt::chars(b"register-allocation-zone") } });
