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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_platform::TracingController_TraceStateObserver;
use crate::lib::__hash_table::{
    __hash_const_iterator___hash_node_usize_void_ptr_ptr, __hash_table_string_e946, __hash_table_usize_hash_usize_091a,
};
use crate::lib::__iterator::erase_if_container::__libcpp_erase_if_container_b090;
use crate::lib::__memory::shared_ptr::{shared_ptr_EvaluateCallback, shared_ptr_WasmWrapperHandle};
use crate::lib::__utility::pair::{pair_69c6, pair_9f05};
use crate::lib::string::string;
use crate::lib::unordered_set::{unordered_set_string, unordered_set_usize};
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::compilation_dependencies::{
    CompilationDependencies_CompilationDependencyEqual, CompilationDependencies_CompilationDependencyHash,
    CompilationDependency,
};
use crate::src::compiler::escape_analysis_reducer::{NodeHashCache_NodeEquals, NodeHashCache_NodeHashCode};
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::copies::base::hashing::{hash_InlinedAllocation_ptr, hash_Node_ptr, hash_OpIndex, hash_const_Operation_ptr};
use crate::src::copies::lib::__functional::operations::{
    equal_to_18ea, equal_to_InlinedAllocation_ptr, equal_to_Node_ptr, equal_to_OpIndex,
    equal_to_Tagged_SourceTextModule, equal_to_const_Operation_ptr,
};
use crate::src::copies::lib::__hash_table::{
    __hash_const_iterator_0783, __hash_const_iterator_1061, __hash_const_iterator_3d6c, __hash_const_iterator_4621,
    __hash_const_iterator_5d3e, __hash_const_iterator_5ed3, __hash_const_iterator_602c, __hash_const_iterator_65bc,
    __hash_const_iterator_8a8b, __hash_const_iterator_9263, __hash_const_iterator___hash_node_Builtin_void_ptr_ptr,
    __hash_const_iterator___hash_node_OpIndex_void_ptr_ptr, __hash_const_iterator___hash_node_i32_ptr_void_ptr_ptr,
    __hash_const_iterator___hash_node_i32_void_ptr_ptr, __hash_const_iterator___hash_node_u32_void_ptr_ptr,
    __hash_const_iterator_a11d, __hash_const_iterator_a477, __hash_const_iterator_b415, __hash_const_iterator_c262,
    __hash_const_iterator_c6d5, __hash_const_iterator_c930, __hash_const_iterator_ca77, __hash_const_iterator_cac3,
    __hash_const_iterator_d0c6, __hash_const_iterator_d6f4, __hash_const_iterator_f3c8, __hash_const_iterator_f7d7,
    __hash_const_iterator_fc21, __hash_const_iterator_fe00, __hash_table_0965, __hash_table_1a95, __hash_table_2f5b,
    __hash_table_3152, __hash_table_364f, __hash_table_4119, __hash_table_5439, __hash_table_5b9a, __hash_table_7358,
    __hash_table_9c60, __hash_table_9cb6, __hash_table_Builtin_9c68, __hash_table_CanonicalGroup_c1c1,
    __hash_table_CodeEntry_ptr_0766, __hash_table_Handle_Module_e919, __hash_table_Handle_String__5826,
    __hash_table_Handle_String__624d, __hash_table_Isolate_ptr_f61a, __hash_table_NativeModule_ptr_3da6,
    __hash_table_Node_ptr_1960, __hash_table_Node_ptr_5837, __hash_table_Node_ptr_ad7a, __hash_table_OpIndex_66dc,
    __hash_table_String16_63bc, __hash_table_Tagged_Object_07b9, __hash_table_WasmCode_ptr_03fe,
    __hash_table_WeakPtr_ptr_2fcb, __hash_table_a359, __hash_table_a9f8, __hash_table_b25b, __hash_table_b6d8,
    __hash_table_c84c, __hash_table_const_Zone_ptr_c1a8, __hash_table_ea49, __hash_table_ff8a,
    __hash_table_i32_hash_i32_f592, __hash_table_i32_ptr_d7c2, __hash_table_u32_hash_u32_9f31,
    __hash_table_void_ptr_8737, op_ne___hash_const_iterator_65bc_ref,
    op_ne___hash_const_iterator___hash_node_OpIndex_void_ptr_ptr_ref,
    op_ne___hash_const_iterator___hash_node_u32_void_ptr_ptr_ref, op_ne___hash_const_iterator_d0c6_ref,
};
use crate::src::copies::lib::__utility::pair::{
    pair_1309, pair_1455, pair_1469, pair_17e8, pair_1b3a, pair_28c1, pair_2bd4, pair_3045, pair_3727, pair_3961,
    pair_624e, pair_6f3b, pair_73e5, pair_7ca0, pair_7e26, pair_8031, pair_8070, pair_8a67, pair_8f52, pair_9bcf,
    pair_9c6f, pair_a9ec, pair_abf4, pair_b78e, pair_b7d9, pair_d2f9, pair_d3d2, pair_d5ad, pair_db20, pair_e36f,
    pair_e8b3, pair_ed20, pair_f591, pair_f777,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    Handle_HeapObject, Handle_Module, Handle_String_, Handle_String__equal_to, Handle_String__hash,
};
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::inspector::string_16::String16;
use crate::src::logging::log::EnumerateCompiledFunctions_Lambda_2173;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, VirtualObject};
use crate::src::objects::module::{ModuleHandleEqual, ModuleHandleHash, Module_Hash};
use crate::src::objects::source_text_module::{StringHandleEqual, StringHandleHash};
use crate::src::objects::tagged::{
    Tagged_AbstractCode, Tagged_HeapObject, Tagged_Object, Tagged_SharedFunctionInfo, Tagged_SourceTextModule,
};
use crate::src::profiler::profile_generator::CodeEntry;
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalGroup, TypeCanonicalizer_CanonicalSingletonGroup};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_engine::WasmEngine_FreeNativeModule_Lambda;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{
    ZoneAllocator_Handle_Module, ZoneAllocator_Handle_String_, ZoneAllocator_InlinedAllocation_ptr,
    ZoneAllocator_Node_ptr, ZoneAllocator_OpIndex, ZoneAllocator_Tagged_SourceTextModule,
    ZoneAllocator_const_CompilationDependency_ptr, ZoneAllocator_const_Operation_ptr,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::DomainDispatcher_WeakPtr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_c981 {
    pub __table_: __hash_table_a9f8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_const_Zone_ptr {
    pub __table_: __hash_table_const_Zone_ptr_c1a8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_d5ea {
    pub __table_: __hash_table_ff8a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_2766 {
    pub __table_: __hash_table_5b9a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_const_BasicBlock_ptr {
    pub __table_: __hash_table_ea49,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_const_DeoptFrame_ptr {
    pub __table_: __hash_table_3152,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_const_VirtualObject_ptr {
    pub __table_: __hash_table_b6d8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_i32_ptr {
    pub __table_: __hash_table_i32_ptr_d7c2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_i32 {
    pub __table_: __hash_table_i32_hash_i32_f592,
}

impl rt::Destroy for unordered_set_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_i32) { unordered_set_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_b965 {
    pub __table_: __hash_table_5439,
}

impl rt::Destroy for unordered_set_b965 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_b965) { unordered_set_b965::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_shared_ptr_WasmWrapperHandle {
    pub __table_: __hash_table_7358,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_shared_ptr_EvaluateCallback {
    pub __table_: __hash_table_9c60,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_u32 {
    pub __table_: __hash_table_u32_hash_u32_9f31,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_TraceStateObserver_ptr {
    pub __table_: __hash_table_4119,
}

impl rt::Destroy for unordered_set_TraceStateObserver_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_TraceStateObserver_ptr) {
        unordered_set_TraceStateObserver_ptr::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_AllocationObserver_ptr {
    pub __table_: __hash_table_c84c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Builtin {
    pub __table_: __hash_table_Builtin_9c68,
}

impl rt::Destroy for unordered_set_Builtin {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_Builtin) { unordered_set_Builtin::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_CodeEntry_ptr_Hasher_Equals {
    pub __table_: __hash_table_CodeEntry_ptr_0766,
}

impl rt::Destroy for unordered_set_CodeEntry_ptr_Hasher_Equals {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_CodeEntry_ptr_Hasher_Equals) {
        unordered_set_CodeEntry_ptr_Hasher_Equals::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Handle_HeapObject_hash_equal_to {
    pub __table_: __hash_table_b25b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Handle_Module_a8af {
    pub __table_: __hash_table_Handle_Module_e919,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Handle_String__b2e5 {
    pub __table_: __hash_table_Handle_String__5826,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Handle_String__a37c {
    pub __table_: __hash_table_Handle_String__624d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Isolate_ptr {
    pub __table_: __hash_table_Isolate_ptr_f61a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Tagged_HeapObject_Hasher {
    pub __table_: __hash_table_1a95,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_21b2 {
    pub __table_: __hash_table_0965,
}

impl rt::Destroy for unordered_set_21b2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_21b2) { unordered_set_21b2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Tagged_NativeContext_Hasher {
    pub __table_: __hash_table_2f5b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Tagged_Object_Hasher {
    pub __table_: __hash_table_Tagged_Object_07b9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_2a12 {
    pub __table_: __hash_table_9cb6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Node_ptr {
    pub __table_: __hash_table_Node_ptr_1960,
}

impl rt::Destroy for unordered_set_Node_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_Node_ptr) { unordered_set_Node_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Node_ptr_a740 {
    pub __table_: __hash_table_Node_ptr_5837,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Node_ptr_50e2 {
    pub __table_: __hash_table_Node_ptr_ad7a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_OpIndex_1ff8 {
    pub __table_: __hash_table_OpIndex_66dc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_5dff {
    pub __table_: __hash_table_364f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_NativeModule_ptr {
    pub __table_: __hash_table_NativeModule_ptr_3da6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_CanonicalGroup_470c {
    pub __table_: __hash_table_CanonicalGroup_c1c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_29da {
    pub __table_: __hash_table_a359,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_WasmCode_ptr {
    pub __table_: __hash_table_WasmCode_ptr_03fe,
}

impl rt::Destroy for unordered_set_WasmCode_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_WasmCode_ptr) { unordered_set_WasmCode_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_WeakPtr_ptr {
    pub __table_: __hash_table_WeakPtr_ptr_2fcb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_String16 {
    pub __table_: __hash_table_String16_63bc,
}

impl rt::Destroy for unordered_set_String16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_String16) { unordered_set_String16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_void_ptr {
    pub __table_: __hash_table_void_ptr_8737,
}

impl unordered_set_c981 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_a9f8::new() } }
}

impl unordered_set_const_Zone_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_const_Zone_ptr_c1a8::new() } }
}

impl unordered_set_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_ea49::new() } }
}

impl unordered_set_const_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_3152::new() } }
}

impl unordered_set_const_VirtualObject_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_b6d8::new() } }
}

impl unordered_set_i32_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_i32_ptr_d7c2::new() } }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_i32_hash_i32_f592::new() } }
}

impl unordered_set_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_7358::new() } }
}

impl unordered_set_shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_9c60::new() } }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn __Cr_new_ceb98() -> Self { Self { __table_: __hash_table_string_e946::__Cr_new_5270e() } }
}

impl unordered_set_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_u32_hash_u32_9f31::new() } }
}

impl unordered_set_TraceStateObserver_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_4119::new() } }
}

