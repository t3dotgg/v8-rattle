// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find_if.h

use crate::lib::__functional::identity::__identity;
use crate::test_::cctest::copies::lib::__iterator::wrap_iter::{__wrap_iter_SymbolVectorElem_ptr, op_eq};
use crate::test_::cctest::copies::lib::__memory::valid_range::__assume_valid_range_4dc9;
use crate::test_::cctest::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_SymbolVectorElem_ref, __invoke___identity_ref_3b13,
};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_ProcessSymbol_Lambda;

#[inline]
pub unsafe fn __find_if_c94d(
    mut __first: __wrap_iter_SymbolVectorElem_ptr,
    mut __last: __wrap_iter_SymbolVectorElem_ptr,
    __pred: *mut RegexParser_ProcessSymbol_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_SymbolVectorElem_ptr {
    __assume_valid_range_4dc9(&raw mut __first, &raw mut __last);
    while !op_eq(__first, __last) {
        if __invoke_Lambda_ref_SymbolVectorElem_ref(__pred, __invoke___identity_ref_3b13(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_SymbolVectorElem_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn find_if_d616(
    __first: __wrap_iter_SymbolVectorElem_ptr,
    __last: __wrap_iter_SymbolVectorElem_ptr,
    __pred: *mut RegexParser_ProcessSymbol_Lambda,
) -> __wrap_iter_SymbolVectorElem_ptr {
    __find_if_c94d(__first, __last, __pred, &mut rt::zeroed!(__identity))
}
