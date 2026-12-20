// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_set

use crate::lib::__hash_table::{
    __hash_const_iterator_74fe, __hash_const_iterator___hash_node_OpIndex_void_ptr_ptr,
    __hash_const_iterator___hash_node_i32_void_ptr_ptr, __hash_table_1023, __hash_table_OpIndex_a08c,
    __hash_table_i32_hash_i32_f592, __hash_table_string_e946, __hash_table_u32_hash_u32_9f31,
    __hash_table_usize_hash_usize_091a,
};
use crate::lib::__utility::pair::pair;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::unordered_set::{
    unordered_set_2a82, unordered_set_OpIndex_hash_OpIndex, unordered_set_const_HeapEntry_ptr,
    unordered_set_const_i8_ptr, unordered_set_i32, unordered_set_string, unordered_set_u32, unordered_set_usize,
};
use crate::src::common::globals::InlineCacheState;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::wasm::value_type::CanonicalTypeIndex;

impl rt::Destroy for unordered_set_const_i8_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_const_i8_ptr) { unordered_set_const_i8_ptr::__Cr_dtor_eee2f(this) }
}

impl rt::Destroy for unordered_set_const_HeapEntry_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_const_HeapEntry_ptr) {
        unordered_set_const_HeapEntry_ptr::__Cr_dtor_eee2f(this)
    }
}

impl rt::Destroy for unordered_set_OpIndex_hash_OpIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_OpIndex_hash_OpIndex) {
        unordered_set_OpIndex_hash_OpIndex::__Cr_dtor_eee2f(this)
    }
}

impl rt::Destroy for unordered_set_2a82 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_2a82) { unordered_set_2a82::__Cr_dtor_eee2f(this) }
}

impl unordered_set_OpIndex_hash_OpIndex {
    #[inline]
    pub unsafe fn __Cr_insert_OpIndex_ref_0a5bd(
        this: *mut Self,
        __x: *const OpIndex,
    ) -> pair<__hash_const_iterator___hash_node_OpIndex_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_OpIndex_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_OpIndex_a08c::__emplace_unique_OpIndex_ref(&raw mut (*this).__table_, __x),
        )
    }
}

impl unordered_set_2a82 {
    #[inline]
    pub unsafe fn insert_CanonicalTypeIndex_ref(
        this: *mut Self,
        __x: *const CanonicalTypeIndex,
    ) -> pair<__hash_const_iterator_74fe, bool> {
        pair::<__hash_const_iterator_74fe, bool>::__Cr_new_T_185_0b785(
            __hash_table_1023::__emplace_unique_CanonicalTypeIndex_ref(&raw mut (*this).__table_, __x),
        )
    }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn erase_string_ref(this: *mut Self, __k: *const basic_string<i8>) -> usize {
        __hash_table_string_e946::__Cr___erase_unique_string_string_ref_1941_1853c(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        __hash_table_string_e946::__reserve_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn find_InlineCacheState_ref(
        this: *mut Self,
        __k: *const InlineCacheState,
    ) -> __hash_const_iterator___hash_node_i32_void_ptr_ptr {
        __hash_const_iterator___hash_node_i32_void_ptr_ptr::__Cr_new_T_f085d(
            __hash_table_i32_hash_i32_f592::find_InlineCacheState(&raw mut (*this).__table_, __k),
        )
    }

    #[inline]
    pub unsafe fn find_InlineCacheState_ref_const(
        this: *const Self,
        __k: *const InlineCacheState,
    ) -> __hash_const_iterator___hash_node_i32_void_ptr_ptr {
        __hash_table_i32_hash_i32_f592::__Cr_find_T_const_1813_6ecd3(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_usize {
    pub unsafe fn ctor_initializer_list_usize(this: *mut Self, __il: initializer_list<usize>) {
        (*this).__table_ = __hash_table_usize_hash_usize_091a::__Cr_new_b0c7b();
        Self::insert_const_usize_ptr(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_const_usize_ptr(this: *mut Self, mut __first: *const usize, __last: *const usize) {
        while __first != __last {
            __hash_table_usize_hash_usize_091a::__emplace_unique_usize_ref_usize_ref_790(
                &raw mut (*this).__table_,
                __first,
            );
            __first = __first.add(1);
        }
    }
}

impl unordered_set_u32 {
    pub unsafe fn ctor_initializer_list_NodeType(this: *mut Self, __il: initializer_list<u32>) {
        (*this).__table_ = __hash_table_u32_hash_u32_9f31::__Cr_new_b0c7b();
        Self::insert_const_NodeType_ptr(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_const_NodeType_ptr(this: *mut Self, mut __first: *const NodeType, __last: *const NodeType) {
        while __first != __last {
            __hash_table_u32_hash_u32_9f31::__emplace_unique_NodeType_ref(&raw mut (*this).__table_, __first);
            __first = __first.add(1);
        }
    }
}