impl unordered_set_AllocationObserver_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_c84c::new() } }
}

impl unordered_set_Builtin {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_Builtin_9c68::new() } }
}

impl unordered_set_CodeEntry_ptr_Hasher_Equals {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_CodeEntry_ptr_0766::new() } }
}

impl unordered_set_Handle_HeapObject_hash_equal_to {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_b25b::new() } }
}

impl unordered_set_Isolate_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_Isolate_ptr_f61a::new() } }
}

impl unordered_set_Tagged_HeapObject_Hasher {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1a95::new() } }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_0965::new() } }
}

impl unordered_set_Tagged_NativeContext_Hasher {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_2f5b::new() } }
}

impl unordered_set_Tagged_Object_Hasher {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_Tagged_Object_07b9::new() } }
}

impl unordered_set_Node_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_Node_ptr_1960::new() } }
}

impl unordered_set_NativeModule_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_NativeModule_ptr_3da6::new() } }
}

impl unordered_set_CanonicalGroup_470c {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_CanonicalGroup_c1c1::new() } }
}

impl unordered_set_29da {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_a359::new() } }
}

impl unordered_set_WasmCode_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_WasmCode_ptr_03fe::new() } }
}

impl unordered_set_WeakPtr_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_WeakPtr_ptr_2fcb::new() } }
}

impl unordered_set_String16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_String16_63bc::new() } }
}

impl unordered_set_void_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_void_ptr_8737::new() } }
}

