// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/ostreams.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::{Float32, op_shl};
use crate::src::utils::ostreams::PrintIteratorRange;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    FieldType, SubType, ValType, op_shl_FieldType, op_shl_SubType, op_shl_ValType,
};

pub unsafe fn op_shl_i32_ptr(os: *mut ostream, range: *const PrintIteratorRange<*mut i32>) -> *mut ostream {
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
    range: *const PrintIteratorRange<__wrap_iter<*const FieldType>>,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while !__Cr_op_eq_T_T_1f82b::<FieldType>(it, (*range).end) {
        op_shl_FieldType(op_shl_char_traits_i8_i8_ptr(os, separator), it.op_deref());
        __wrap_iter::<*const FieldType>::__Cr_op_inc_9f5ff(&raw mut it);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}

pub unsafe fn op_shl___wrap_iter_const_SubType_ptr(
    os: *mut ostream,
    range: *const PrintIteratorRange<__wrap_iter<*const SubType>>,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while !__Cr_op_eq_T_T_1f82b::<SubType>(it, (*range).end) {
        op_shl_SubType(op_shl_char_traits_i8_i8_ptr(os, separator), it.op_deref());
        __wrap_iter::<*const SubType>::__Cr_op_inc_9f5ff(&raw mut it);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}

pub unsafe fn op_shl___wrap_iter_const_ValType_ptr(
    os: *mut ostream,
    range: *const PrintIteratorRange<__wrap_iter<*const ValType>>,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while !__Cr_op_eq_T_T_1f82b::<ValType>(it, (*range).end) {
        op_shl_ValType(op_shl_char_traits_i8_i8_ptr(os, separator), it.op_deref());
        __wrap_iter::<*const ValType>::__Cr_op_inc_9f5ff(&raw mut it);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}

pub unsafe fn op_shl_Float32_ptr(os: *mut ostream, range: *const PrintIteratorRange<*mut Float32>) -> *mut ostream {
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

pub unsafe fn op_shl_Simd128_ptr(os: *mut ostream, range: *const PrintIteratorRange<*mut Simd128>) -> *mut ostream {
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
