//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::lib::string::string;
use crate::lib::utility::{
    PairI32ValueTypeUsize, PairStringValueTypeCcTest, PairStringValueTypeSymbolInfo, PairStringValueTypeUsize,
    PairVoidValueTypeCodeEventEntry, __priority_tag_1, pair,
};
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::test_disasm_regex_helper::SymbolInfo;
use crate::test_::cctest::test_sampler_api::CodeEventEntry;

impl rt::Destroy for pair<*const rt::c_void, CodeEventEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*const rt::c_void, CodeEventEntry>) { pair::destroy::<(), 0>(this) }
}

#[inline]
pub unsafe fn make_pair(
    ret: *mut pair<*const rt::c_void, CodeEventEntry>,
    __t1: *const rt::c_void,
    __t2: *mut CodeEventEntry,
) {
    *ret = pair::with_u1_ref_ref_2(__t1, __t2);
}

pub unsafe fn __try_key_extraction_impl_void(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *const rt::c_void,
        *mut pair<*const rt::c_void, CodeEventEntry>,
    ) -> PairVoidValueTypeCodeEventEntry
    + Copy,
    p3: impl Fn(*mut pair<*const rt::c_void, CodeEventEntry>) -> PairVoidValueTypeCodeEventEntry + Copy,
    __arg: *mut pair<*const rt::c_void, CodeEventEntry>,
) -> PairVoidValueTypeCodeEventEntry {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut pair<i32, usize>) -> PairI32ValueTypeUsize + Copy,
    p3: impl Fn(pair<i32, usize>) -> PairI32ValueTypeUsize + Copy,
    __arg: *mut pair<i32, usize>,
) -> PairI32ValueTypeUsize {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut pair<string, usize>) -> PairStringValueTypeUsize + Copy,
    p3: impl Fn(*mut pair<string, usize>) -> PairStringValueTypeUsize + Copy,
    __arg: *mut pair<string, usize>,
) -> PairStringValueTypeUsize {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_arg1_basic_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut string, *mut *mut CcTest) -> PairStringValueTypeCcTest + Copy,
    p3: impl Fn(*mut string, *mut *mut CcTest) -> PairStringValueTypeCcTest + Copy,
    __arg1: *mut string,
    __arg2: *mut *mut CcTest,
) -> PairStringValueTypeCcTest {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_arg1(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *const string, *mut SymbolInfo) -> PairStringValueTypeSymbolInfo + Copy,
    p3: impl Fn(*const string, *mut SymbolInfo) -> PairStringValueTypeSymbolInfo + Copy,
    __arg1: *const string,
    __arg2: *mut SymbolInfo,
) -> PairStringValueTypeSymbolInfo {
    __with_key(__arg1, __arg1, __arg2)
}
