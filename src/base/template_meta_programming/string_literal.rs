// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-meta-programming/string-literal.h

use crate::lib::array::__Cr_array_b7f31;

/// This class provides a way to pass compile time string literals to templates
/// using extended non-type template parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteral<const N: usize> {
    /// `data_` cannot be private to satisify requirements of a structural type.
    pub data_: __Cr_array_b7f31<i8, N>,
}

pub static StringLiteral_11_value: rt::Const<StringLiteral<11>> =
    rt::Const::new(StringLiteral::<11> { data_: __Cr_array_b7f31::<i8, 11> { __elems_: rt::chars(b"graph-zone") } });

pub static StringLiteral_13_value: rt::Const<StringLiteral<13>> =
    rt::Const::new(StringLiteral::<13> { data_: __Cr_array_b7f31::<i8, 13> { __elems_: rt::chars(b"codegen-zone") } });

pub static StringLiteral_17_value: rt::Const<StringLiteral<17>> = rt::Const::new(StringLiteral::<17> {
    data_: __Cr_array_b7f31::<i8, 17> { __elems_: rt::chars(b"instruction-zone") },
});

pub static StringLiteral_25_value: rt::Const<StringLiteral<25>> = rt::Const::new(StringLiteral::<25> {
    data_: __Cr_array_b7f31::<i8, 25> { __elems_: rt::chars(b"register-allocation-zone") },
});

impl<const N: usize> StringLiteral<N> {
    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i8 {
        __Cr_array_b7f31::<i8, N>::data_const(&raw const (*this).data_)
    }
}
