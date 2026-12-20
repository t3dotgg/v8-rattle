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

use crate::lib::__tree::{
    __tree_0e0f, __tree_203a, __tree_4bb4, __tree_5b03, __tree_70e7, __tree_const_iterator_4338,
    __tree_const_iterator_b927, __tree_iterator_72c6,
};
use crate::lib::__utility::pair::{pair, pair_3665, pair_7df4, pair_91d8, pair_fd39};
use crate::lib::map::{
    __map_const_iterator, __map_iterator, map_const_void_ptr_CodeEventEntry, map_i32_usize, map_string_CcTest_ptr,
    map_string_SymbolInfo, multimap_usize_CodeEntryMapInfo,
};
use crate::lib::string::basic_string;
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolInfo;
use crate::test_::cctest::test_sampler_api::SamplingTestHelper_CodeEventEntry;

impl rt::Destroy for map_i32_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_i32_usize) { map_i32_usize::__Cr_dtor_d75ed(this) }
}

impl map_const_void_ptr_CodeEventEntry {
    #[inline]
    pub unsafe fn __Cr_dtor_84f23(this: *mut Self) { __tree_4bb4::__Cr_dtor_22b0f(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert_44dd(
        this: *mut Self,
        __p: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    ) -> pair_3665 {
        pair_3665::__Cr_new_T_185_7f1c3(__tree_4bb4::__emplace_unique_b9af(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn erase___map_iterator_da0a(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_72c6>,
    ) -> __map_iterator<__tree_iterator_72c6> {
        __map_iterator::<__tree_iterator_72c6>::new_T(__tree_4bb4::erase___tree_const_iterator_b927(
            &raw mut (*this).__tree_,
            __tree_const_iterator_b927::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn erase_void_ptr_ref(this: *mut Self, __k: *const *const rt::c_void) -> usize {
        __tree_4bb4::__erase_unique_const_void_ptr(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn find_void_ptr_ref(
        this: *mut Self,
        __k: *const *const rt::c_void,
    ) -> __map_iterator<__tree_iterator_72c6> {
        __map_iterator::<__tree_iterator_72c6>::new_T(__tree_4bb4::__Cr_find_T_1259_24ba7(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn upper_bound_void_ptr_ref(
        this: *mut Self,
        __k: *const *const rt::c_void,
    ) -> __map_iterator<__tree_iterator_72c6> {
        __map_iterator::<__tree_iterator_72c6>::new_T(__tree_4bb4::__upper_bound_unique_const_void_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl map_string_SymbolInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_676ba(this: *mut Self) { __tree_70e7::__Cr_dtor_42540(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn emplace_string_ref_SymbolInfo(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut RegexParser_SymbolInfo,
    ) -> pair_7df4 {
        pair_7df4::__Cr_new_T_185_7f1c3(__tree_70e7::__emplace_unique_string_ref_SymbolInfo(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_string_CcTest_ptr {
    #[inline]
    pub unsafe fn emplace_string_CcTest_ptr(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut *mut CcTest,
    ) -> pair_fd39 {
        pair_fd39::__Cr_new_T_185_7f1c3(__tree_0e0f::__emplace_unique_string_CcTest_ptr(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn find_const_i8_ptr_less_string_0(
        this: *const Self,
        __k: *const *const i8,
    ) -> __map_const_iterator<__tree_const_iterator_4338> {
        __map_const_iterator::<__tree_const_iterator_4338>::__Cr_new_T_dfe2f(
            __tree_0e0f::__Cr_find_const_i8_ptr_i8_ptr_ref_const_1267_7a9dd(&raw const (*this).__tree_, __k),
        )
    }
}

impl map_i32_usize {
    #[inline]
    pub unsafe fn insert_pair_i32_usize_0(this: *mut Self, __p: *mut pair<i32, usize>) -> pair_91d8 {
        pair_91d8::__Cr_new_T_185_7f1c3(__tree_5b03::__emplace_unique_pair_i32_usize(&raw mut (*this).__tree_, __p))
    }
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn __Cr_size_const_66cf5(this: *const Self) -> usize { __tree_203a::size(&raw const (*this).__tree_) }
}
