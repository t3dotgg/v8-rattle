// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::lib::map::{
    CcTestMapType, MapCodeEventEntry, MapIteratorCcTest, MapIteratorCodeEventEntry, MapIteratorSymbolInfo,
    MapIteratorUsizeI32, MapIteratorUsizeString, MapSymbolInfo, MapUsizeI32, MapUsizeString,
};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tree::{
    TreeCcTest, TreeCodeEventEntry, TreeNodeCcTest, TreeNodeCodeEventEntry, TreeNodeSymbolInfo, TreeNodeUsizeI32,
    TreeNodeUsizeString, TreeSymbolInfo, TreeUsizeI32, TreeUsizeString, __tree_iterator,
};
use crate::lib::utility::pair;
use crate::opaque::__value_type;
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::test_disasm_regex_helper::SymbolInfo;
use crate::test_::cctest::test_sampler_api::CodeEventEntry;

impl CcTestMapType {
    #[inline]
    pub unsafe fn emplace_cc_test(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut *mut CcTest,
    ) -> pair<MapIteratorCcTest, bool> {
        pair::<MapIteratorCcTest, bool>::from_pair::<
            __tree_iterator<__value_type<string, *mut CcTest>, *mut TreeNodeCcTest>,
        >(TreeCcTest::__emplace_unique_cc_test(&raw mut (*this).__tree, __args, __args_2))
    }
}

impl MapSymbolInfo {
    #[inline]
    pub unsafe fn emplace_symbol_info(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut SymbolInfo,
    ) -> pair<MapIteratorSymbolInfo, bool> {
        pair::<MapIteratorSymbolInfo, bool>::from_pair::<
            __tree_iterator<__value_type<string, SymbolInfo>, *mut TreeNodeSymbolInfo>,
        >(TreeSymbolInfo::__emplace_unique_symbol_info(&raw mut (*this).__tree, __args, __args_2))
    }
}

impl MapCodeEventEntry {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut pair<*const rt::c_void, CodeEventEntry>,
    ) -> pair<MapIteratorCodeEventEntry, bool> {
        pair::<MapIteratorCodeEventEntry, bool>::from_pair::<
            __tree_iterator<__value_type<*const rt::c_void, CodeEventEntry>, *mut TreeNodeCodeEventEntry>,
        >(TreeCodeEventEntry::__emplace_unique_void_value_type_code_event_entry(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn erase_k_void(this: *mut Self, __k: *const *const rt::c_void) -> usize {
        TreeCodeEventEntry::__erase_unique_void(&raw mut (*this).__tree, __k)
    }
}

impl MapUsizeI32 {
    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut pair<i32, usize>) -> pair<MapIteratorUsizeI32, bool> {
        pair::<MapIteratorUsizeI32, bool>::from_pair::<__tree_iterator<__value_type<i32, usize>, *mut TreeNodeUsizeI32>>(
            TreeUsizeI32::__emplace_unique_i32_value_type(&raw mut (*this).__tree, __p),
        )
    }
}

impl MapUsizeString {
    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut pair<string, usize>) -> pair<MapIteratorUsizeString, bool> {
        pair::<MapIteratorUsizeString, bool>::from_pair::<
            __tree_iterator<__value_type<string, usize>, *mut TreeNodeUsizeString>,
        >(TreeUsizeString::__emplace_unique_string_value_type_usize(&raw mut (*this).__tree, __p))
    }
}

impl rt::Destroy for MapUsizeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapUsizeI32) { MapUsizeI32::destroy_2::<allocator<TreeNodeUsizeI32>>(this) }
}
