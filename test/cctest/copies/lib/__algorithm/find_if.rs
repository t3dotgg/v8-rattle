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
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::valid_range::__Cr___assume_valid_range_T_T_56_eac0f;
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::test_::cctest::copies::lib::__type_traits::invoke::__invoke_Lambda_ref_SymbolVectorElem_ref;
use crate::test_::cctest::test_disasm_regex_helper::{RegexParser_ProcessSymbol_Lambda, RegexParser_SymbolVectorElem};

#[inline]
pub unsafe fn __find_if_c94d(
    mut __first: __wrap_iter<*mut RegexParser_SymbolVectorElem>,
    mut __last: __wrap_iter<*mut RegexParser_SymbolVectorElem>,
    __pred: *mut RegexParser_ProcessSymbol_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut RegexParser_SymbolVectorElem> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut RegexParser_SymbolVectorElem>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<RegexParser_SymbolVectorElem>(__first, __last) {
        if __invoke_Lambda_ref_SymbolVectorElem_ref(
            __pred,
            __invoke___identity_ref::<*mut RegexParser_SymbolVectorElem>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut RegexParser_SymbolVectorElem>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn find_if_d616(
    __first: __wrap_iter<*mut RegexParser_SymbolVectorElem>,
    __last: __wrap_iter<*mut RegexParser_SymbolVectorElem>,
    __pred: *mut RegexParser_ProcessSymbol_Lambda,
) -> __wrap_iter<*mut RegexParser_SymbolVectorElem> {
    __find_if_c94d(__first, __last, __pred, rt::zeroed!(__identity))
}
