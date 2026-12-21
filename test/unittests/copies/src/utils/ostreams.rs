// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/ostreams.h

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::ostream::{ostream, print_str};
use crate::src::common::simd128;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::ostreams::PrintIteratorRange;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, SubType, ValType};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn print_i32(os: Ptr<ostream>, range: Ptr<PrintIteratorRange<Ptr<i32>>>) -> Ptr<ostream> {
    let mut separator = Ptr::new(rt::EMPTY.as_ptr());
    print_str(os, range.start_bracket);
    let mut it = range.start;
    while it != range.end {
        print_str(os, separator).shl_i32(*it);
        it = it.add(1);
        separator = range.separator;
    }
    print_str(os, range.end_bracket);
    os
}

pub unsafe fn print_field_type(
    os: Ptr<ostream>,
    range: Ptr<PrintIteratorRange<__wrap_iter<Ptr<FieldType>>>>,
) -> Ptr<ostream> {
    let mut separator = Ptr::new(rt::EMPTY.as_ptr());
    print_str(os, range.start_bracket);
    let it = range.start;
    while !eq_wrap_iter(it, range.end) {
        type_canonicalization_fuzztest::print_field_type(print_str(os, separator), it.deref());
        it.inc();
        separator = range.separator;
    }
    print_str(os, range.end_bracket);
    os
}

pub unsafe fn print_sub_type(
    os: Ptr<ostream>,
    range: Ptr<PrintIteratorRange<__wrap_iter<Ptr<SubType>>>>,
) -> Ptr<ostream> {
    let mut separator = Ptr::new(rt::EMPTY.as_ptr());
    print_str(os, range.start_bracket);
    let it = range.start;
    while !eq_wrap_iter(it, range.end) {
        type_canonicalization_fuzztest::print_sub_type(print_str(os, separator), it.deref());
        it.inc();
        separator = range.separator;
    }
    print_str(os, range.end_bracket);
    os
}

pub unsafe fn print_val_type(
    os: Ptr<ostream>,
    range: Ptr<PrintIteratorRange<__wrap_iter<Ptr<ValType>>>>,
) -> Ptr<ostream> {
    let mut separator = Ptr::new(rt::EMPTY.as_ptr());
    print_str(os, range.start_bracket);
    let it = range.start;
    while !eq_wrap_iter(it, range.end) {
        type_canonicalization_fuzztest::print_val_type(print_str(os, separator), it.deref());
        it.inc();
        separator = range.separator;
    }
    print_str(os, range.end_bracket);
    os
}

pub unsafe fn print_float32(os: Ptr<ostream>, range: Ptr<PrintIteratorRange<Ptr<Float32>>>) -> Ptr<ostream> {
    let mut separator = Ptr::new(rt::EMPTY.as_ptr());
    print_str(os, range.start_bracket);
    let mut it = range.start;
    while it != range.end {
        boxed_float::print_float32(print_str(os, separator), it);
        it = it.add(1);
        separator = range.separator;
    }
    print_str(os, range.end_bracket);
    os
}

pub unsafe fn print_simd128(os: Ptr<ostream>, range: Ptr<PrintIteratorRange<Ptr<Simd128>>>) -> Ptr<ostream> {
    let mut separator = Ptr::new(rt::EMPTY.as_ptr());
    print_str(os, range.start_bracket);
    let mut it = range.start;
    while it != range.end {
        simd128::print_simd128(print_str(os, separator), it);
        it = it.add(1);
        separator = range.separator;
    }
    print_str(os, range.end_bracket);
    os
}
