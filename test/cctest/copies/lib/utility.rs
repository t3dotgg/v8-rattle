//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::lib::hash_table::HashTableEmplaceUniqueClosureNodeType;
use crate::lib::string::string;
use crate::lib::utility::{
    PairI32ValueTypeUsize, PairStringValueTypeCcTest, PairStringValueTypeSymbolInfo, PairStringValueTypeUsize,
    PairU32HashNodeHashIterator, PairVoidValueTypeCodeEventEntry, __priority_tag_1, pair,
};
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::test_disasm_regex_helper::SymbolInfo;
use crate::test_::cctest::test_sampler_api::CodeEventEntry;

impl rt::Destroy for pair<*const rt::c_void, CodeEventEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*const rt::c_void, CodeEventEntry>) {
        pair::<*const rt::c_void, CodeEventEntry>::destroy::<(), 0>(this)
    }
}

#[inline]
pub unsafe fn make_pair(
    ret: *mut pair<*const rt::c_void, CodeEventEntry>,
    __t1: *const rt::c_void,
    __t2: *mut CodeEventEntry,
) {
    *ret = pair::<*const rt::c_void, CodeEventEntry>::with_u1_ref_ref_2(__t1, __t2);
}

pub unsafe fn __try_key_extraction_impl(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureNodeType,
    p3: impl Fn(u32) -> PairU32HashNodeHashIterator + Copy,
    __arg: *const u32,
) -> PairU32HashNodeHashIterator {
    HashTableEmplaceUniqueClosureNodeType::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_void(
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

pub unsafe fn __try_key_extraction_impl_closure_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut pair<i32, usize>) -> PairI32ValueTypeUsize + Copy,
    p3: impl Fn(pair<i32, usize>) -> PairI32ValueTypeUsize + Copy,
    __arg: *mut pair<i32, usize>,
) -> PairI32ValueTypeUsize {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut pair<string, usize>) -> PairStringValueTypeUsize + Copy,
    p3: impl Fn(*mut pair<string, usize>) -> PairStringValueTypeUsize + Copy,
    __arg: *mut pair<string, usize>,
) -> PairStringValueTypeUsize {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_arg1_basic_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut string, *mut *mut CcTest) -> PairStringValueTypeCcTest + Copy,
    p3: impl Fn(*mut string, *mut *mut CcTest) -> PairStringValueTypeCcTest + Copy,
    __arg1: *mut string,
    __arg2: *mut *mut CcTest,
) -> PairStringValueTypeCcTest {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_closure_arg1(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *const string, *mut SymbolInfo) -> PairStringValueTypeSymbolInfo + Copy,
    p3: impl Fn(*const string, *mut SymbolInfo) -> PairStringValueTypeSymbolInfo + Copy,
    __arg1: *const string,
    __arg2: *mut SymbolInfo,
) -> PairStringValueTypeSymbolInfo {
    __with_key(__arg1, __arg1, __arg2)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_void(
    __with_key: impl Fn(
        *const *const rt::c_void,
        *mut pair<*const rt::c_void, CodeEventEntry>,
    ) -> PairVoidValueTypeCodeEventEntry
    + Copy,
    __without_key: impl Fn(*mut pair<*const rt::c_void, CodeEventEntry>) -> PairVoidValueTypeCodeEventEntry + Copy,
    __args: *mut pair<*const rt::c_void, CodeEventEntry>,
) -> PairVoidValueTypeCodeEventEntry {
    __try_key_extraction_impl_closure_void(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32(
    __with_key: impl Fn(*const i32, *mut pair<i32, usize>) -> PairI32ValueTypeUsize + Copy,
    __without_key: impl Fn(pair<i32, usize>) -> PairI32ValueTypeUsize + Copy,
    __args: *mut pair<i32, usize>,
) -> PairI32ValueTypeUsize {
    __try_key_extraction_impl_closure_i32(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string(
    __with_key: impl Fn(*const string, *const string, *mut SymbolInfo) -> PairStringValueTypeSymbolInfo + Copy,
    __without_key: impl Fn(*const string, *mut SymbolInfo) -> PairStringValueTypeSymbolInfo + Copy,
    __args: *const string,
    __args_2: *mut SymbolInfo,
) -> PairStringValueTypeSymbolInfo {
    __try_key_extraction_impl_closure_arg1(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_string_pair(
    __with_key: impl Fn(*const string, *mut pair<string, usize>) -> PairStringValueTypeUsize + Copy,
    __without_key: impl Fn(*mut pair<string, usize>) -> PairStringValueTypeUsize + Copy,
    __args: *mut pair<string, usize>,
) -> PairStringValueTypeUsize {
    __try_key_extraction_impl_closure_string(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_basic_string(
    __with_key: impl Fn(*const string, *mut string, *mut *mut CcTest) -> PairStringValueTypeCcTest + Copy,
    __without_key: impl Fn(*mut string, *mut *mut CcTest) -> PairStringValueTypeCcTest + Copy,
    __args: *mut string,
    __args_2: *mut *mut CcTest,
) -> PairStringValueTypeCcTest {
    __try_key_extraction_impl_closure_arg1_basic_string(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure(
    __with_key: HashTableEmplaceUniqueClosureNodeType,
    __without_key: impl Fn(u32) -> PairU32HashNodeHashIterator + Copy,
    __args: *const u32,
) -> PairU32HashNodeHashIterator {
    __try_key_extraction_impl(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}