impl unordered_set_Builtin {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __u: *const Self) {
        __hash_table_Builtin_9c68::ctor(&raw mut (*this).__table_, &raw const (*__u).__table_);
    }
}

impl unordered_set_CodeEntry_ptr_Hasher_Equals {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        __hash_table_CodeEntry_ptr_0766::ctor(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}

impl unordered_set_c981 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_a9f8::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_const_Zone_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_const_Zone_ptr_c1a8::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_2766 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_5b9a::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_ea49::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_const_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_3152::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_const_VirtualObject_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_b6d8::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_i32_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_i32_ptr_d7c2::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_i32_hash_i32_f592::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_b965 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_5439::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_7358::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_9c60::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_u32_hash_u32_9f31::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_TraceStateObserver_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_4119::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_AllocationObserver_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_c84c::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Builtin {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_Builtin_9c68::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_CodeEntry_ptr_Hasher_Equals {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_CodeEntry_ptr_0766::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Handle_HeapObject_hash_equal_to {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_b25b::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Handle_Module_a8af {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_Handle_Module_e919::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Handle_String__b2e5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_Handle_String__5826::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Isolate_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_Isolate_ptr_f61a::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Tagged_HeapObject_Hasher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1a95::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_0965::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Tagged_NativeContext_Hasher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_2f5b::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Tagged_Object_Hasher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_Tagged_Object_07b9::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_2a12 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_9cb6::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_Node_ptr_1960::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Node_ptr_a740 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_Node_ptr_5837::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Node_ptr_50e2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_Node_ptr_ad7a::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_OpIndex_1ff8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_OpIndex_66dc::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_NativeModule_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_NativeModule_ptr_3da6::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_CanonicalGroup_470c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_CanonicalGroup_c1c1::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_29da {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_a359::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_WasmCode_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_WasmCode_ptr_03fe::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_WeakPtr_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_WeakPtr_ptr_2fcb::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_String16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_String16_63bc::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_void_ptr_8737::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_TraceStateObserver_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *const Self) -> *mut Self {
        __hash_table_4119::op_assign(&raw mut (*this).__table_, &raw const (*__u).__table_);
        this
    }
}

impl unordered_set_Builtin {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        __hash_table_Builtin_9c68::op_assign(&raw mut (*this).__table_, &raw mut (*__u).__table_);
        this
    }
}

impl unordered_set_CodeEntry_ptr_Hasher_Equals {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        __hash_table_CodeEntry_ptr_0766::op_assign(&raw mut (*this).__table_, &raw mut (*__u).__table_);
        this
    }
}

impl unordered_set_OpIndex_1ff8 {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ZoneAllocator_OpIndex {
        ZoneAllocator_OpIndex::new___hash_node_OpIndex_void_ptr(*__hash_table_OpIndex_66dc::__node_alloc_const(
            &raw const (*this).__table_,
        ))
    }
}

impl unordered_set_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_ea49::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_set_shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_9c60::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_set_AllocationObserver_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_c84c::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_set_Handle_HeapObject_hash_equal_to {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_b25b::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_0965::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_set_WasmCode_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __hash_table_WasmCode_ptr_03fe::size_const(&raw const (*this).__table_) == 0
    }
}

impl unordered_set_String16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __hash_table_String16_63bc::size_const(&raw const (*this).__table_) == 0
    }
}

impl unordered_set_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_7358::size_const(&raw const (*this).__table_) }
}

impl unordered_set_u32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __hash_table_u32_hash_u32_9f31::size_const(&raw const (*this).__table_)
    }
}

impl unordered_set_CodeEntry_ptr_Hasher_Equals {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __hash_table_CodeEntry_ptr_0766::size_const(&raw const (*this).__table_)
    }
}

impl unordered_set_Isolate_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __hash_table_Isolate_ptr_f61a::size_const(&raw const (*this).__table_)
    }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_0965::size_const(&raw const (*this).__table_) }
}

impl unordered_set_Node_ptr_a740 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __hash_table_Node_ptr_5837::size_const(&raw const (*this).__table_)
    }
}

impl unordered_set_NativeModule_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __hash_table_NativeModule_ptr_3da6::size_const(&raw const (*this).__table_)
    }
}

impl unordered_set_CanonicalGroup_470c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __hash_table_CanonicalGroup_c1c1::size_const(&raw const (*this).__table_)
    }
}

impl unordered_set_29da {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_a359::size_const(&raw const (*this).__table_) }
}

impl unordered_set_WasmCode_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __hash_table_WasmCode_ptr_03fe::size_const(&raw const (*this).__table_)
    }
}

impl unordered_set_void_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __hash_table_void_ptr_8737::size_const(&raw const (*this).__table_)
    }
}

