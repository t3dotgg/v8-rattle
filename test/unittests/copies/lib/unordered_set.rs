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
    __hash_const_iterator___hash_node_string_void_ptr_ptr, __hash_table_string_e946, __hash_table_usize_hash_usize_091a,
};
use crate::lib::string::string;
use crate::lib::unordered_set::{unordered_set_string, unordered_set_usize};
use crate::src::common::globals::InlineCacheState;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__hash_table::__hash_table_ff8a;
use crate::src::copies::lib::__utility::pair::pair_b7d9;
use crate::src::copies::lib::initializer_list::{initializer_list_NodeType, initializer_list_usize};
use crate::src::copies::lib::unordered_set::unordered_set_d5ea;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::test_::unittests::copies::lib::__hash_table::{
    __hash_const_iterator_1e82, __hash_const_iterator_348c, __hash_const_iterator_5ee0, __hash_const_iterator_6a76,
    __hash_const_iterator_6dce, __hash_const_iterator_a657, __hash_table_1023, __hash_table_1a75, __hash_table_92d1,
    __hash_table_InlineCacheState_18e2, __hash_table_NodeType_c645, __hash_table_OpIndex_a08c, __hash_table_ccf1,
    __hash_table_const_i8_ptr_b7fa,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_1001, pair_3bc3, pair_3dad, pair_5242, pair_8f58, pair_ae15,
};
use crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockJobHandle;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_const_i8_ptr {
    pub __table_: __hash_table_const_i8_ptr_b7fa,
}

impl rt::Destroy for unordered_set_const_i8_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_const_i8_ptr) { unordered_set_const_i8_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_const_HeapEntry_ptr {
    pub __table_: __hash_table_92d1,
}

impl rt::Destroy for unordered_set_const_HeapEntry_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_const_HeapEntry_ptr) { unordered_set_const_HeapEntry_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_InlineCacheState {
    pub __table_: __hash_table_InlineCacheState_18e2,
}

impl rt::Destroy for unordered_set_InlineCacheState {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_InlineCacheState) { unordered_set_InlineCacheState::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_OpIndex_hash_OpIndex {
    pub __table_: __hash_table_OpIndex_a08c,
}

impl rt::Destroy for unordered_set_OpIndex_hash_OpIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_OpIndex_hash_OpIndex) { unordered_set_OpIndex_hash_OpIndex::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_NodeType {
    pub __table_: __hash_table_NodeType_c645,
}

impl rt::Destroy for unordered_set_NodeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_NodeType) { unordered_set_NodeType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unordered_set_MockJobHandle_ptr_7b2e9 {
    pub __table_: __hash_table_1a75,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unordered_set_MockJobHandle_ptr_0e0cc {
    pub __table_: __hash_table_ccf1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_2a82 {
    pub __table_: __hash_table_1023,
}

impl rt::Destroy for unordered_set_2a82 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_2a82) { unordered_set_2a82::dtor(this) }
}

impl unordered_set_const_i8_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_const_i8_ptr_b7fa::new() } }
}

impl unordered_set_const_HeapEntry_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_92d1::new() } }
}

impl unordered_set_InlineCacheState {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_InlineCacheState_18e2::new() } }
}

impl unordered_set_OpIndex_hash_OpIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_OpIndex_a08c::new() } }
}

impl __Cr_unordered_set_MockJobHandle_ptr_7b2e9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1a75::new() } }
}

impl __Cr_unordered_set_MockJobHandle_ptr_0e0cc {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_ccf1::new() } }
}

impl unordered_set_2a82 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1023::new() } }
}

impl unordered_set_const_i8_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_const_i8_ptr_b7fa::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_const_HeapEntry_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_92d1::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_d5ea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_ff8a::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_InlineCacheState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_InlineCacheState_18e2::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_OpIndex_hash_OpIndex {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_OpIndex_a08c::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_NodeType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_NodeType_c645::dtor(&raw mut (*this).__table_); }
}

impl __Cr_unordered_set_MockJobHandle_ptr_7b2e9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1a75::dtor(&raw mut (*this).__table_); }
}

impl __Cr_unordered_set_MockJobHandle_ptr_0e0cc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_ccf1::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_2a82 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1023::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __hash_table_string_e946::__Cr_size_const_f994e(&raw const (*this).__table_) == 0
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __hash_table_string_e946::__Cr_size_const_f994e(&raw const (*this).__table_)
    }
}

impl unordered_set_NodeType {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_6dce {
        __hash_const_iterator_6dce::new(__hash_table_NodeType_c645::begin(&raw mut (*this).__table_))
    }
}

impl __Cr_unordered_set_MockJobHandle_ptr_7b2e9 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_348c {
        __hash_const_iterator_348c::new(__hash_table_1a75::begin(&raw mut (*this).__table_))
    }
}

