//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::copies::lib::__utility::priority_tag::__priority_tag_1;
use crate::lib::__utility::pair::pair_e210;
use crate::lib::string::string;
use crate::src::copies::lib::__utility::pair::{pair_c2a6, pair_i32_usize};
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::copies::lib::__hash_table::{
    __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792,
    __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_841,
    __hash_table_u32_hash_u32_9f31___emplace_unique_u32_ref_Lambda_792,
    __hash_table_u32_hash_u32_9f31___emplace_unique_u32_ref_Lambda_841,
};
use crate::test_::cctest::copies::lib::__tree::{
    __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078,
    __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1090, __tree_4bb4___emplace_unique_b9af_Lambda_1078,
    __tree_4bb4___emplace_unique_b9af_Lambda_1090, __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078,
    __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1090,
    __tree_6eee___emplace_unique_pair_string_usize_Lambda_1078,
    __tree_6eee___emplace_unique_pair_string_usize_Lambda_1090,
    __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078,
    __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1090,
};
use crate::test_::cctest::copies::lib::__utility::pair::{
    __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6, pair_13e6, pair_4420, pair_4dcc, pair_c6e2, pair_ed71,
};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolInfo;
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;

pub unsafe fn __try_key_extraction_impl_isize_21d4(
    p1: __priority_tag_1,
    __with_key: __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792,
    p3: __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_841,
    __arg: *mut isize,
) -> pair_13e6 {
    __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_u32_1d10(
    p1: __priority_tag_1,
    __with_key: __hash_table_u32_hash_u32_9f31___emplace_unique_u32_ref_Lambda_792,
    p3: __hash_table_u32_hash_u32_9f31___emplace_unique_u32_ref_Lambda_841,
    __arg: *const u32,
) -> pair_c2a6 {
    __hash_table_u32_hash_u32_9f31___emplace_unique_u32_ref_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_const_void_ptr_4acd(
    p1: __priority_tag_1,
    __with_key: __tree_4bb4___emplace_unique_b9af_Lambda_1078,
    p3: __tree_4bb4___emplace_unique_b9af_Lambda_1090,
    __arg: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
) -> pair_c6e2 {
    __tree_4bb4___emplace_unique_b9af_Lambda_1078::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32_51a2(
    p1: __priority_tag_1,
    __with_key: __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078,
    p3: __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1090,
    __arg: *mut pair_i32_usize,
) -> pair_4420 {
    __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_07f5(
    p1: __priority_tag_1,
    __with_key: __tree_6eee___emplace_unique_pair_string_usize_Lambda_1078,
    p3: __tree_6eee___emplace_unique_pair_string_usize_Lambda_1090,
    __arg: *mut pair_string_usize,
) -> pair_e210 {
    __tree_6eee___emplace_unique_pair_string_usize_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_66c2(
    p1: __priority_tag_1,
    __with_key: __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078,
    p3: __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1090,
    __arg1: *mut string,
    __arg2: *mut *mut CcTest,
) -> pair_4dcc {
    __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_ef02(
    p1: __priority_tag_1,
    __with_key: __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078,
    p3: __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1090,
    __arg1: *const string,
    __arg2: *mut RegexParser_SymbolInfo,
) -> pair_ed71 {
    __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

// This function tries extracting the given _KeyT from _Args...
// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
//
// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_const_void_ptr_a3ec(
    __with_key: __tree_4bb4___emplace_unique_b9af_Lambda_1078,
    __without_key: __tree_4bb4___emplace_unique_b9af_Lambda_1090,
    __args: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
) -> pair_c6e2 {
    __try_key_extraction_impl_const_void_ptr_4acd(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_Lambda_pair_i32_usize(
    __with_key: __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078,
    __without_key: __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1090,
    __args: *mut pair_i32_usize,
) -> pair_4420 {
    __try_key_extraction_impl_i32_51a2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_isize_Lambda_Lambda_isize(
    __with_key: __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792,
    __without_key: __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_841,
    __args: *mut isize,
) -> pair_13e6 {
    __try_key_extraction_impl_isize_21d4(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_6719(
    __with_key: __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078,
    __without_key: __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1090,
    __args: *const string,
    __args_4: *mut RegexParser_SymbolInfo,
) -> pair_ed71 {
    __try_key_extraction_impl_string_ef02(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_e4ff(
    __with_key: __tree_6eee___emplace_unique_pair_string_usize_Lambda_1078,
    __without_key: __tree_6eee___emplace_unique_pair_string_usize_Lambda_1090,
    __args: *mut pair_string_usize,
) -> pair_e210 {
    __try_key_extraction_impl_string_07f5(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_43ef(
    __with_key: __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078,
    __without_key: __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1090,
    __args: *mut string,
    __args_4: *mut *mut CcTest,
) -> pair_4dcc {
    __try_key_extraction_impl_string_66c2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_u32_Lambda_Lambda_u32_ref(
    __with_key: __hash_table_u32_hash_u32_9f31___emplace_unique_u32_ref_Lambda_792,
    __without_key: __hash_table_u32_hash_u32_9f31___emplace_unique_u32_ref_Lambda_841,
    __args: *const u32,
) -> pair_c2a6 {
    __try_key_extraction_impl_u32_1d10(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}
