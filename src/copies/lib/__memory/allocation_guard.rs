// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h

use crate::lib::__memory::allocator::allocator_string;
use crate::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_00d4, __shared_ptr_emplace_05e3, __shared_ptr_emplace_0df9, __shared_ptr_emplace_19cc,
    __shared_ptr_emplace_2614, __shared_ptr_emplace_35ca, __shared_ptr_emplace_3784, __shared_ptr_emplace_3dd8,
    __shared_ptr_emplace_52b4, __shared_ptr_emplace_65ea, __shared_ptr_emplace_6989, __shared_ptr_emplace_8159,
    __shared_ptr_emplace_8f17, __shared_ptr_emplace_9d0a, __shared_ptr_emplace_AsyncCallbacks_4194,
    __shared_ptr_emplace_Counters_allocator_Counters, __shared_ptr_emplace_DefaultJobState_f6ca,
    __shared_ptr_emplace_Global_Value_b758, __shared_ptr_emplace_InjectedScript_02af,
    __shared_ptr_emplace_OsrHelper_allocator_OsrHelper, __shared_ptr_emplace_Recorder_allocator_Recorder,
    __shared_ptr_emplace_Resolver_allocator_Resolver, __shared_ptr_emplace_SectionBuffer_f433,
    __shared_ptr_emplace_StackFrame_allocator_StackFrame, __shared_ptr_emplace_WasmModule_allocator_WasmModule,
    __shared_ptr_emplace_WasmStreaming_68c6, __shared_ptr_emplace_bool_allocator_bool, __shared_ptr_emplace_c0e1,
    __shared_ptr_emplace_d581, __shared_ptr_emplace_dbc6, __shared_ptr_emplace_ecb4,
    __shared_ptr_emplace_string_allocator_string, __shared_ptr_emplace_vector_Chunk_26cb,
    __shared_ptr_emplace_vector_Chunk_ad4f, __shared_ptr_emplace_vector_Chunk_bdc7,
    __shared_ptr_emplace_vector_Chunk_fc5d, __shared_ptr_emplace_vector_u8_allocator_vector_u8,
};
use crate::lib::forward_list::{
    __forward_list_node_399f, __forward_list_node_564b, __forward_list_node_HeapNumberRequest_void_ptr,
    __forward_list_node_MessageDetails_void_ptr, __forward_list_node_const_AstRawString_ptr_void_ptr,
};
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_vector_Chunk_bdeb4, __Cr_allocator_vector_Chunk_e244d, __Cr_allocator_vector_Chunk_e4b84,
    __Cr_allocator_vector_Chunk_e5662, allocator_02c1, allocator_0473, allocator_2c5c, allocator_2e0e, allocator_3911,
    allocator_3f30, allocator_44fc, allocator_4940, allocator_50cb, allocator_511a, allocator_511b, allocator_5b0f,
    allocator_5f48, allocator_6724, allocator_6eef, allocator_72a5, allocator_76a3, allocator_7e11, allocator_813b,
    allocator_843f, allocator_877d, allocator_8fdb, allocator_997b, allocator_9dd9, allocator_AsyncCallbacks,
    allocator_AsyncCompilationResolver, allocator_CodeCacheForTesting, allocator_Counters,
    allocator_CppgcPlatformAdapter, allocator_DefaultForegroundTaskRunner, allocator_DefaultInSandboxAllocator,
    allocator_DefaultJobState, allocator_DefaultWorkerThreadsTaskRunner, allocator_FutexManagedObjectWaitList,
    allocator_Global_Value, allocator_IcuBreakIteratorWithText, allocator_InjectedScript,
    allocator_LocalizedNumberFormatter, allocator_NativeModuleWireBytesStorage, allocator_OperationsBarrier,
    allocator_OsrHelper, allocator_Recorder, allocator_RelativeDateTimeFormatter, allocator_Resolver,
    allocator_SectionBuffer, allocator_StackFrame, allocator_UniqueArray_const_u8, allocator_V8DebuggerBarrier,
    allocator_WasmDispatchTableData, allocator_WasmModule, allocator_WasmModuleCoverageData, allocator_WasmStreaming,
    allocator_WasmWrapperHandle, allocator___list_node_Request_void_ptr, allocator_a7c2, allocator_a978,
    allocator_b354, allocator_bool, allocator_c25c, allocator_c614, allocator_c63d, allocator_c661, allocator_c752,
    allocator_c998, allocator_cfcd, allocator_d242, allocator_d93c, allocator_e2d2, allocator_e998, allocator_ec19,
    allocator_ec29, allocator_ef09, allocator_f154, allocator_f236, allocator_f76d, allocator_vector_u8,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_c78f_cc78f, __Cr_allocator_traits_c8ea_bc8ea, allocator_traits_0e0c, allocator_traits_1005,
    allocator_traits_24dc, allocator_traits_348f, allocator_traits_387d, allocator_traits_39ec, allocator_traits_3b84,
    allocator_traits_4596, allocator_traits_4ed0, allocator_traits_5399, allocator_traits_57b8, allocator_traits_5855,
    allocator_traits_6740, allocator_traits_6be6, allocator_traits_6ccd, allocator_traits_6f2e, allocator_traits_7124,
    allocator_traits_76a6, allocator_traits_82b2, allocator_traits_8972, allocator_traits_8b37, allocator_traits_8bb7,
    allocator_traits_8cba, allocator_traits_9109, allocator_traits_972e, allocator_traits_9c1e, allocator_traits_9ed3,
    allocator_traits_9ed7, allocator_traits_a05e, allocator_traits_a09d, allocator_traits_a5f4, allocator_traits_a63a,
    allocator_traits_a74d, allocator_traits_b142, allocator_traits_b277, allocator_traits_b719, allocator_traits_bdbc,
    allocator_traits_bf76, allocator_traits_cb1f, allocator_traits_cb75, allocator_traits_cdbc, allocator_traits_cf01,
    allocator_traits_d3bc, allocator_traits_d608, allocator_traits_d72f, allocator_traits_ddb9, allocator_traits_e62b,
    allocator_traits_e944, allocator_traits_fe1d,
};
use crate::src::copies::lib::list::{
    __list_node_2e71, __list_node_BFEntry_void_ptr, __list_node_Bracket_void_ptr, __list_node_BytecodeLabel_void_ptr,
    __list_node_EntryBuilder_void_ptr, __list_node_Lookaround_ptr_void_ptr, __list_node_Request_void_ptr,
    __list_node_d1f4, __list_node_u32_void_ptr,
};
use crate::src::zone::zone_allocator::{
    ZoneAllocator_038c, ZoneAllocator_4b8b, ZoneAllocator___list_node_BFEntry_void_ptr,
    ZoneAllocator___list_node_Bracket_void_ptr, ZoneAllocator___list_node_u32_void_ptr, ZoneAllocator_bcd9,
    ZoneAllocator_fa7f,
};