impl unordered_set_const_Zone_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_9263 {
        __hash_const_iterator_9263::new(__hash_table_const_Zone_ptr_c1a8::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_d5ea {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_fc21 {
        __hash_const_iterator_fc21::new(__hash_table_ff8a::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_i32_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator___hash_node_i32_ptr_void_ptr_ptr {
        __hash_const_iterator___hash_node_i32_ptr_void_ptr_ptr::new(__hash_table_i32_ptr_d7c2::begin(
            &raw mut (*this).__table_,
        ))
    }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator___hash_node_i32_void_ptr_ptr {
        __hash_const_iterator___hash_node_i32_void_ptr_ptr::new(__hash_table_i32_hash_i32_f592::begin(
            &raw mut (*this).__table_,
        ))
    }
}

impl unordered_set_shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_cac3 {
        __hash_const_iterator_cac3::new(__hash_table_9c60::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_TraceStateObserver_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_d6f4 {
        __hash_const_iterator_d6f4::new(__hash_table_4119::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_Builtin {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator___hash_node_Builtin_void_ptr_ptr {
        __hash_const_iterator___hash_node_Builtin_void_ptr_ptr::new(__hash_table_Builtin_9c68::begin(
            &raw mut (*this).__table_,
        ))
    }
}

impl unordered_set_CodeEntry_ptr_Hasher_Equals {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_f7d7 {
        __hash_const_iterator_f7d7::new(__hash_table_CodeEntry_ptr_0766::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_Isolate_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_b415 {
        __hash_const_iterator_b415::new(__hash_table_Isolate_ptr_f61a::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_d0c6 {
        __hash_const_iterator_d0c6::new(__hash_table_0965::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_Node_ptr_a740 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_8a8b {
        __hash_const_iterator_8a8b::new(__hash_table_Node_ptr_5837::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_5dff {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_5d3e {
        __hash_const_iterator_5d3e::new(__hash_table_364f::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_NativeModule_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_a11d {
        __hash_const_iterator_a11d::new(__hash_table_NativeModule_ptr_3da6::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_WasmCode_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_c6d5 {
        __hash_const_iterator_c6d5::new(__hash_table_WasmCode_ptr_03fe::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_WeakPtr_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_c930 {
        __hash_const_iterator_c930::new(__hash_table_WeakPtr_ptr_2fcb::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_void_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_a477 {
        __hash_const_iterator_a477::new(__hash_table_void_ptr_8737::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_const_Zone_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_9263 {
        __hash_const_iterator_9263::new(__hash_table_const_Zone_ptr_c1a8::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_d5ea {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_fc21 {
        __hash_const_iterator_fc21::new(__hash_table_ff8a::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_const_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_ca77 {
        __hash_const_iterator_ca77::new(__hash_table_3152::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_const_VirtualObject_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_4621 {
        __hash_const_iterator_4621::new(__hash_table_b6d8::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_i32_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator___hash_node_i32_ptr_void_ptr_ptr {
        __hash_const_iterator___hash_node_i32_ptr_void_ptr_ptr::new(__hash_table_i32_ptr_d7c2::end(
            &raw mut (*this).__table_,
        ))
    }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator___hash_node_i32_void_ptr_ptr {
        __hash_const_iterator___hash_node_i32_void_ptr_ptr::new(__hash_table_i32_hash_i32_f592::end(
            &raw mut (*this).__table_,
        ))
    }
}

impl unordered_set_shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_cac3 {
        __hash_const_iterator_cac3::new(__hash_table_9c60::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_TraceStateObserver_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_d6f4 {
        __hash_const_iterator_d6f4::new(__hash_table_4119::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_Builtin {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator___hash_node_Builtin_void_ptr_ptr {
        __hash_const_iterator___hash_node_Builtin_void_ptr_ptr::new(__hash_table_Builtin_9c68::end(
            &raw mut (*this).__table_,
        ))
    }
}

impl unordered_set_CodeEntry_ptr_Hasher_Equals {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_f7d7 {
        __hash_const_iterator_f7d7::new(__hash_table_CodeEntry_ptr_0766::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_Handle_String__b2e5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_1061 {
        __hash_const_iterator_1061::new(__hash_table_Handle_String__5826::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_Isolate_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_b415 {
        __hash_const_iterator_b415::new(__hash_table_Isolate_ptr_f61a::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_d0c6 {
        __hash_const_iterator_d0c6::new(__hash_table_0965::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_Tagged_Object_Hasher {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_f3c8 {
        __hash_const_iterator_f3c8::new(__hash_table_Tagged_Object_07b9::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_Node_ptr_a740 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_8a8b {
        __hash_const_iterator_8a8b::new(__hash_table_Node_ptr_5837::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_Node_ptr_50e2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_8a8b {
        __hash_const_iterator_8a8b::new(__hash_table_Node_ptr_ad7a::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_5dff {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_5d3e {
        __hash_const_iterator_5d3e::new(__hash_table_364f::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_NativeModule_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_a11d {
        __hash_const_iterator_a11d::new(__hash_table_NativeModule_ptr_3da6::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_WasmCode_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_c6d5 {
        __hash_const_iterator_c6d5::new(__hash_table_WasmCode_ptr_03fe::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_WeakPtr_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_c930 {
        __hash_const_iterator_c930::new(__hash_table_WeakPtr_ptr_2fcb::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_String16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_602c {
        __hash_const_iterator_602c::new(__hash_table_String16_63bc::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_void_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_a477 {
        __hash_const_iterator_a477::new(__hash_table_void_ptr_8737::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_const_iterator_c262 {
        __hash_table_7358::begin(&raw const (*this).__table_)
    }
}

impl unordered_set_Handle_HeapObject_hash_equal_to {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_const_iterator_5ed3 {
        __hash_table_b25b::begin(&raw const (*this).__table_)
    }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_const_iterator_d0c6 {
        __hash_table_0965::begin_const(&raw const (*this).__table_)
    }
}

impl unordered_set_OpIndex_1ff8 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_const_iterator___hash_node_OpIndex_void_ptr_ptr {
        __hash_table_OpIndex_66dc::begin_const(&raw const (*this).__table_)
    }
}

impl unordered_set_c981 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_3d6c {
        __hash_table_a9f8::end_const(&raw const (*this).__table_)
    }
}

impl unordered_set_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_65bc {
        __hash_table_ea49::end(&raw const (*this).__table_)
    }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_const_iterator___hash_node_i32_void_ptr_ptr {
        __hash_table_i32_hash_i32_f592::end_const(&raw const (*this).__table_)
    }
}

impl unordered_set_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_c262 {
        __hash_table_7358::end(&raw const (*this).__table_)
    }
}

impl unordered_set_u32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator___hash_node_u32_void_ptr_ptr {
        __hash_table_u32_hash_u32_9f31::end(&raw const (*this).__table_)
    }
}

impl unordered_set_Handle_HeapObject_hash_equal_to {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_5ed3 {
        __hash_table_b25b::end(&raw const (*this).__table_)
    }
}

impl unordered_set_Tagged_HeapObject_Hasher {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_d0c6 {
        __hash_table_1a95::end(&raw const (*this).__table_)
    }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_const_iterator_d0c6 {
        __hash_table_0965::end_const(&raw const (*this).__table_)
    }
}

impl unordered_set_OpIndex_1ff8 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator___hash_node_OpIndex_void_ptr_ptr {
        __hash_table_OpIndex_66dc::end_const(&raw const (*this).__table_)
    }
}

impl unordered_set_CanonicalGroup_470c {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_0783 {
        __hash_table_CanonicalGroup_c1c1::end(&raw const (*this).__table_)
    }
}

impl unordered_set_29da {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_fe00 {
        __hash_table_a359::end(&raw const (*this).__table_)
    }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn cend(this: *const Self) -> __hash_const_iterator___hash_node_i32_void_ptr_ptr {
        __hash_table_i32_hash_i32_f592::end_const(&raw const (*this).__table_)
    }

    #[inline]
    pub unsafe fn emplace_i32_ref(this: *mut Self, __args: *mut i32) -> pair_1309 {
        pair_1309::new_bf62(__hash_table_i32_hash_i32_f592::__Cr___emplace_unique_i32_ref_i32_ref_790_a3aac(
            &raw mut (*this).__table_,
            __args,
        ))
    }

    #[inline]
    pub unsafe fn emplace_i32(this: *mut Self, __args: *mut i32) -> pair_1309 {
        pair_1309::new_bf62(__hash_table_i32_hash_i32_f592::__emplace_unique_i32(&raw mut (*this).__table_, __args))
    }
}

impl unordered_set_b965 {
    #[inline]
    pub unsafe fn emplace_e766(
        this: *mut Self,
        __args: *mut Tagged_SharedFunctionInfo,
        __args_2: *mut Tagged_AbstractCode,
    ) -> pair_6f3b {
        pair_6f3b::new_d9b5(__hash_table_5439::__emplace_unique_4d9e(&raw mut (*this).__table_, __args, __args_2))
    }
}

impl unordered_set_u32 {
    #[inline]
    pub unsafe fn emplace_i32_ref(this: *mut Self, __args: *mut i32) -> pair_db20 {
        pair_db20::new_4190(__hash_table_u32_hash_u32_9f31::__emplace_unique_i32_ref(&raw mut (*this).__table_, __args))
    }
}

impl unordered_set_Builtin {
    #[inline]
    pub unsafe fn emplace_Builtin_ref(this: *mut Self, __args: *mut Builtin) -> pair_9bcf {
        pair_9bcf::new_110f(__hash_table_Builtin_9c68::__Cr___emplace_unique_Builtin_ref_Builtin_ref_790_80a8d(
            &raw mut (*this).__table_,
            __args,
        ))
    }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn emplace_Tagged_HeapObject_ref(this: *mut Self, __args: *mut Tagged_HeapObject) -> pair_1b3a {
        pair_1b3a::new_c47d(
            __hash_table_0965::__Cr___emplace_unique_Tagged_HeapObject_ref_Tagged_HeapObject_ref_790_9661e(
                &raw mut (*this).__table_,
                __args,
            ),
        )
    }
}

impl unordered_set_CanonicalGroup_470c {
    #[inline]
    pub unsafe fn emplace_CanonicalGroup_ref(
        this: *mut Self,
        __args: *mut TypeCanonicalizer_CanonicalGroup,
    ) -> pair_8f52 {
        pair_8f52::new_d0f5(__hash_table_CanonicalGroup_c1c1::__emplace_unique_CanonicalGroup_ref(
            &raw mut (*this).__table_,
            __args,
        ))
    }
}

impl unordered_set_29da {
    #[inline]
    pub unsafe fn emplace_CanonicalSingletonGroup_ref(
        this: *mut Self,
        __args: *mut TypeCanonicalizer_CanonicalSingletonGroup,
    ) -> pair_73e5 {
        pair_73e5::new_fd3e(__hash_table_a359::__emplace_unique_CanonicalSingletonGroup_ref(
            &raw mut (*this).__table_,
            __args,
        ))
    }
}

impl unordered_set_c981 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut *const MemoryChunk) -> pair_8070 {
        pair_8070::new_feb3(__hash_table_a9f8::__emplace_unique_const_MemoryChunk_ptr(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_2766 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut *const Operation) -> pair_28c1 {
        pair_28c1::new_d42d(__hash_table_5b9a::__emplace_unique_const_Operation_ptr(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn __Cr_insert_i32_ref_d5794(this: *mut Self, __x: *mut i32) -> pair_1309 {
        pair_1309::new_bf62(__hash_table_i32_hash_i32_f592::__emplace_unique_i32(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut shared_ptr_WasmWrapperHandle) -> pair_8031 {
        pair_8031::new_ab0b(__hash_table_7358::__emplace_unique_shared_ptr_WasmWrapperHandle(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_usize {
    #[inline]
    pub unsafe fn __Cr_insert_usize_ref_b7b15(this: *mut Self, __x: *mut usize) -> pair_69c6 {
        pair_69c6::new_62f1(__hash_table_usize_hash_usize_091a::__emplace_unique_usize(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_Handle_Module_a8af {
    #[inline]
    pub unsafe fn __Cr_insert_Handle_Module_ref_ef3af(this: *mut Self, __x: *mut Handle_Module) -> pair_a9ec {
        pair_a9ec::new_cdaf(__hash_table_Handle_Module_e919::__emplace_unique_Handle_Module(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Tagged_Object_Hasher {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut Tagged_Object) -> pair_624e {
        pair_624e::new_5e22(__hash_table_Tagged_Object_07b9::__emplace_unique_Tagged_Object(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Node_ptr {
    #[inline]
    pub unsafe fn __Cr_insert_Node_ptr_ref_7d640(this: *mut Self, __x: *mut *mut Node) -> pair_7e26 {
        pair_7e26::new_ce6b(__hash_table_Node_ptr_1960::__emplace_unique_Node_ptr(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_WasmCode_ptr {
    #[inline]
    pub unsafe fn __Cr_insert_WasmCode_ptr_ref_cae22(this: *mut Self, __x: *mut *mut WasmCode) -> pair_f777 {
        pair_f777::new_4067(__hash_table_WasmCode_ptr_03fe::__emplace_unique_WasmCode_ptr(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_WeakPtr_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut *mut DomainDispatcher_WeakPtr) -> pair_7ca0 {
        pair_7ca0::new_e2bc(__hash_table_WeakPtr_ptr_2fcb::__emplace_unique_WeakPtr_ptr(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_const_Zone_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *const Zone) -> pair_2bd4 {
        pair_2bd4::new_e2a9(__hash_table_const_Zone_ptr_c1a8::__emplace_unique_Zone_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_d5ea {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *const CompilationDependency) -> pair_e36f {
        pair_e36f::new_5490(__hash_table_ff8a::__emplace_unique_CompilationDependency_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *const BasicBlock) -> pair_17e8 {
        pair_17e8::new_d12b(__hash_table_ea49::__emplace_unique_BasicBlock_ptr_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_const_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *const DeoptFrame) -> pair_3727 {
        pair_3727::new_0125(__hash_table_3152::__emplace_unique_DeoptFrame_ptr_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_const_VirtualObject_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *const VirtualObject) -> pair_e8b3 {
        pair_e8b3::new_9797(__hash_table_b6d8::__emplace_unique_VirtualObject_ptr_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_i32_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut i32) -> pair_3961 {
        pair_3961::new_b0d4(__hash_table_i32_ptr_d7c2::__emplace_unique_i32_ptr_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn __Cr_insert_i32_ref_e32f5(this: *mut Self, __x: *const i32) -> pair_1309 {
        pair_1309::new_bf62(__hash_table_i32_hash_i32_f592::__Cr___emplace_unique_i32_ref_i32_ref_790_0b282(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const shared_ptr_EvaluateCallback) -> pair_ed20 {
        pair_ed20::new_2d79(__hash_table_9c60::__emplace_unique_shared_ptr_EvaluateCallback_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn __Cr_insert_string_ref_26f79(this: *mut Self, __x: *const string) -> pair_9f05 {
        pair_9f05::new_0071(__hash_table_string_e946::__Cr___emplace_unique_string_ref_string_ref_790_7bd09(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_TraceStateObserver_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut TracingController_TraceStateObserver) -> pair_d2f9 {
        pair_d2f9::new_7ba9(__hash_table_4119::__emplace_unique_TraceStateObserver_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_AllocationObserver_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut AllocationObserver) -> pair_d3d2 {
        pair_d3d2::new_6548(__hash_table_c84c::__emplace_unique_AllocationObserver_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Builtin {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const Builtin) -> pair_9bcf {
        pair_9bcf::new_110f(__hash_table_Builtin_9c68::__Cr___emplace_unique_Builtin_ref_Builtin_ref_790_b86b9(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_CodeEntry_ptr_Hasher_Equals {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut CodeEntry) -> pair_b78e {
        pair_b78e::new_6042(__hash_table_CodeEntry_ptr_0766::__emplace_unique_CodeEntry_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Handle_HeapObject_hash_equal_to {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const Handle_HeapObject) -> pair_3045 {
        pair_3045::new_763c(__hash_table_b25b::__emplace_unique_Handle_HeapObject_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_Handle_Module_a8af {
    #[inline]
    pub unsafe fn __Cr_insert_Handle_Module_ref_ec1d2(this: *mut Self, __x: *const Handle_Module) -> pair_a9ec {
        pair_a9ec::new_cdaf(__hash_table_Handle_Module_e919::__emplace_unique_Handle_Module_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Handle_String__b2e5 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const Handle_String_) -> pair_f591 {
        pair_f591::new_92c6(__hash_table_Handle_String__5826::__emplace_unique_Handle_String__ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Handle_String__a37c {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const Handle_String_) -> pair_f591 {
        pair_f591::new_92c6(__hash_table_Handle_String__624d::__emplace_unique_Handle_String__ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Isolate_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut Isolate) -> pair_9c6f {
        pair_9c6f::new_227d(__hash_table_Isolate_ptr_f61a::__emplace_unique_Isolate_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Tagged_HeapObject_Hasher {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const Tagged_HeapObject) -> pair_1b3a {
        pair_1b3a::new_c47d(__hash_table_1a95::__emplace_unique_Tagged_HeapObject_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const Tagged_HeapObject) -> pair_1b3a {
        pair_1b3a::new_c47d(
            __hash_table_0965::__Cr___emplace_unique_Tagged_HeapObject_ref_Tagged_HeapObject_ref_790_78d21(
                &raw mut (*this).__table_,
                __x,
            ),
        )
    }
}

impl unordered_set_2a12 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const Tagged_SourceTextModule) -> pair_d5ad {
        pair_d5ad::new_3634(__hash_table_9cb6::__emplace_unique_Tagged_SourceTextModule_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Node_ptr {
    #[inline]
    pub unsafe fn __Cr_insert_Node_ptr_ref_8ca78(this: *mut Self, __x: *const *mut Node) -> pair_7e26 {
        pair_7e26::new_ce6b(__hash_table_Node_ptr_1960::__emplace_unique_Node_ptr_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_Node_ptr_a740 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut Node) -> pair_7e26 {
        pair_7e26::new_ce6b(__hash_table_Node_ptr_5837::__emplace_unique_Node_ptr_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_Node_ptr_50e2 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut Node) -> pair_7e26 {
        pair_7e26::new_ce6b(__hash_table_Node_ptr_ad7a::__emplace_unique_Node_ptr_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_OpIndex_1ff8 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const OpIndex) -> pair_b7d9 {
        pair_b7d9::new_a9b2(__hash_table_OpIndex_66dc::__emplace_unique_OpIndex_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_5dff {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut InlinedAllocation) -> pair_1455 {
        pair_1455::new_c508(__hash_table_364f::__emplace_unique_InlinedAllocation_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_NativeModule_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut NativeModule) -> pair_1469 {
        pair_1469::new_3f14(__hash_table_NativeModule_ptr_3da6::__emplace_unique_NativeModule_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_WasmCode_ptr {
    #[inline]
    pub unsafe fn __Cr_insert_WasmCode_ptr_ref_3fd47(this: *mut Self, __x: *const *mut WasmCode) -> pair_f777 {
        pair_f777::new_4067(__hash_table_WasmCode_ptr_03fe::__emplace_unique_WasmCode_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_String16 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const String16) -> pair_abf4 {
        pair_abf4::new_938e(__hash_table_String16_63bc::__emplace_unique_String16_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_void_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut rt::c_void) -> pair_8a67 {
        pair_8a67::new_3088(__hash_table_void_ptr_8737::__emplace_unique_void_ptr_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_cac3) -> __hash_const_iterator_cac3 {
        __hash_const_iterator_cac3::new(__hash_table_9c60::erase(&raw mut (*this).__table_, __p))
    }
}

impl unordered_set_WasmCode_ptr {
    #[inline]
    pub unsafe fn erase___hash_const_iterator_c6d5(
        this: *mut Self,
        __p: __hash_const_iterator_c6d5,
    ) -> __hash_const_iterator_c6d5 {
        __hash_const_iterator_c6d5::new(__hash_table_WasmCode_ptr_03fe::erase(&raw mut (*this).__table_, __p))
    }
}

impl unordered_set_void_ptr {
    #[inline]
    pub unsafe fn erase___hash_const_iterator_a477(
        this: *mut Self,
        __p: __hash_const_iterator_a477,
    ) -> __hash_const_iterator_a477 {
        __hash_const_iterator_a477::new(__hash_table_void_ptr_8737::erase(&raw mut (*this).__table_, __p))
    }
}

impl unordered_set_c981 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *const MemoryChunk) -> usize {
        __hash_table_a9f8::__erase_unique_const_MemoryChunk_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_const_Zone_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *const Zone) -> usize {
        __hash_table_const_Zone_ptr_c1a8::__erase_unique_const_Zone_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_i32_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut i32) -> usize {
        __hash_table_i32_ptr_d7c2::__erase_unique_i32_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_i32_hash_i32_f592::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_TraceStateObserver_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut TracingController_TraceStateObserver) -> usize {
        __hash_table_4119::__erase_unique_TraceStateObserver_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_Isolate_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut Isolate) -> usize {
        __hash_table_Isolate_ptr_f61a::__erase_unique_Isolate_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const Tagged_HeapObject) -> usize {
        __hash_table_0965::__erase_unique_Tagged_HeapObject(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_Node_ptr_a740 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut Node) -> usize {
        __hash_table_Node_ptr_5837::__erase_unique_Node_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_NativeModule_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut NativeModule) -> usize {
        __hash_table_NativeModule_ptr_3da6::__erase_unique_NativeModule_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_WasmCode_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut WasmCode) -> usize {
        __hash_table_WasmCode_ptr_03fe::__erase_unique_WasmCode_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_WeakPtr_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut DomainDispatcher_WeakPtr) -> usize {
        __hash_table_WeakPtr_ptr_2fcb::__erase_unique_WeakPtr_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_void_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut rt::c_void) -> usize {
        __hash_table_void_ptr_8737::__erase_unique_void_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_d5ea {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_ff8a::clear(&raw mut (*this).__table_); }
}

impl unordered_set_i32_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_i32_ptr_d7c2::clear(&raw mut (*this).__table_); }
}

impl unordered_set_AllocationObserver_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_c84c::clear(&raw mut (*this).__table_); }
}

impl unordered_set_OpIndex_1ff8 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_OpIndex_66dc::clear(&raw mut (*this).__table_); }
}

impl unordered_set_CanonicalGroup_470c {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_CanonicalGroup_c1c1::clear(&raw mut (*this).__table_); }
}

impl unordered_set_29da {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_a359::clear(&raw mut (*this).__table_); }
}

impl unordered_set_WeakPtr_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_WeakPtr_ptr_2fcb::clear(&raw mut (*this).__table_); }
}

impl unordered_set_String16 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_String16_63bc::clear(&raw mut (*this).__table_); }
}

impl unordered_set_void_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_void_ptr_8737::clear(&raw mut (*this).__table_); }
}

impl unordered_set_OpIndex_1ff8 {
    #[inline]
    pub unsafe fn merge_hash_OpIndex_equal_to_OpIndex(this: *mut Self, __source: *mut Self) {
        rt::check!(Self::get_allocator(__source).op_eq(Self::get_allocator(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unordered_set:808: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        __hash_table_OpIndex_66dc::__node_handle_merge_unique_5919(
            &raw mut (*this).__table_,
            &raw mut (*__source).__table_,
        );
    }
}

impl unordered_set_const_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const DeoptFrame) -> __hash_const_iterator_ca77 {
        __hash_const_iterator_ca77::new(__hash_table_3152::find_const_DeoptFrame_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_set_const_VirtualObject_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const VirtualObject) -> __hash_const_iterator_4621 {
        __hash_const_iterator_4621::new(__hash_table_b6d8::find_const_VirtualObject_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_const_iterator___hash_node_i32_void_ptr_ptr {
        __hash_const_iterator___hash_node_i32_void_ptr_ptr::new(__hash_table_i32_hash_i32_f592::find_i32(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_set_shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const shared_ptr_EvaluateCallback) -> __hash_const_iterator_cac3 {
        __hash_const_iterator_cac3::new(__hash_table_9c60::find_shared_ptr_EvaluateCallback(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_set_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __hash_const_iterator___hash_node_usize_void_ptr_ptr {
        __hash_const_iterator___hash_node_usize_void_ptr_ptr::new(__hash_table_usize_hash_usize_091a::find_usize(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_set_CodeEntry_ptr_Hasher_Equals {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut CodeEntry) -> __hash_const_iterator_f7d7 {
        __hash_const_iterator_f7d7::new(__hash_table_CodeEntry_ptr_0766::find_CodeEntry_ptr(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_set_Handle_String__b2e5 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Handle_String_) -> __hash_const_iterator_1061 {
        __hash_const_iterator_1061::new(__hash_table_Handle_String__5826::find_Handle_String_(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Tagged_HeapObject) -> __hash_const_iterator_d0c6 {
        __hash_const_iterator_d0c6::new(__hash_table_0965::find_Tagged_HeapObject(&raw mut (*this).__table_, __k))
    }
}

impl unordered_set_Tagged_Object_Hasher {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Tagged_Object) -> __hash_const_iterator_f3c8 {
        __hash_const_iterator_f3c8::new(__hash_table_Tagged_Object_07b9::find_Tagged_Object(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_set_Node_ptr_a740 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Node) -> __hash_const_iterator_8a8b {
        __hash_const_iterator_8a8b::new(__hash_table_Node_ptr_5837::find_Node_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_set_Node_ptr_50e2 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Node) -> __hash_const_iterator_8a8b {
        __hash_const_iterator_8a8b::new(__hash_table_Node_ptr_ad7a::find_Node_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_set_String16 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const String16) -> __hash_const_iterator_602c {
        __hash_const_iterator_602c::new(__hash_table_String16_63bc::find_String16(&raw mut (*this).__table_, __k))
    }
}

impl unordered_set_void_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut rt::c_void) -> __hash_const_iterator_a477 {
        __hash_const_iterator_a477::new(__hash_table_void_ptr_8737::find_void_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_set_c981 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *const MemoryChunk) -> __hash_const_iterator_3d6c {
        __hash_table_a9f8::find_const_MemoryChunk_ptr_const(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *const BasicBlock) -> __hash_const_iterator_65bc {
        __hash_table_ea49::find_const_BasicBlock_ptr(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const i32) -> __hash_const_iterator___hash_node_i32_void_ptr_ptr {
        __hash_table_i32_hash_i32_f592::find_i32_const(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_u32 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const u32) -> __hash_const_iterator___hash_node_u32_void_ptr_ptr {
        __hash_table_u32_hash_u32_9f31::find_u32(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_Tagged_HeapObject_Hasher {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const Tagged_HeapObject) -> __hash_const_iterator_d0c6 {
        __hash_table_1a95::find_Tagged_HeapObject(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_OpIndex_1ff8 {
    #[inline]
    pub unsafe fn find(
        this: *const Self,
        __k: *const OpIndex,
    ) -> __hash_const_iterator___hash_node_OpIndex_void_ptr_ptr {
        __hash_table_OpIndex_66dc::find_OpIndex(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_CanonicalGroup_470c {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const TypeCanonicalizer_CanonicalGroup) -> __hash_const_iterator_0783 {
        __hash_table_CanonicalGroup_c1c1::find_CanonicalGroup(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_29da {
    #[inline]
    pub unsafe fn find(
        this: *const Self,
        __k: *const TypeCanonicalizer_CanonicalSingletonGroup,
    ) -> __hash_const_iterator_fe00 {
        __hash_table_a359::find_CanonicalSingletonGroup(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_2766 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *const Operation) -> usize {
        __hash_table_5b9a::__count_unique_const_Operation_ptr(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const i32) -> usize {
        __hash_table_i32_hash_i32_f592::__count_unique_i32(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_AllocationObserver_ptr {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut AllocationObserver) -> usize {
        __hash_table_c84c::__count_unique_AllocationObserver_ptr(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_Builtin {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const Builtin) -> usize {
        __hash_table_Builtin_9c68::__count_unique_Builtin(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_Handle_String__a37c {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const Handle_String_) -> usize {
        __hash_table_Handle_String__624d::__count_unique_Handle_String_(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const Tagged_HeapObject) -> usize {
        __hash_table_0965::__count_unique_Tagged_HeapObject(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_Node_ptr {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut Node) -> usize {
        __hash_table_Node_ptr_1960::__count_unique_Node_ptr(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_Node_ptr_a740 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut Node) -> usize {
        __hash_table_Node_ptr_5837::__count_unique_Node_ptr(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_String16 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const String16) -> usize {
        __hash_table_String16_63bc::__count_unique_String16(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const *const BasicBlock) -> bool {
        op_ne___hash_const_iterator_65bc_ref(Self::find(this, __k), Self::end(this))
    }
}

impl unordered_set_u32 {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const u32) -> bool {
        op_ne___hash_const_iterator___hash_node_u32_void_ptr_ptr_ref(Self::find(this, __k), Self::end(this))
    }
}

impl unordered_set_Tagged_HeapObject_Hasher {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const Tagged_HeapObject) -> bool {
        op_ne___hash_const_iterator_d0c6_ref(Self::find(this, __k), Self::end(this))
    }
}

impl unordered_set_OpIndex_1ff8 {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const OpIndex) -> bool {
        op_ne___hash_const_iterator___hash_node_OpIndex_void_ptr_ptr_ref(Self::find(this, __k), Self::end(this))
    }
}

impl unordered_set_b965 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: *const EnumerateCompiledFunctions_Lambda_2173,
        __eql: *const equal_to_18ea,
    ) {
        (*this).__table_ = __hash_table_5439::new(__hf, __eql);
        __hash_table_5439::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_d5ea {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: *const CompilationDependencies_CompilationDependencyHash,
        __eql: *const CompilationDependencies_CompilationDependencyEqual,
        __a: *const ZoneAllocator_const_CompilationDependency_ptr,
    ) {
        (*this).__table_ = __hash_table_ff8a::new(__hf, __eql, __a);
        __hash_table_ff8a::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_2766 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: *const hash_const_Operation_ptr,
        __eql: *const equal_to_const_Operation_ptr,
        __a: *const ZoneAllocator_const_Operation_ptr,
    ) {
        (*this).__table_ = __hash_table_5b9a::new(__hf, __eql, __a);
        __hash_table_5b9a::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_Handle_Module_a8af {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: *const ModuleHandleHash,
        __eql: *const ModuleHandleEqual,
        __a: *const ZoneAllocator_Handle_Module,
    ) {
        (*this).__table_ = __hash_table_Handle_Module_e919::new(__hf, __eql, __a);
        __hash_table_Handle_Module_e919::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_Handle_String__b2e5 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: *const Handle_String__hash,
        __eql: *const Handle_String__equal_to,
        __a: *const ZoneAllocator_Handle_String_,
    ) {
        (*this).__table_ = __hash_table_Handle_String__5826::new(__hf, __eql, __a);
        __hash_table_Handle_String__5826::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_Handle_String__a37c {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: *const StringHandleHash,
        __eql: *const StringHandleEqual,
        __a: *const ZoneAllocator_Handle_String_,
    ) {
        (*this).__table_ = __hash_table_Handle_String__624d::new(__hf, __eql, __a);
        __hash_table_Handle_String__624d::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_2a12 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: *const Module_Hash,
        __eql: *const equal_to_Tagged_SourceTextModule,
        __a: *const ZoneAllocator_Tagged_SourceTextModule,
    ) {
        (*this).__table_ = __hash_table_9cb6::new(__hf, __eql, __a);
        __hash_table_9cb6::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_Node_ptr_a740 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: *const hash_Node_ptr,
        __eql: *const equal_to_Node_ptr,
        __a: *const ZoneAllocator_Node_ptr,
    ) {
        (*this).__table_ = __hash_table_Node_ptr_5837::new(__hf, __eql, __a);
        __hash_table_Node_ptr_5837::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_Node_ptr_50e2 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: *const NodeHashCache_NodeHashCode,
        __eql: *const NodeHashCache_NodeEquals,
        __a: *const ZoneAllocator_Node_ptr,
    ) {
        (*this).__table_ = __hash_table_Node_ptr_ad7a::new(__hf, __eql, __a);
        __hash_table_Node_ptr_ad7a::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_OpIndex_1ff8 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: *const hash_OpIndex,
        __eql: *const equal_to_OpIndex,
        __a: *const ZoneAllocator_OpIndex,
    ) {
        (*this).__table_ = __hash_table_OpIndex_66dc::new(__hf, __eql, __a);
        __hash_table_OpIndex_66dc::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_5dff {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: *const hash_InlinedAllocation_ptr,
        __eql: *const equal_to_InlinedAllocation_ptr,
        __a: *const ZoneAllocator_InlinedAllocation_ptr,
    ) {
        (*this).__table_ = __hash_table_364f::new(__hf, __eql, __a);
        __hash_table_364f::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn insert_7f04(
        this: *mut Self,
        mut __first: __hash_const_iterator_d0c6,
        __last: __hash_const_iterator_d0c6,
    ) {
        while op_ne___hash_const_iterator_d0c6_ref(__first, __last) {
            __hash_table_0965::__Cr___emplace_unique_Tagged_HeapObject_ref_Tagged_HeapObject_ref_790_78d21(
                &raw mut (*this).__table_,
                __first.op_deref(),
            );
            __hash_const_iterator_d0c6::op_inc(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn erase_if_WasmCode_ptr_c17d(
    __c: *mut unordered_set_WasmCode_ptr,
    mut __pred: WasmEngine_FreeNativeModule_Lambda,
) -> usize {
    __libcpp_erase_if_container_b090(__c, &raw mut __pred)
}
