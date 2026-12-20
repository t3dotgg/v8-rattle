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
use crate::lib::__hash_table::{
    __hash_iterator___hash_node_isize_void_ptr_ptr, __hash_iterator___hash_node_u32_void_ptr_ptr,
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792,
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841,
    __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792,
    __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_841,
};
use crate::lib::__tree::{
    __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078,
    __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1090, __tree_4bb4___emplace_unique_b9af_Lambda_1078,
    __tree_4bb4___emplace_unique_b9af_Lambda_1090, __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078,
    __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1090,
    __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078,
    __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1090, __tree_iterator_5673, __tree_iterator_72c6,
    __tree_iterator_7aa8, __tree_iterator_a890,
};
use crate::lib::__utility::pair::pair;
use crate::lib::string::basic_string;
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolInfo;
use crate::test_::cctest::test_sampler_api::SamplingTestHelper_CodeEventEntry;

pub unsafe fn __try_key_extraction_impl_isize_21d4(
    p1: __priority_tag_1,
    __with_key: __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792,
    p3: __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_841,
    __arg: *mut isize,
) -> pair<__hash_iterator___hash_node_isize_void_ptr_ptr, bool> {
    __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792::call_isize_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_u32_1d10(
    p1: __priority_tag_1,
    __with_key: __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792,
    p3: __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841,
    __arg: *const u32,
) -> pair<__hash_iterator___hash_node_u32_void_ptr_ptr, bool> {
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792::call_u32_ref_u32_ref_const(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_const_void_ptr_4acd(
    p1: __priority_tag_1,
    __with_key: __tree_4bb4___emplace_unique_b9af_Lambda_1078,
    p3: __tree_4bb4___emplace_unique_b9af_Lambda_1090,
    __arg: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
) -> pair<__tree_iterator_72c6, bool> {
    __tree_4bb4___emplace_unique_b9af_Lambda_1078::call_void_ptr_ref(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_51a2(
    p1: __priority_tag_1,
    __with_key: __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078,
    p3: __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1090,
    __arg: *mut pair<i32, usize>,
) -> pair<__tree_iterator_a890, bool> {
    __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078::call_i32_ref_pair_i32_usize_ref_const(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_66c2(
    p1: __priority_tag_1,
    __with_key: __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078,
    p3: __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1090,
    __arg1: *mut basic_string<i8>,
    __arg2: *mut *mut CcTest,
) -> pair<__tree_iterator_7aa8, bool> {
    __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078::call_string_ref_string_ref_CcTest_ptr_ref_const(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_ef02(
    p1: __priority_tag_1,
    __with_key: __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078,
    p3: __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1090,
    __arg1: *const basic_string<i8>,
    __arg2: *mut RegexParser_SymbolInfo,
) -> pair<__tree_iterator_5673, bool> {
    __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078::call_string_ref_string_ref_SymbolInfo_ref_const(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_const_void_ptr_a3ec(
    __with_key: __tree_4bb4___emplace_unique_b9af_Lambda_1078,
    __without_key: __tree_4bb4___emplace_unique_b9af_Lambda_1090,
    __args: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
) -> pair<__tree_iterator_72c6, bool> {
    __try_key_extraction_impl_const_void_ptr_4acd(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_Lambda_pair_i32_usize(
    __with_key: __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078,
    __without_key: __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1090,
    __args: *mut pair<i32, usize>,
) -> pair<__tree_iterator_a890, bool> {
    __try_key_extraction_impl_i32_51a2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_isize_Lambda_Lambda_isize(
    __with_key: __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792,
    __without_key: __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_841,
    __args: *mut isize,
) -> pair<__hash_iterator___hash_node_isize_void_ptr_ptr, bool> {
    __try_key_extraction_impl_isize_21d4(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_6719(
    __with_key: __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078,
    __without_key: __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1090,
    __args: *const basic_string<i8>,
    __args_4: *mut RegexParser_SymbolInfo,
) -> pair<__tree_iterator_5673, bool> {
    __try_key_extraction_impl_string_ef02(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_43ef(
    __with_key: __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078,
    __without_key: __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1090,
    __args: *mut basic_string<i8>,
    __args_4: *mut *mut CcTest,
) -> pair<__tree_iterator_7aa8, bool> {
    __try_key_extraction_impl_string_66c2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_u32_Lambda_Lambda_u32_ref(
    __with_key: __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792,
    __without_key: __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841,
    __args: *const u32,
) -> pair<__hash_iterator___hash_node_u32_void_ptr_ptr, bool> {
    __try_key_extraction_impl_u32_1d10(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}