// Helper class to allocate memory using an Allocator in an exception safe
// manner.
//
// The intended usage of this class is as follows:
//
// 0
// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
// 2     do_some_initialization_that_may_throw(guard.__get());
// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
// 4
//
// If line (2) throws an exception during initialization of the memory, the
// guard's destructor will be called, and the memory will be released using
// Allocator deallocation. Otherwise, we release the memory from the guard on
// line (3) in an operation that can't throw -- after that, the guard is not
// responsible for the memory anymore.
//
// This is similar to a unique_ptr, except it's easier to use with a
// custom allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_5c76 {
    pub __alloc_: allocator_4940,
    pub __n_: usize,
    pub __ptr_: *mut __forward_list_node_const_AstRawString_ptr_void_ptr,
}

impl rt::Destroy for __allocation_guard_5c76 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5c76) { __allocation_guard_5c76::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_8ee9 {
    pub __alloc_: allocator_72a5,
    pub __n_: usize,
    pub __ptr_: *mut __forward_list_node_HeapNumberRequest_void_ptr,
}

impl rt::Destroy for __allocation_guard_8ee9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8ee9) { __allocation_guard_8ee9::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_b837 {
    pub __alloc_: allocator_ec19,
    pub __n_: usize,
    pub __ptr_: *mut __forward_list_node_MessageDetails_void_ptr,
}

impl rt::Destroy for __allocation_guard_b837 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_b837) { __allocation_guard_b837::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_1be3 {
    pub __alloc_: allocator_0473,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_d1f4,
}

impl rt::Destroy for __allocation_guard_1be3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1be3) { __allocation_guard_1be3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_1d64 {
    pub __alloc_: allocator_c752,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_2e71,
}

impl rt::Destroy for __allocation_guard_1d64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1d64) { __allocation_guard_1d64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_e806 {
    pub __alloc_: allocator___list_node_Request_void_ptr,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_Request_void_ptr,
}

impl rt::Destroy for __allocation_guard_e806 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_e806) { __allocation_guard_e806::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_9bf3 {
    pub __alloc_: allocator_8fdb,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_EntryBuilder_void_ptr,
}

impl rt::Destroy for __allocation_guard_9bf3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_9bf3) { __allocation_guard_9bf3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_0739 {
    pub __alloc_: allocator_50cb,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_bool_allocator_bool,
}

impl rt::Destroy for __allocation_guard_0739 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_0739) { __allocation_guard_0739::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_8fad {
    pub __alloc_: allocator_b354,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_dbc6,
}

impl rt::Destroy for __allocation_guard_8fad {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8fad) { __allocation_guard_8fad::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_f5f4 {
    pub __alloc_: allocator_f154,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_d581,
}

impl rt::Destroy for __allocation_guard_f5f4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_f5f4) { __allocation_guard_f5f4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_c650 {
    pub __alloc_: allocator_44fc,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_string_allocator_string,
}

impl rt::Destroy for __allocation_guard_c650 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_c650) { __allocation_guard_c650::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_264f {
    pub __alloc_: allocator_3f30,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8,
}

impl rt::Destroy for __allocation_guard_264f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_264f) { __allocation_guard_264f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_e1d4 {
    pub __alloc_: allocator_2e0e,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_vector_Chunk_ad4f,
}

impl rt::Destroy for __allocation_guard_e1d4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_e1d4) { __allocation_guard_e1d4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_c050 {
    pub __alloc_: allocator_c614,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_vector_Chunk_26cb,
}

impl rt::Destroy for __allocation_guard_c050 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_c050) { __allocation_guard_c050::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_8590 {
    pub __alloc_: allocator_a978,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_vector_Chunk_fc5d,
}

impl rt::Destroy for __allocation_guard_8590 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8590) { __allocation_guard_8590::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_acf8 {
    pub __alloc_: allocator_f76d,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_vector_Chunk_bdc7,
}

impl rt::Destroy for __allocation_guard_acf8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_acf8) { __allocation_guard_acf8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_6195 {
    pub __alloc_: allocator_ef09,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_Global_Value_b758,
}

impl rt::Destroy for __allocation_guard_6195 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6195) { __allocation_guard_6195::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_3003 {
    pub __alloc_: allocator_c63d,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
}

impl rt::Destroy for __allocation_guard_3003 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3003) { __allocation_guard_3003::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_49b3 {
    pub __alloc_: allocator_997b,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_WasmStreaming_68c6,
}

impl rt::Destroy for __allocation_guard_49b3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_49b3) { __allocation_guard_49b3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_17de {
    pub __alloc_: allocator_e998,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_19cc,
}

impl rt::Destroy for __allocation_guard_17de {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_17de) { __allocation_guard_17de::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_7cfb {
    pub __alloc_: allocator_843f,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_8159,
}

impl rt::Destroy for __allocation_guard_7cfb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7cfb) { __allocation_guard_7cfb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_78e4 {
    pub __alloc_: allocator_ec29,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_c0e1,
}

impl rt::Destroy for __allocation_guard_78e4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_78e4) { __allocation_guard_78e4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_1d9f {
    pub __alloc_: allocator_a7c2,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_35ca,
}

impl rt::Destroy for __allocation_guard_1d9f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1d9f) { __allocation_guard_1d9f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_816e {
    pub __alloc_: allocator_cfcd,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_8f17,
}

impl rt::Destroy for __allocation_guard_816e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_816e) { __allocation_guard_816e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_4097 {
    pub __alloc_: allocator_877d,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_00d4,
}

impl rt::Destroy for __allocation_guard_4097 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_4097) { __allocation_guard_4097::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_252f {
    pub __alloc_: allocator_c998,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_Counters_allocator_Counters,
}

impl rt::Destroy for __allocation_guard_252f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_252f) { __allocation_guard_252f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_0839 {
    pub __alloc_: allocator_511a,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_05e3,
}

impl rt::Destroy for __allocation_guard_0839 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_0839) { __allocation_guard_0839::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_6dd2 {
    pub __alloc_: allocator_02c1,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_0df9,
}

impl rt::Destroy for __allocation_guard_6dd2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6dd2) { __allocation_guard_6dd2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_ee67 {
    pub __alloc_: allocator_e2d2,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_52b4,
}

impl rt::Destroy for __allocation_guard_ee67 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ee67) { __allocation_guard_ee67::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_15d9 {
    pub __alloc_: allocator_7e11,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_3dd8,
}

impl rt::Destroy for __allocation_guard_15d9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_15d9) { __allocation_guard_15d9::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_3a6e {
    pub __alloc_: allocator_6eef,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
}

impl rt::Destroy for __allocation_guard_3a6e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3a6e) { __allocation_guard_3a6e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_d683 {
    pub __alloc_: allocator_76a3,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_Recorder_allocator_Recorder,
}

impl rt::Destroy for __allocation_guard_d683 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_d683) { __allocation_guard_d683::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_7916 {
    pub __alloc_: allocator_d242,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_3784,
}

impl rt::Destroy for __allocation_guard_7916 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7916) { __allocation_guard_7916::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_3dfa {
    pub __alloc_: allocator_6724,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_SectionBuffer_f433,
}

impl rt::Destroy for __allocation_guard_3dfa {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3dfa) { __allocation_guard_3dfa::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_b26c {
    pub __alloc_: allocator_511b,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule,
}

impl rt::Destroy for __allocation_guard_b26c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_b26c) { __allocation_guard_b26c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_3db0 {
    pub __alloc_: allocator_f236,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_65ea,
}

impl rt::Destroy for __allocation_guard_3db0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3db0) { __allocation_guard_3db0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_bd16 {
    pub __alloc_: allocator_5b0f,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_9d0a,
}

impl rt::Destroy for __allocation_guard_bd16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_bd16) { __allocation_guard_bd16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_c080 {
    pub __alloc_: allocator_c25c,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_ecb4,
}

impl rt::Destroy for __allocation_guard_c080 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_c080) { __allocation_guard_c080::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_fa51 {
    pub __alloc_: allocator_5f48,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_DefaultJobState_f6ca,
}

impl rt::Destroy for __allocation_guard_fa51 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_fa51) { __allocation_guard_fa51::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_a1fe {
    pub __alloc_: allocator_813b,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_2614,
}

impl rt::Destroy for __allocation_guard_a1fe {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_a1fe) { __allocation_guard_a1fe::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_27dc {
    pub __alloc_: allocator_d93c,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_InjectedScript_02af,
}

impl rt::Destroy for __allocation_guard_27dc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_27dc) { __allocation_guard_27dc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_d2be {
    pub __alloc_: allocator_2c5c,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame,
}

impl rt::Destroy for __allocation_guard_d2be {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_d2be) { __allocation_guard_d2be::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_9210 {
    pub __alloc_: allocator_9dd9,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_6989,
}

impl rt::Destroy for __allocation_guard_9210 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_9210) { __allocation_guard_9210::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_6806 {
    pub __alloc_: allocator_3911,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_AsyncCallbacks_4194,
}

impl rt::Destroy for __allocation_guard_6806 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6806) { __allocation_guard_6806::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_a94e {
    pub __alloc_: ZoneAllocator_fa7f,
    pub __n_: usize,
    pub __ptr_: *mut __forward_list_node_399f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_58d9 {
    pub __alloc_: ZoneAllocator_bcd9,
    pub __n_: usize,
    pub __ptr_: *mut __forward_list_node_564b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_13b1 {
    pub __alloc_: ZoneAllocator___list_node_u32_void_ptr,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_u32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_74e3 {
    pub __alloc_: ZoneAllocator___list_node_Bracket_void_ptr,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_Bracket_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_689d {
    pub __alloc_: ZoneAllocator_038c,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_BytecodeLabel_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_2ab4 {
    pub __alloc_: ZoneAllocator___list_node_BFEntry_void_ptr,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_BFEntry_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_752a {
    pub __alloc_: ZoneAllocator_4b8b,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_Lookaround_ptr_void_ptr,
}

impl __allocation_guard_5c76 {
    #[inline]
    pub unsafe fn ctor_f89f(this: *mut Self, __alloc: allocator_4940, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_cb1f::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_8ee9 {
    #[inline]
    pub unsafe fn ctor_0e2a(this: *mut Self, __alloc: allocator_72a5, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_8b37::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_b837 {
    #[inline]
    pub unsafe fn ctor_9f0f(this: *mut Self, __alloc: allocator_ec19, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_fe1d::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_1be3 {
    #[inline]
    pub unsafe fn ctor_60b2(this: *mut Self, __alloc: allocator_0473, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_ddb9::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_1d64 {
    #[inline]
    pub unsafe fn ctor_edbf(this: *mut Self, __alloc: allocator_c752, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_5855::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_e806 {
    #[inline]
    pub unsafe fn ctor_5808(this: *mut Self, __alloc: allocator___list_node_Request_void_ptr, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_b719::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_9bf3 {
    #[inline]
    pub unsafe fn ctor_e765(this: *mut Self, __alloc: allocator_8fdb, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_82b2::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_0739 {
    #[inline]
    pub unsafe fn ctor_allocator_bool(this: *mut Self, __alloc: allocator_bool, __n: usize) {
        _ = allocator_50cb::new_bool(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_cf01::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_8fad {
    #[inline]
    pub unsafe fn ctor_7666(this: *mut Self, __alloc: allocator_RelativeDateTimeFormatter, __n: usize) {
        _ = allocator_b354::new_RelativeDateTimeFormatter(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_d608::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_f5f4 {
    #[inline]
    pub unsafe fn ctor_0423(this: *mut Self, __alloc: allocator_LocalizedNumberFormatter, __n: usize) {
        _ = allocator_f154::new_LocalizedNumberFormatter(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_d3bc::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_c650 {
    #[inline]
    pub unsafe fn ctor_allocator_string(this: *mut Self, __alloc: allocator_string, __n: usize) {
        _ = allocator_44fc::new_string(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_cdbc::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_264f {
    #[inline]
    pub unsafe fn ctor_allocator_vector_u8(this: *mut Self, __alloc: allocator_vector_u8, __n: usize) {
        _ = allocator_3f30::new_vector_u8(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_8bb7::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_e1d4 {
    #[inline]
    pub unsafe fn ctor_allocator_vector_Chunk(this: *mut Self, __alloc: __Cr_allocator_vector_Chunk_e4b84, __n: usize) {
        _ = allocator_2e0e::new_vector_Chunk(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_9109::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_c050 {
    #[inline]
    pub unsafe fn ctor_allocator_vector_Chunk(this: *mut Self, __alloc: __Cr_allocator_vector_Chunk_bdeb4, __n: usize) {
        _ = allocator_c614::new_vector_Chunk(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_e944::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_8590 {
    #[inline]
    pub unsafe fn ctor_allocator_vector_Chunk(this: *mut Self, __alloc: __Cr_allocator_vector_Chunk_e5662, __n: usize) {
        _ = allocator_a978::new_vector_Chunk(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_1005::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_acf8 {
    #[inline]
    pub unsafe fn ctor_allocator_vector_Chunk(this: *mut Self, __alloc: __Cr_allocator_vector_Chunk_e244d, __n: usize) {
        _ = allocator_f76d::new_vector_Chunk(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_6740::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_6195 {
    #[inline]
    pub unsafe fn ctor_allocator_Global_Value(this: *mut Self, __alloc: allocator_Global_Value, __n: usize) {
        _ = allocator_ef09::new_Global_Value(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_bf76::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_3003 {
    #[inline]
    pub unsafe fn ctor_allocator_Resolver(this: *mut Self, __alloc: allocator_Resolver, __n: usize) {
        _ = allocator_c63d::new_Resolver(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_9ed7::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_49b3 {
    #[inline]
    pub unsafe fn ctor_allocator_WasmStreaming(this: *mut Self, __alloc: allocator_WasmStreaming, __n: usize) {
        _ = allocator_997b::new_WasmStreaming(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_bdbc::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_17de {
    #[inline]
    pub unsafe fn ctor_allocator_UniqueArray_const_u8(
        this: *mut Self,
        __alloc: allocator_UniqueArray_const_u8,
        __n: usize,
    ) {
        _ = allocator_e998::new_UniqueArray_const_u8(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_6ccd::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_7cfb {
    #[inline]
    pub unsafe fn ctor_4ac8(this: *mut Self, __alloc: allocator_AsyncCompilationResolver, __n: usize) {
        _ = allocator_843f::new_AsyncCompilationResolver(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_b142::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_78e4 {
    #[inline]
    pub unsafe fn ctor_a3ec(this: *mut Self, __alloc: allocator_c661, __n: usize) {
        _ = allocator_ec29::new_f078(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_4596::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_1d9f {
    #[inline]
    pub unsafe fn ctor_allocator_CodeCacheForTesting(
        this: *mut Self,
        __alloc: allocator_CodeCacheForTesting,
        __n: usize,
    ) {
        _ = allocator_a7c2::new_CodeCacheForTesting(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_6f2e::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_816e {
    #[inline]
    pub unsafe fn ctor_allocator_CppgcPlatformAdapter(
        this: *mut Self,
        __alloc: allocator_CppgcPlatformAdapter,
        __n: usize,
    ) {
        _ = allocator_cfcd::new_CppgcPlatformAdapter(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = __Cr_allocator_traits_c8ea_bc8ea::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_4097 {
    #[inline]
    pub unsafe fn ctor_0b31(this: *mut Self, __alloc: allocator_DefaultInSandboxAllocator, __n: usize) {
        _ = allocator_877d::new_DefaultInSandboxAllocator(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_0e0c::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_252f {
    #[inline]
    pub unsafe fn ctor_allocator_Counters(this: *mut Self, __alloc: allocator_Counters, __n: usize) {
        _ = allocator_c998::new_Counters(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_24dc::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_0839 {
    #[inline]
    pub unsafe fn ctor_4d8a(this: *mut Self, __alloc: allocator_FutexManagedObjectWaitList, __n: usize) {
        _ = allocator_511a::new_FutexManagedObjectWaitList(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_d72f::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_6dd2 {
    #[inline]
    pub unsafe fn ctor_f136(this: *mut Self, __alloc: allocator_IcuBreakIteratorWithText, __n: usize) {
        _ = allocator_02c1::new_IcuBreakIteratorWithText(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_7124::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_ee67 {
    #[inline]
    pub unsafe fn ctor_allocator_OperationsBarrier(this: *mut Self, __alloc: allocator_OperationsBarrier, __n: usize) {
        _ = allocator_e2d2::new_OperationsBarrier(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_972e::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_15d9 {
    #[inline]
    pub unsafe fn ctor_allocator_WasmDispatchTableData(
        this: *mut Self,
        __alloc: allocator_WasmDispatchTableData,
        __n: usize,
    ) {
        _ = allocator_7e11::new_WasmDispatchTableData(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_6be6::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_3a6e {
    #[inline]
    pub unsafe fn ctor_allocator_OsrHelper(this: *mut Self, __alloc: allocator_OsrHelper, __n: usize) {
        _ = allocator_6eef::new_OsrHelper(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_a05e::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_d683 {
    #[inline]
    pub unsafe fn ctor_allocator_Recorder(this: *mut Self, __alloc: allocator_Recorder, __n: usize) {
        _ = allocator_76a3::new_Recorder(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_3b84::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_7916 {
    #[inline]
    pub unsafe fn ctor_9dba(this: *mut Self, __alloc: allocator_NativeModuleWireBytesStorage, __n: usize) {
        _ = allocator_d242::new_NativeModuleWireBytesStorage(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_e62b::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_3dfa {
    #[inline]
    pub unsafe fn ctor_allocator_SectionBuffer(this: *mut Self, __alloc: allocator_SectionBuffer, __n: usize) {
        _ = allocator_6724::new_SectionBuffer(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_9c1e::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_b26c {
    #[inline]
    pub unsafe fn ctor_allocator_WasmModule(this: *mut Self, __alloc: allocator_WasmModule, __n: usize) {
        _ = allocator_511b::new_WasmModule(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_57b8::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_3db0 {
    #[inline]
    pub unsafe fn ctor_allocator_WasmModuleCoverageData(
        this: *mut Self,
        __alloc: allocator_WasmModuleCoverageData,
        __n: usize,
    ) {
        _ = allocator_f236::new_WasmModuleCoverageData(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_348f::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_bd16 {
    #[inline]
    pub unsafe fn ctor_allocator_WasmWrapperHandle(this: *mut Self, __alloc: allocator_WasmWrapperHandle, __n: usize) {
        _ = allocator_5b0f::new_WasmWrapperHandle(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_8972::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_c080 {
    #[inline]
    pub unsafe fn ctor_cfe3(this: *mut Self, __alloc: allocator_DefaultForegroundTaskRunner, __n: usize) {
        _ = allocator_c25c::new_DefaultForegroundTaskRunner(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_9ed3::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_fa51 {
    #[inline]
    pub unsafe fn ctor_allocator_DefaultJobState(this: *mut Self, __alloc: allocator_DefaultJobState, __n: usize) {
        _ = allocator_5f48::new_DefaultJobState(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_8cba::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_a1fe {
    #[inline]
    pub unsafe fn ctor_1b53(this: *mut Self, __alloc: allocator_DefaultWorkerThreadsTaskRunner, __n: usize) {
        _ = allocator_813b::new_DefaultWorkerThreadsTaskRunner(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_5399::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_27dc {
    #[inline]
    pub unsafe fn ctor_allocator_InjectedScript(this: *mut Self, __alloc: allocator_InjectedScript, __n: usize) {
        _ = allocator_d93c::new_InjectedScript(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_76a6::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_d2be {
    #[inline]
    pub unsafe fn ctor_allocator_StackFrame(this: *mut Self, __alloc: allocator_StackFrame, __n: usize) {
        _ = allocator_2c5c::new_StackFrame(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_cb75::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_9210 {
    #[inline]
    pub unsafe fn ctor_allocator_V8DebuggerBarrier(this: *mut Self, __alloc: allocator_V8DebuggerBarrier, __n: usize) {
        _ = allocator_9dd9::new_V8DebuggerBarrier(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_4ed0::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_6806 {
    #[inline]
    pub unsafe fn ctor_allocator_AsyncCallbacks(this: *mut Self, __alloc: allocator_AsyncCallbacks, __n: usize) {
        _ = allocator_3911::new_AsyncCallbacks(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_a63a::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_a94e {
    #[inline]
    pub unsafe fn ctor_d7c1(this: *mut Self, __alloc: ZoneAllocator_fa7f, __n: usize) {
        (*this).__alloc_ = __alloc;
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_39ec::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_58d9 {
    #[inline]
    pub unsafe fn ctor_af52(this: *mut Self, __alloc: ZoneAllocator_bcd9, __n: usize) {
        (*this).__alloc_ = __alloc;
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_b277::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_13b1 {
    #[inline]
    pub unsafe fn ctor_f3f9(this: *mut Self, __alloc: ZoneAllocator___list_node_u32_void_ptr, __n: usize) {
        (*this).__alloc_ = __alloc;
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_a09d::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_74e3 {
    #[inline]
    pub unsafe fn ctor_f549(this: *mut Self, __alloc: ZoneAllocator___list_node_Bracket_void_ptr, __n: usize) {
        (*this).__alloc_ = __alloc;
        (*this).__n_ = __n;
        (*this).__ptr_ = __Cr_allocator_traits_c78f_cc78f::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_689d {
    #[inline]
    pub unsafe fn ctor_8c2f(this: *mut Self, __alloc: ZoneAllocator_038c, __n: usize) {
        (*this).__alloc_ = __alloc;
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_a74d::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_2ab4 {
    #[inline]
    pub unsafe fn ctor_700d(this: *mut Self, __alloc: ZoneAllocator___list_node_BFEntry_void_ptr, __n: usize) {
        (*this).__alloc_ = __alloc;
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_a5f4::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_752a {
    #[inline]
    pub unsafe fn ctor_abf1(this: *mut Self, __alloc: ZoneAllocator_4b8b, __n: usize) {
        (*this).__alloc_ = __alloc;
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_387d::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_5c76 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_8ee9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_b837 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_1be3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_1d64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_e806 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_9bf3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_0739 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_8fad {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_f5f4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_c650 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_264f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_e1d4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_c050 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_8590 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_acf8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_6195 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_3003 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_49b3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_17de {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_7cfb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_78e4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_1d9f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_816e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_4097 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_252f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_0839 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_6dd2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_ee67 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_15d9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_3a6e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_d683 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_7916 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_3dfa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_b26c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_3db0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_bd16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_c080 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_fa51 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_a1fe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_27dc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_d2be {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_9210 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_6806 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_5c76 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __forward_list_node_const_AstRawString_ptr_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__forward_list_node_const_AstRawString_ptr_void_ptr>();
        tmp
    }
}

impl __allocation_guard_8ee9 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __forward_list_node_HeapNumberRequest_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__forward_list_node_HeapNumberRequest_void_ptr>();
        tmp
    }
}

impl __allocation_guard_b837 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __forward_list_node_MessageDetails_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__forward_list_node_MessageDetails_void_ptr>();
        tmp
    }
}

impl __allocation_guard_1be3 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_d1f4 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_d1f4>();
        tmp
    }
}

impl __allocation_guard_1d64 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_2e71 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_2e71>();
        tmp
    }
}

impl __allocation_guard_e806 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_Request_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_Request_void_ptr>();
        tmp
    }
}

impl __allocation_guard_9bf3 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_EntryBuilder_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_EntryBuilder_void_ptr>();
        tmp
    }
}

impl __allocation_guard_0739 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_bool_allocator_bool {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_bool_allocator_bool>();
        tmp
    }
}

impl __allocation_guard_8fad {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_dbc6 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_dbc6>();
        tmp
    }
}

impl __allocation_guard_f5f4 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_d581 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_d581>();
        tmp
    }
}

impl __allocation_guard_c650 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_string_allocator_string {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_string_allocator_string>();
        tmp
    }
}

impl __allocation_guard_264f {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_vector_u8_allocator_vector_u8>();
        tmp
    }
}

impl __allocation_guard_e1d4 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_vector_Chunk_ad4f {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_vector_Chunk_ad4f>();
        tmp
    }
}

impl __allocation_guard_c050 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_vector_Chunk_26cb {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_vector_Chunk_26cb>();
        tmp
    }
}

impl __allocation_guard_8590 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_vector_Chunk_fc5d {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_vector_Chunk_fc5d>();
        tmp
    }
}

impl __allocation_guard_acf8 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_vector_Chunk_bdc7 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_vector_Chunk_bdc7>();
        tmp
    }
}

impl __allocation_guard_6195 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_Global_Value_b758 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_Global_Value_b758>();
        tmp
    }
}

impl __allocation_guard_3003 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_Resolver_allocator_Resolver>();
        tmp
    }
}

impl __allocation_guard_49b3 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_WasmStreaming_68c6 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_WasmStreaming_68c6>();
        tmp
    }
}

impl __allocation_guard_17de {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_19cc {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_19cc>();
        tmp
    }
}

impl __allocation_guard_7cfb {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_8159 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_8159>();
        tmp
    }
}

impl __allocation_guard_78e4 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_c0e1 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_c0e1>();
        tmp
    }
}

impl __allocation_guard_1d9f {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_35ca {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_35ca>();
        tmp
    }
}

impl __allocation_guard_816e {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_8f17 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_8f17>();
        tmp
    }
}

impl __allocation_guard_4097 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_00d4 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_00d4>();
        tmp
    }
}

impl __allocation_guard_252f {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_Counters_allocator_Counters {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_Counters_allocator_Counters>();
        tmp
    }
}

impl __allocation_guard_0839 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_05e3 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_05e3>();
        tmp
    }
}

impl __allocation_guard_6dd2 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_0df9 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_0df9>();
        tmp
    }
}

impl __allocation_guard_ee67 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_52b4 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_52b4>();
        tmp
    }
}

impl __allocation_guard_15d9 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_3dd8 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_3dd8>();
        tmp
    }
}

impl __allocation_guard_3a6e {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_OsrHelper_allocator_OsrHelper>();
        tmp
    }
}

impl __allocation_guard_d683 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_Recorder_allocator_Recorder {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_Recorder_allocator_Recorder>();
        tmp
    }
}

impl __allocation_guard_7916 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_3784 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_3784>();
        tmp
    }
}

impl __allocation_guard_3dfa {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_SectionBuffer_f433 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_SectionBuffer_f433>();
        tmp
    }
}

impl __allocation_guard_b26c {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_WasmModule_allocator_WasmModule>();
        tmp
    }
}

impl __allocation_guard_3db0 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_65ea {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_65ea>();
        tmp
    }
}

impl __allocation_guard_bd16 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_9d0a {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_9d0a>();
        tmp
    }
}

impl __allocation_guard_c080 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_ecb4 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_ecb4>();
        tmp
    }
}

impl __allocation_guard_fa51 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_DefaultJobState_f6ca {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_DefaultJobState_f6ca>();
        tmp
    }
}

impl __allocation_guard_a1fe {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_2614 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_2614>();
        tmp
    }
}

impl __allocation_guard_27dc {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_InjectedScript_02af {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_InjectedScript_02af>();
        tmp
    }
}

impl __allocation_guard_d2be {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_StackFrame_allocator_StackFrame>();
        tmp
    }
}

impl __allocation_guard_9210 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_6989 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_6989>();
        tmp
    }
}

impl __allocation_guard_6806 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_AsyncCallbacks_4194 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_AsyncCallbacks_4194>();
        tmp
    }
}

impl __allocation_guard_a94e {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __forward_list_node_399f {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__forward_list_node_399f>();
        tmp
    }
}

impl __allocation_guard_58d9 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __forward_list_node_564b {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__forward_list_node_564b>();
        tmp
    }
}

impl __allocation_guard_13b1 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_u32_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_u32_void_ptr>();
        tmp
    }
}

impl __allocation_guard_74e3 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_Bracket_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_Bracket_void_ptr>();
        tmp
    }
}

impl __allocation_guard_689d {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_BytecodeLabel_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_BytecodeLabel_void_ptr>();
        tmp
    }
}

impl __allocation_guard_2ab4 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_BFEntry_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_BFEntry_void_ptr>();
        tmp
    }
}

impl __allocation_guard_752a {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_Lookaround_ptr_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_Lookaround_ptr_void_ptr>();
        tmp
    }
}

impl __allocation_guard_5c76 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __forward_list_node_const_AstRawString_ptr_void_ptr {
        (*this).__ptr_
    }
}

impl __allocation_guard_8ee9 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __forward_list_node_HeapNumberRequest_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_b837 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __forward_list_node_MessageDetails_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_1be3 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_d1f4 { (*this).__ptr_ }
}

impl __allocation_guard_1d64 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_2e71 { (*this).__ptr_ }
}

impl __allocation_guard_e806 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_Request_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_9bf3 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_EntryBuilder_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_0739 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_bool_allocator_bool { (*this).__ptr_ }
}

impl __allocation_guard_8fad {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_dbc6 { (*this).__ptr_ }
}

impl __allocation_guard_f5f4 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_d581 { (*this).__ptr_ }
}

impl __allocation_guard_c650 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_string_allocator_string { (*this).__ptr_ }
}

impl __allocation_guard_264f {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8 { (*this).__ptr_ }
}

impl __allocation_guard_e1d4 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_vector_Chunk_ad4f { (*this).__ptr_ }
}

impl __allocation_guard_c050 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_vector_Chunk_26cb { (*this).__ptr_ }
}

impl __allocation_guard_8590 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_vector_Chunk_fc5d { (*this).__ptr_ }
}

impl __allocation_guard_acf8 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_vector_Chunk_bdc7 { (*this).__ptr_ }
}

impl __allocation_guard_6195 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_Global_Value_b758 { (*this).__ptr_ }
}

impl __allocation_guard_3003 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver { (*this).__ptr_ }
}

impl __allocation_guard_49b3 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_WasmStreaming_68c6 { (*this).__ptr_ }
}

impl __allocation_guard_17de {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_19cc { (*this).__ptr_ }
}

impl __allocation_guard_7cfb {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_8159 { (*this).__ptr_ }
}

impl __allocation_guard_78e4 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_c0e1 { (*this).__ptr_ }
}

impl __allocation_guard_1d9f {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_35ca { (*this).__ptr_ }
}

impl __allocation_guard_816e {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_8f17 { (*this).__ptr_ }
}

impl __allocation_guard_4097 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_00d4 { (*this).__ptr_ }
}

impl __allocation_guard_252f {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_Counters_allocator_Counters { (*this).__ptr_ }
}

impl __allocation_guard_0839 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_05e3 { (*this).__ptr_ }
}

impl __allocation_guard_6dd2 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_0df9 { (*this).__ptr_ }
}

impl __allocation_guard_ee67 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_52b4 { (*this).__ptr_ }
}

impl __allocation_guard_15d9 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_3dd8 { (*this).__ptr_ }
}

impl __allocation_guard_3a6e {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper { (*this).__ptr_ }
}

impl __allocation_guard_d683 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_Recorder_allocator_Recorder { (*this).__ptr_ }
}

impl __allocation_guard_7916 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_3784 { (*this).__ptr_ }
}

impl __allocation_guard_3dfa {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_SectionBuffer_f433 { (*this).__ptr_ }
}

impl __allocation_guard_b26c {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule {
        (*this).__ptr_
    }
}

impl __allocation_guard_3db0 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_65ea { (*this).__ptr_ }
}

impl __allocation_guard_bd16 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_9d0a { (*this).__ptr_ }
}

impl __allocation_guard_c080 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_ecb4 { (*this).__ptr_ }
}

impl __allocation_guard_fa51 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_DefaultJobState_f6ca { (*this).__ptr_ }
}

impl __allocation_guard_a1fe {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_2614 { (*this).__ptr_ }
}

impl __allocation_guard_27dc {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_InjectedScript_02af { (*this).__ptr_ }
}

impl __allocation_guard_d2be {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame {
        (*this).__ptr_
    }
}

impl __allocation_guard_9210 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_6989 { (*this).__ptr_ }
}

impl __allocation_guard_6806 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_AsyncCallbacks_4194 { (*this).__ptr_ }
}

impl __allocation_guard_a94e {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __forward_list_node_399f { (*this).__ptr_ }
}

impl __allocation_guard_58d9 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __forward_list_node_564b { (*this).__ptr_ }
}

impl __allocation_guard_13b1 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_u32_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_74e3 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_Bracket_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_689d {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_BytecodeLabel_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_2ab4 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_BFEntry_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_752a {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_Lookaround_ptr_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_5c76 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_cb1f::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_8ee9 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_8b37::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_b837 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_fe1d::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_1be3 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_ddb9::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_1d64 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_5855::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_e806 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_b719::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_9bf3 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_82b2::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_0739 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_cf01::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_8fad {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_d608::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_f5f4 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_d3bc::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_c650 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_cdbc::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_264f {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_8bb7::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_e1d4 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_9109::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_c050 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_e944::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_8590 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_1005::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_acf8 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_6740::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_6195 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_bf76::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_3003 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_9ed7::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_49b3 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_bdbc::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_17de {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_6ccd::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_7cfb {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_b142::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_78e4 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_4596::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_1d9f {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_6f2e::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_816e {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            __Cr_allocator_traits_c8ea_bc8ea::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_4097 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_0e0c::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_252f {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_24dc::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_0839 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_d72f::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_6dd2 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_7124::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_ee67 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_972e::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_15d9 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_6be6::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_3a6e {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_a05e::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_d683 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_3b84::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_7916 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_e62b::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_3dfa {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_9c1e::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_b26c {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_57b8::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_3db0 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_348f::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_bd16 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_8972::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_c080 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_9ed3::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_fa51 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_8cba::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_a1fe {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_5399::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_27dc {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_76a6::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_d2be {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_cb75::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_9210 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_4ed0::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_6806 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_a63a::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}