impl __Cr_unordered_set_MockJobHandle_ptr_0e0cc {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_1e82 {
        __hash_const_iterator_1e82::new(__hash_table_ccf1::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_const_HeapEntry_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_6a76 {
        __hash_const_iterator_6a76::new(__hash_table_92d1::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_InlineCacheState {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_a657 {
        __hash_const_iterator_a657::new(__hash_table_InlineCacheState_18e2::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_NodeType {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_6dce {
        __hash_const_iterator_6dce::new(__hash_table_NodeType_c645::end(&raw mut (*this).__table_))
    }
}

impl __Cr_unordered_set_MockJobHandle_ptr_7b2e9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_348c {
        __hash_const_iterator_348c::new(__hash_table_1a75::end(&raw mut (*this).__table_))
    }
}

impl __Cr_unordered_set_MockJobHandle_ptr_0e0cc {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_1e82 {
        __hash_const_iterator_1e82::new(__hash_table_ccf1::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        __hash_table_string_e946::begin_const(&raw const (*this).__table_)
    }
}

impl unordered_set_const_i8_ptr {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_5ee0 {
        __hash_table_const_i8_ptr_b7fa::end(&raw const (*this).__table_)
    }
}

impl unordered_set_InlineCacheState {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_const_iterator_a657 {
        __hash_table_InlineCacheState_18e2::end_const(&raw const (*this).__table_)
    }
}

impl unordered_set_const_i8_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut *const i8) -> pair_3bc3 {
        pair_3bc3::new_e9b1(__hash_table_const_i8_ptr_b7fa::__emplace_unique_const_i8_ptr(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_const_HeapEntry_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut *const HeapEntry) -> pair_3dad {
        pair_3dad::new_7233(__hash_table_92d1::__emplace_unique_const_HeapEntry_ptr(&raw mut (*this).__table_, __x))
    }
}

impl __Cr_unordered_set_MockJobHandle_ptr_7b2e9 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut *mut MockPlatform_MockJobHandle) -> pair_1001 {
        pair_1001::new_2c85(__hash_table_1a75::__emplace_unique_MockJobHandle_ptr(&raw mut (*this).__table_, __x))
    }
}

impl __Cr_unordered_set_MockJobHandle_ptr_0e0cc {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __x: *mut *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
    ) -> pair_5242 {
        pair_5242::new_4e32(__hash_table_ccf1::__emplace_unique_MockJobHandle_ptr(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_InlineCacheState {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const InlineCacheState) -> pair_ae15 {
        pair_ae15::new_1591(__hash_table_InlineCacheState_18e2::__emplace_unique_InlineCacheState_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_OpIndex_hash_OpIndex {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const OpIndex) -> pair_b7d9 {
        pair_b7d9::new_a9b2(__hash_table_OpIndex_a08c::__emplace_unique_OpIndex_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_2a82 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const CanonicalTypeIndex) -> pair_8f58 {
        pair_8f58::new_d1bb(__hash_table_1023::__emplace_unique_CanonicalTypeIndex_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const string) -> usize {
        __hash_table_string_e946::__erase_unique_string(&raw mut (*this).__table_, __k)
    }
}

impl __Cr_unordered_set_MockJobHandle_ptr_7b2e9 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut MockPlatform_MockJobHandle) -> usize {
        __hash_table_1a75::__erase_unique_MockJobHandle_ptr(&raw mut (*this).__table_, __k)
    }
}

impl __Cr_unordered_set_MockJobHandle_ptr_0e0cc {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __k: *const *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
    ) -> usize {
        __hash_table_ccf1::__erase_unique_MockJobHandle_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_const_HeapEntry_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const HeapEntry) -> __hash_const_iterator_6a76 {
        __hash_const_iterator_6a76::new(__hash_table_92d1::find_const_HeapEntry_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_set_InlineCacheState {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const InlineCacheState) -> __hash_const_iterator_a657 {
        __hash_const_iterator_a657::new(__hash_table_InlineCacheState_18e2::find_InlineCacheState(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_set_const_i8_ptr {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *const i8) -> __hash_const_iterator_5ee0 {
        __hash_table_const_i8_ptr_b7fa::find_const_i8_ptr(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_InlineCacheState {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const InlineCacheState) -> __hash_const_iterator_a657 {
        __hash_table_InlineCacheState_18e2::find_InlineCacheState_const(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        __hash_table_string_e946::__reserve_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_usize {
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_usize) {
        (*this).__table_ = __hash_table_usize_hash_usize_091a::new();
        Self::insert_const_usize_ptr(this, __il.begin(), __il.end());
    }
}

impl unordered_set_NodeType {
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_NodeType) {
        (*this).__table_ = __hash_table_NodeType_c645::new();
        Self::insert_const_NodeType_ptr(this, __il.begin(), __il.end());
    }
}

impl unordered_set_usize {
    #[inline]
    pub unsafe fn insert_const_usize_ptr(this: *mut Self, mut __first: *const usize, __last: *const usize) {
        while __first != __last {
            __hash_table_usize_hash_usize_091a::__Cr___emplace_unique_usize_ref_usize_ref_790_322a0(
                &raw mut (*this).__table_,
                __first,
            );
            __first = __first.add(1);
        }
    }
}

impl unordered_set_NodeType {
    #[inline]
    pub unsafe fn insert_const_NodeType_ptr(this: *mut Self, mut __first: *const NodeType, __last: *const NodeType) {
        while __first != __last {
            __hash_table_NodeType_c645::__emplace_unique_NodeType_ref(&raw mut (*this).__table_, __first);
            __first = __first.add(1);
        }
    }
}
