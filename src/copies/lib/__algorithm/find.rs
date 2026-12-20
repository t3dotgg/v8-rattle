// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::__algorithm::simd_utils::{
    __Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_08b61, __any_of_i16_16, __any_of_isize_4,
    __find_first_set_i16_16, __find_first_set_isize_4, __load_vector_usizex4_const_usize_ptr,
    __load_vector_usizex4_usize_ptr,
};
use crate::lib::__algorithm::unwrap_iter::{__rewrap_iter_const_i8_ptr_0f4a, __unwrap_iter_const_i8_ptr_cc25};
use crate::lib::__bit::invert_if::{__invert_if_0_usize, __invert_if_1_usize};
use crate::lib::__bit_reference::{
    __bit_iterator___bitset_2_128_1, __middle_mask_usize, __trailing_mask_usize,
    op_sub___bit_iterator___bitset_2_128_1_ref,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_string_ptr, __wrap_iter_usize_ptr};
use crate::lib::__memory::shared_ptr::{__Cr_shared_ptr_BackingStore_908c5, op_eq_BackingStore_BackingStore};
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::src::common::globals::SpeculationMode;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::register_allocator::TopLevelLiveRange;
use crate::src::compiler::heap_refs::{MapRef, op_eq};
use crate::src::compiler::turbofan_graph::GraphDecorator;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{Simd128BinopOp_Kind, Simd128UnaryOp_Kind};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__algorithm::find_if::{
    __find_if_0107, __find_if_143c, __find_if_14b2, __find_if_27dc, __find_if_301a, __find_if_3ac5, __find_if_462c,
    __find_if_4e73, __find_if_5f6a, __find_if_6063, __find_if_6c6d, __find_if_8c69, __find_if_8eee, __find_if_927a,
    __find_if_9c7b, __find_if_HeapBase_ptr_ptr_79ae, __find_if_Isolate_ptr_ptr_0d9c, __find_if_Job_ptr_ptr_6501,
    __find_if_Node_ptr_ptr_dc04, __find_if_Sampler_ptr_ptr_a713, __find_if_String16_ptr_1340,
    __find_if_Zone_ptr_ptr_5b61, __find_if_af2a, __find_if_bca5, __find_if_c8fd, __find_if_const_MapRef_ptr_e57f,
    __find_if_const_iterator_11b6, __find_if_const_u16_ptr_6df3, __find_if_const_u16_ptr_b2b6,
    __find_if_const_u8_ptr_236c, __find_if_const_usize_ptr_ebe9, __find_if_d179, __find_if_d89f, __find_if_d9e1,
    __find_if_e206, __find_if_f319, __find_if_ffb8, __find_if_fn_ptr_fn_ptr_5321, __find_if_string_ptr_6307,
    __find_if_usize_ptr_d384,
};
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_00bf, __rewrap_iter_02f6, __rewrap_iter_065c, __rewrap_iter_1adf, __rewrap_iter_243f,
    __rewrap_iter_28bc, __rewrap_iter_293f, __rewrap_iter_3251, __rewrap_iter_3614, __rewrap_iter_375f,
    __rewrap_iter_3a06, __rewrap_iter_3f5b, __rewrap_iter_432a, __rewrap_iter_49c1, __rewrap_iter_4f6d,
    __rewrap_iter_5147, __rewrap_iter_63df, __rewrap_iter_6402, __rewrap_iter_7855, __rewrap_iter_8364,
    __rewrap_iter_83f4, __rewrap_iter_9b9f, __rewrap_iter_9c8d, __rewrap_iter_Node_ptr_ptr_8471, __rewrap_iter_af2f,
    __rewrap_iter_c627, __rewrap_iter_c90d, __rewrap_iter_ce3e, __rewrap_iter_cebf,
    __rewrap_iter_const_MapRef_ptr_fa12, __rewrap_iter_const_iterator_9cdc, __rewrap_iter_const_u16_ptr_2679,
    __rewrap_iter_const_u8_ptr_6cd8, __rewrap_iter_d8ab, __rewrap_iter_da8c, __rewrap_iter_db7b, __rewrap_iter_dbfd,
    __rewrap_iter_e057, __rewrap_iter_ed81, __rewrap_iter_f362, __rewrap_iter_f497, __rewrap_iter_f541,
    __rewrap_iter_f84f, __rewrap_iter_fcc9, __unwrap_iter_0103, __unwrap_iter_033c, __unwrap_iter_06f9,
    __unwrap_iter_110d, __unwrap_iter_12fd, __unwrap_iter_146b, __unwrap_iter_1c2c, __unwrap_iter_1d43,
    __unwrap_iter_2ccb, __unwrap_iter_2ed7, __unwrap_iter_3b1e, __unwrap_iter_440f, __unwrap_iter_483e,
    __unwrap_iter_4acb, __unwrap_iter_4c8a, __unwrap_iter_5fb6, __unwrap_iter_6d58, __unwrap_iter_7494,
    __unwrap_iter_813d, __unwrap_iter_8357, __unwrap_iter_90b4, __unwrap_iter_90f6, __unwrap_iter_9573,
    __unwrap_iter_959c, __unwrap_iter_9688, __unwrap_iter_9fc9, __unwrap_iter_Node_ptr_ptr_785f, __unwrap_iter_a005,
    __unwrap_iter_a013, __unwrap_iter_bf9a, __unwrap_iter_c3f3, __unwrap_iter_cdf1,
    __unwrap_iter_const_MapRef_ptr_1a59, __unwrap_iter_const_iterator_00dc, __unwrap_iter_const_u16_ptr_97a7,
    __unwrap_iter_const_u8_ptr_e654, __unwrap_iter_d723, __unwrap_iter_ea0d, __unwrap_iter_ec49, __unwrap_iter_f0ad,
    __unwrap_iter_f54a, __unwrap_iter_f89c, __unwrap_iter_f933, __unwrap_iter_fc2c,
};
use crate::src::copies::lib::__bit::countr::__countr_zero_usize;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d, __Cr___wrap_iter_const_Kind_ptr_15281,
    __Cr___wrap_iter_const_Kind_ptr_d300a, __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321,
    __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63, __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86, __wrap_iter_2cb0,
    __wrap_iter_9cd7, __wrap_iter_AllocationObserver_ptr_ptr, __wrap_iter_HeapBase_ptr_ptr,
    __wrap_iter_HeapSnapshotTask_ptr_ptr, __wrap_iter_Isolate_ptr_ptr, __wrap_iter_Job_ptr_ptr,
    __wrap_iter_LogEventListener_ptr_ptr, __wrap_iter_MoveListener_ptr_ptr, __wrap_iter_MutablePage_ptr_ptr,
    __wrap_iter_Sampler_ptr_ptr, __wrap_iter_String16_ptr, __wrap_iter_Zone_ptr_ptr,
    __wrap_iter_const_BasePage_ptr_ptr, __wrap_iter_const_ExternalPointerTag_ptr,
    __wrap_iter_const_HeapObjectHeader_ptr_ptr, __wrap_iter_const_usize_ptr, __wrap_iter_dceb, __wrap_iter_fn_ptr,
    __wrap_iter_i32_ptr,
};
use crate::src::copies::lib::__string::constexpr_c_functions::{
    __Cr___constexpr_memchr_const_Kind_Kind_Kind_ptr_Kind_usize_128_baaec,
    __Cr___constexpr_memchr_const_Kind_Kind_Kind_ptr_Kind_usize_128_c384a, __constexpr_memchr_const_i8_i8,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_op_eq_fn_void_ptr_fn_void_ptr_pair_fn_void_ptr_ref_pair_fn_void_ptr_ref_441_8ae3b,
    __Cr_op_eq_fn_void_ptr_fn_void_ptr_pair_fn_void_ptr_ref_pair_fn_void_ptr_ref_441_c5f86,
    __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61, op_eq_String16_66e3, pair_String16_5977,
};
use crate::src::copies::lib::cwchar::{__constexpr_wmemchr_7c92, __constexpr_wmemchr_i32_i32};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::Sweeper_SweepingOnMutatorThreadObserver;
use crate::src::heap::gc_callbacks::GCRootsProvider;
use crate::src::heap::heap::HeapObjectAllocationTracker;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::Node;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef_const_iterator;

// generic implementation
#[inline]
pub unsafe fn __find_generic_const_u16_ptr_f076(
    __first: *const u16,
    __last: *const u16,
    __value: *const u16,
    __proj: *mut __identity,
) -> *const u16 {
    __find_if_const_u16_ptr_b2b6(__first, __last, &mut __find_generic_const_u16_ptr_f076_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_8d26(
    __first: *const *const HeapObjectHeader,
    __last: *const *const HeapObjectHeader,
    __value: *const *const HeapObjectHeader,
    __proj: *mut __identity,
) -> *const *const HeapObjectHeader {
    __find_if_8c69(__first, __last, &mut __find_generic_8d26_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_const_u8_ptr_2342(
    __first: *const u8,
    __last: *const u8,
    __value: *const i8,
    __proj: *mut __identity,
) -> *const u8 {
    __find_if_const_u8_ptr_236c(__first, __last, &mut __find_generic_const_u8_ptr_2342_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_const_usize_ptr_6fe7(
    __first: *const usize,
    __last: *const usize,
    __value: *const usize,
    __proj: *mut __identity,
) -> *const usize {
    __find_if_const_usize_ptr_ebe9(__first, __last, &mut __find_generic_const_usize_ptr_6fe7_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_const_u16_ptr_0182(
    __first: *const u16,
    __last: *const u16,
    __value: *const i8,
    __proj: *mut __identity,
) -> *const u16 {
    __find_if_const_u16_ptr_6df3(__first, __last, &mut __find_generic_const_u16_ptr_0182_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_8d5b(
    __first: *const ExternalPointerTag,
    __last: *const ExternalPointerTag,
    __value: *const ExternalPointerTag,
    __proj: *mut __identity,
) -> *const ExternalPointerTag {
    __find_if_27dc(__first, __last, &mut __find_generic_8d5b_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_const_MapRef_ptr_874b(
    __first: *const MapRef,
    __last: *const MapRef,
    __value: *const MapRef,
    __proj: *mut __identity,
) -> *const MapRef {
    __find_if_const_MapRef_ptr_e57f(
        __first,
        __last,
        &mut __find_generic_const_MapRef_ptr_874b_Lambda { __value },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_0c27(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __value: *const OpIndex,
    __proj: *mut __identity,
) -> *const OpIndex {
    __find_if_8eee(__first, __last, &mut __find_generic_0c27_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_51b7(
    __first: *const *const BasicBlock,
    __last: *const *const BasicBlock,
    __value: *const *const BasicBlock,
    __proj: *mut __identity,
) -> *const *const BasicBlock {
    __find_if_462c(__first, __last, &mut __find_generic_51b7_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_1052(
    __first: *const *mut BasePage,
    __last: *const *mut BasePage,
    __value: *const *mut BasePage,
    __proj: *mut __identity,
) -> *const *mut BasePage {
    __find_if_6063(__first, __last, &mut __find_generic_1052_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_HeapBase_ptr_ptr_c2a6(
    __first: *mut *mut HeapBase,
    __last: *mut *mut HeapBase,
    __value: *const *mut HeapBase,
    __proj: *mut __identity,
) -> *mut *mut HeapBase {
    __find_if_HeapBase_ptr_ptr_79ae(
        __first,
        __last,
        &mut __find_generic_HeapBase_ptr_ptr_c2a6_Lambda { __value },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_fd94(
    __first: *mut *mut MoveListener,
    __last: *mut *mut MoveListener,
    __value: *const *mut MoveListener,
    __proj: *mut __identity,
) -> *mut *mut MoveListener {
    __find_if_d9e1(__first, __last, &mut __find_generic_fd94_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_b779(
    __first: *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut StatsCollector_AllocationObserver,
    __value: *const *mut StatsCollector_AllocationObserver,
    __proj: *mut __identity,
) -> *mut *mut StatsCollector_AllocationObserver {
    __find_if_d179(__first, __last, &mut __find_generic_b779_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_c35c(
    __first: *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut StatsCollector_AllocationObserver,
    __value: *const *mut rt::c_void,
    __proj: *mut __identity,
) -> *mut *mut StatsCollector_AllocationObserver {
    __find_if_f319(__first, __last, &mut __find_generic_c35c_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_4c90(
    __first: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __last: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __value: *const *mut Sweeper_SweepingOnMutatorThreadObserver,
    __proj: *mut __identity,
) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    __find_if_bca5(__first, __last, &mut __find_generic_4c90_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_288f(
    __first: *mut pair_String16_5977,
    __last: *mut pair_String16_5977,
    __value: *const pair_String16_5977,
    __proj: *mut __identity,
) -> *mut pair_String16_5977 {
    __find_if_927a(__first, __last, &mut __find_generic_288f_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_0f90(
    __first: *mut __Cr_pair_fn_void_ptr_b2c61,
    __last: *mut __Cr_pair_fn_void_ptr_b2c61,
    __value: *const __Cr_pair_fn_void_ptr_b2c61,
    __proj: *mut __identity,
) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    __find_if_4e73(__first, __last, &mut __find_generic_0f90_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_dc94(
    __first: *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut __Cr_pair_fn_void_ptr_77475,
    __value: *const __Cr_pair_fn_void_ptr_77475,
    __proj: *mut __identity,
) -> *mut __Cr_pair_fn_void_ptr_77475 {
    __find_if_14b2(__first, __last, &mut __find_generic_dc94_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_715b(
    __first: *mut __Cr_shared_ptr_BackingStore_908c5,
    __last: *mut __Cr_shared_ptr_BackingStore_908c5,
    __value: *const __Cr_shared_ptr_BackingStore_908c5,
    __proj: *mut __identity,
) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
    __find_if_143c(__first, __last, &mut __find_generic_715b_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_string_ptr_acbf(
    __first: *mut string,
    __last: *mut string,
    __value: *const string,
    __proj: *mut __identity,
) -> *mut string {
    __find_if_string_ptr_6307(__first, __last, &mut __find_generic_string_ptr_acbf_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_usize_ptr_9c99(
    __first: *mut usize,
    __last: *mut usize,
    __value: *const usize,
    __proj: *mut __identity,
) -> *mut usize {
    __find_if_usize_ptr_d384(__first, __last, &mut __find_generic_usize_ptr_9c99_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_18d6(
    __first: *mut *mut GCRootsProvider,
    __last: *mut *mut GCRootsProvider,
    __value: *const *mut GCRootsProvider,
    __proj: *mut __identity,
) -> *mut *mut GCRootsProvider {
    __find_if_6c6d(__first, __last, &mut __find_generic_18d6_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_a597(
    __first: *mut *mut HeapObjectAllocationTracker,
    __last: *mut *mut HeapObjectAllocationTracker,
    __value: *const *mut HeapObjectAllocationTracker,
    __proj: *mut __identity,
) -> *mut *mut HeapObjectAllocationTracker {
    __find_if_9c7b(__first, __last, &mut __find_generic_a597_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_Isolate_ptr_ptr_9993(
    __first: *mut *mut Isolate,
    __last: *mut *mut Isolate,
    __value: *const *mut Isolate,
    __proj: *mut __identity,
) -> *mut *mut Isolate {
    __find_if_Isolate_ptr_ptr_0d9c(__first, __last, &mut __find_generic_Isolate_ptr_ptr_9993_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_Job_ptr_ptr_aa6a(
    __first: *mut *mut LazyCompileDispatcher_Job,
    __last: *mut *mut LazyCompileDispatcher_Job,
    __value: *const *mut LazyCompileDispatcher_Job,
    __proj: *mut __identity,
) -> *mut *mut LazyCompileDispatcher_Job {
    __find_if_Job_ptr_ptr_6501(__first, __last, &mut __find_generic_Job_ptr_ptr_aa6a_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_8c16(
    __first: *mut *mut LogEventListener,
    __last: *mut *mut LogEventListener,
    __value: *const *mut LogEventListener,
    __proj: *mut __identity,
) -> *mut *mut LogEventListener {
    __find_if_0107(__first, __last, &mut __find_generic_8c16_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_7cd6(
    __first: *mut *mut MutablePage,
    __last: *mut *mut MutablePage,
    __value: *const *mut MutablePage,
    __proj: *mut __identity,
) -> *mut *mut MutablePage {
    __find_if_af2a(__first, __last, &mut __find_generic_7cd6_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_4597(
    __first: *mut *mut NormalPage,
    __last: *mut *mut NormalPage,
    __value: *const *mut NormalPage,
    __proj: *mut __identity,
) -> *mut *mut NormalPage {
    __find_if_5f6a(__first, __last, &mut __find_generic_4597_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_Zone_ptr_ptr_d928(
    __first: *mut *mut Zone,
    __last: *mut *mut Zone,
    __value: *const *mut Zone,
    __proj: *mut __identity,
) -> *mut *mut Zone {
    __find_if_Zone_ptr_ptr_5b61(__first, __last, &mut __find_generic_Zone_ptr_ptr_d928_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_const_iterator_3e61(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __value: *const MapRef,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    __find_if_const_iterator_11b6(__first, __last, &mut __find_generic_const_iterator_3e61_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_e422(
    __first: *mut *mut GraphDecorator,
    __last: *mut *mut GraphDecorator,
    __value: *const *mut GraphDecorator,
    __proj: *mut __identity,
) -> *mut *mut GraphDecorator {
    __find_if_c8fd(__first, __last, &mut __find_generic_e422_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_e70b(
    __first: *mut InstructionOperand,
    __last: *mut InstructionOperand,
    __value: *const InstructionOperand,
    __proj: *mut __identity,
) -> *mut InstructionOperand {
    __find_if_d89f(__first, __last, &mut __find_generic_e70b_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_63bb(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __value: *const *mut InstructionScheduler_ScheduleGraphNode,
    __proj: *mut __identity,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __find_if_3ac5(__first, __last, &mut __find_generic_63bb_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_1ee7(
    __first: *mut *mut TopLevelLiveRange,
    __last: *mut *mut TopLevelLiveRange,
    __value: *const *mut TopLevelLiveRange,
    __proj: *mut __identity,
) -> *mut *mut TopLevelLiveRange {
    __find_if_301a(__first, __last, &mut __find_generic_1ee7_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_50fb(
    __first: *mut *mut BasicBlock,
    __last: *mut *mut BasicBlock,
    __value: *const *mut BasicBlock,
    __proj: *mut __identity,
) -> *mut *mut BasicBlock {
    __find_if_e206(__first, __last, &mut __find_generic_50fb_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_Node_ptr_ptr_3df7(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __value: *const *mut Node,
    __proj: *mut __identity,
) -> *mut *mut Node {
    __find_if_Node_ptr_ptr_dc04(__first, __last, &mut __find_generic_Node_ptr_ptr_3df7_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_Sampler_ptr_ptr_fa7e(
    __first: *mut *mut Sampler,
    __last: *mut *mut Sampler,
    __value: *const *mut Sampler,
    __proj: *mut __identity,
) -> *mut *mut Sampler {
    __find_if_Sampler_ptr_ptr_a713(__first, __last, &mut __find_generic_Sampler_ptr_ptr_fa7e_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_String16_ptr_3d0d(
    __first: *mut String16,
    __last: *mut String16,
    __value: *const String16,
    __proj: *mut __identity,
) -> *mut String16 {
    __find_if_String16_ptr_1340(__first, __last, &mut __find_generic_String16_ptr_3d0d_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_271c(
    __first: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __last: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __value: *const *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __proj: *mut __identity,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    __find_if_ffb8(__first, __last, &mut __find_generic_271c_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_fn_ptr_fn_ptr_fn___identity(
    __first: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    __last: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    __value: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    __proj: *mut __identity,
) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __find_if_fn_ptr_fn_ptr_5321(
        __first,
        __last,
        &mut __find_generic_fn_ptr_fn_ptr_fn___identity_Lambda { __value },
        __proj,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_288f_Lambda {
    pub __value: *const pair_String16_5977,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_dc94_Lambda {
    pub __value: *const __Cr_pair_fn_void_ptr_77475,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_0f90_Lambda {
    pub __value: *const __Cr_pair_fn_void_ptr_b2c61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_String16_ptr_3d0d_Lambda {
    pub __value: *const String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_const_iterator_3e61_Lambda {
    pub __value: *const MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_const_MapRef_ptr_874b_Lambda {
    pub __value: *const MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_e70b_Lambda {
    pub __value: *const InstructionOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_string_ptr_acbf_Lambda {
    pub __value: *const string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_715b_Lambda {
    pub __value: *const __Cr_shared_ptr_BackingStore_908c5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_8d5b_Lambda {
    pub __value: *const ExternalPointerTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_0c27_Lambda {
    pub __value: *const OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_51b7_Lambda {
    pub __value: *const *const BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_8d26_Lambda {
    pub __value: *const *const HeapObjectHeader,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_1052_Lambda {
    pub __value: *const *mut BasePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_18d6_Lambda {
    pub __value: *const *mut GCRootsProvider,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_7cd6_Lambda {
    pub __value: *const *mut MutablePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_b779_Lambda {
    pub __value: *const *mut StatsCollector_AllocationObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_63bb_Lambda {
    pub __value: *const *mut InstructionScheduler_ScheduleGraphNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_Zone_ptr_ptr_d928_Lambda {
    pub __value: *const *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_50fb_Lambda {
    pub __value: *const *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_8c16_Lambda {
    pub __value: *const *mut LogEventListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_271c_Lambda {
    pub __value: *const *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_4c90_Lambda {
    pub __value: *const *mut Sweeper_SweepingOnMutatorThreadObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_Isolate_ptr_ptr_9993_Lambda {
    pub __value: *const *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_Node_ptr_ptr_3df7_Lambda {
    pub __value: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_Sampler_ptr_ptr_fa7e_Lambda {
    pub __value: *const *mut Sampler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_e422_Lambda {
    pub __value: *const *mut GraphDecorator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_4597_Lambda {
    pub __value: *const *mut NormalPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_HeapBase_ptr_ptr_c2a6_Lambda {
    pub __value: *const *mut HeapBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_a597_Lambda {
    pub __value: *const *mut HeapObjectAllocationTracker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_1ee7_Lambda {
    pub __value: *const *mut TopLevelLiveRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_fd94_Lambda {
    pub __value: *const *mut MoveListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_Job_ptr_ptr_aa6a_Lambda {
    pub __value: *const *mut LazyCompileDispatcher_Job,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_c35c_Lambda {
    pub __value: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_fn_ptr_fn_ptr_fn___identity_Lambda {
    pub __value: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_const_u16_ptr_0182_Lambda {
    pub __value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_const_u8_ptr_2342_Lambda {
    pub __value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_const_u16_ptr_f076_Lambda {
    pub __value: *const u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_usize_ptr_9c99_Lambda {
    pub __value: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_const_usize_ptr_6fe7_Lambda {
    pub __value: *const usize,
}

impl __find_generic_const_u16_ptr_f076_Lambda {
    #[inline]
    pub unsafe fn call_u16_ref(this: *const Self, __val: u16) -> bool { __val == *(*this).__value }
}

impl __find_generic_8d26_Lambda {
    #[inline]
    pub unsafe fn call_HeapObjectHeader_ptr_ref(this: *const Self, __val: *const HeapObjectHeader) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_const_u8_ptr_2342_Lambda {
    #[inline]
    pub unsafe fn call_u8_ref(this: *const Self, __val: u8) -> bool { __val as i32 == *(*this).__value as i32 }
}

impl __find_generic_const_usize_ptr_6fe7_Lambda {
    #[inline]
    pub unsafe fn call_usize_ref(this: *const Self, __val: usize) -> bool { __val == *(*this).__value }
}

impl __find_generic_const_u16_ptr_0182_Lambda {
    #[inline]
    pub unsafe fn call_u16_ref(this: *const Self, __val: u16) -> bool { __val as i32 == *(*this).__value as i32 }
}

impl __find_generic_8d5b_Lambda {
    #[inline]
    pub unsafe fn call_ExternalPointerTag_ref(this: *const Self, __val: ExternalPointerTag) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_const_MapRef_ptr_874b_Lambda {
    #[inline]
    pub unsafe fn call_MapRef_ref(this: *const Self, __val: MapRef) -> bool {
        op_eq(__val.base.base, (*(*this).__value).base.base)
    }
}

impl __find_generic_0c27_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_ref(this: *const Self, __val: OpIndex) -> bool { __val.op_eq(*(*this).__value) }
}

impl __find_generic_51b7_Lambda {
    #[inline]
    pub unsafe fn call_BasicBlock_ptr_ref(this: *const Self, __val: *const BasicBlock) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_1052_Lambda {
    #[inline]
    pub unsafe fn call_BasePage_ptr_ref(this: *const Self, __val: *mut BasePage) -> bool { __val == *(*this).__value }
}

impl __find_generic_HeapBase_ptr_ptr_c2a6_Lambda {
    #[inline]
    pub unsafe fn call_HeapBase_ptr_ref(this: *const Self, __val: *mut HeapBase) -> bool { __val == *(*this).__value }
}

impl __find_generic_fd94_Lambda {
    #[inline]
    pub unsafe fn call_MoveListener_ptr_ref(this: *const Self, __val: *mut MoveListener) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_c35c_Lambda {
    #[inline]
    pub unsafe fn call_AllocationObserver_ptr_ref(
        this: *const Self,
        __val: *mut StatsCollector_AllocationObserver,
    ) -> bool {
        __val.is_null()
    }
}

impl __find_generic_b779_Lambda {
    #[inline]
    pub unsafe fn call_AllocationObserver_ptr_ref(
        this: *const Self,
        __val: *mut StatsCollector_AllocationObserver,
    ) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_4c90_Lambda {
    #[inline]
    pub unsafe fn call_bd8f(this: *const Self, __val: *mut Sweeper_SweepingOnMutatorThreadObserver) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_288f_Lambda {
    #[inline]
    pub unsafe fn call_ae1a(this: *const Self, __val: *mut pair_String16_5977) -> bool {
        op_eq_String16_66e3(__val, (*this).__value)
    }
}

impl __find_generic_0f90_Lambda {
    #[inline]
    pub unsafe fn call_pair_fn_void_ptr_ref(this: *const Self, __val: __Cr_pair_fn_void_ptr_b2c61) -> bool {
        __Cr_op_eq_fn_void_ptr_fn_void_ptr_pair_fn_void_ptr_ref_pair_fn_void_ptr_ref_441_8ae3b(__val, *(*this).__value)
    }
}

impl __find_generic_dc94_Lambda {
    #[inline]
    pub unsafe fn call_pair_fn_void_ptr_ref(this: *const Self, __val: __Cr_pair_fn_void_ptr_77475) -> bool {
        __Cr_op_eq_fn_void_ptr_fn_void_ptr_pair_fn_void_ptr_ref_pair_fn_void_ptr_ref_441_c5f86(__val, *(*this).__value)
    }
}

impl __find_generic_715b_Lambda {
    #[inline]
    pub unsafe fn call_shared_ptr_BackingStore_ref(
        this: *const Self,
        __val: __Cr_shared_ptr_BackingStore_908c5,
    ) -> bool {
        op_eq_BackingStore_BackingStore(__val, *(*this).__value)
    }
}

impl __find_generic_string_ptr_acbf_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __val: *mut string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(__val, (*this).__value)
    }
}

impl __find_generic_usize_ptr_9c99_Lambda {
    #[inline]
    pub unsafe fn call_usize_ref(this: *const Self, __val: usize) -> bool { __val == *(*this).__value }
}

impl __find_generic_18d6_Lambda {
    #[inline]
    pub unsafe fn call_GCRootsProvider_ptr_ref(this: *const Self, __val: *mut GCRootsProvider) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_a597_Lambda {
    #[inline]
    pub unsafe fn call_4272(this: *const Self, __val: *mut HeapObjectAllocationTracker) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_Isolate_ptr_ptr_9993_Lambda {
    #[inline]
    pub unsafe fn call_Isolate_ptr_ref(this: *const Self, __val: *mut Isolate) -> bool { __val == *(*this).__value }
}

impl __find_generic_Job_ptr_ptr_aa6a_Lambda {
    #[inline]
    pub unsafe fn call_Job_ptr_ref(this: *const Self, __val: *mut LazyCompileDispatcher_Job) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_8c16_Lambda {
    #[inline]
    pub unsafe fn call_LogEventListener_ptr_ref(this: *const Self, __val: *mut LogEventListener) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_7cd6_Lambda {
    #[inline]
    pub unsafe fn call_MutablePage_ptr_ref(this: *const Self, __val: *mut MutablePage) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_4597_Lambda {
    #[inline]
    pub unsafe fn call_NormalPage_ptr_ref(this: *const Self, __val: *mut NormalPage) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_Zone_ptr_ptr_d928_Lambda {
    #[inline]
    pub unsafe fn call_Zone_ptr_ref(this: *const Self, __val: *mut Zone) -> bool { __val == *(*this).__value }
}

impl __find_generic_const_iterator_3e61_Lambda {
    #[inline]
    pub unsafe fn call_MapRef(this: *const Self, __val: MapRef) -> bool {
        op_eq(__val.base.base, (*(*this).__value).base.base)
    }
}

impl __find_generic_e422_Lambda {
    #[inline]
    pub unsafe fn call_GraphDecorator_ptr_ref(this: *const Self, __val: *mut GraphDecorator) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_e70b_Lambda {
    #[inline]
    pub unsafe fn call_InstructionOperand_ref(this: *const Self, __val: *mut InstructionOperand) -> bool {
        InstructionOperand::op_eq(__val, (*this).__value)
    }
}

impl __find_generic_63bb_Lambda {
    #[inline]
    pub unsafe fn call_ScheduleGraphNode_ptr_ref(
        this: *const Self,
        __val: *mut InstructionScheduler_ScheduleGraphNode,
    ) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_1ee7_Lambda {
    #[inline]
    pub unsafe fn call_TopLevelLiveRange_ptr_ref(this: *const Self, __val: *mut TopLevelLiveRange) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_50fb_Lambda {
    #[inline]
    pub unsafe fn call_BasicBlock_ptr_ref(this: *const Self, __val: *mut BasicBlock) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_Node_ptr_ptr_3df7_Lambda {
    #[inline]
    pub unsafe fn call_Node_ptr_ref(this: *const Self, __val: *mut Node) -> bool { __val == *(*this).__value }
}

impl __find_generic_Sampler_ptr_ptr_fa7e_Lambda {
    #[inline]
    pub unsafe fn call_Sampler_ptr_ref(this: *const Self, __val: *mut Sampler) -> bool { __val == *(*this).__value }
}

impl __find_generic_String16_ptr_3d0d_Lambda {
    #[inline]
    pub unsafe fn call_String16_ref(this: *const Self, __val: *mut String16) -> bool {
        String16::op_eq(__val, (*this).__value)
    }
}

impl __find_generic_271c_Lambda {
    #[inline]
    pub unsafe fn call_HeapSnapshotTask_ptr_ref(
        this: *const Self,
        __val: *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    ) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_fn_ptr_fn_ptr_fn___identity_Lambda {
    #[inline]
    pub unsafe fn call_fn_ref(
        this: *const Self,
        __val: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    ) -> bool {
        rt::fn_address(__val) == rt::fn_address(*(*this).__value)
    }
}

#[inline]
pub unsafe fn __find_const_u8_ptr_f393(
    __first: *const u8,
    __last: *const u8,
    __value: *const i8,
    __proj: *mut __identity,
) -> *const u8 {
    __find_generic_const_u8_ptr_2342(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_const_u16_ptr_9bfd(
    __first: *const u16,
    __last: *const u16,
    __value: *const i8,
    __proj: *mut __identity,
) -> *const u16 {
    __find_generic_const_u16_ptr_0182(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_const_MapRef_ptr_bcb0(
    __first: *const MapRef,
    __last: *const MapRef,
    __value: *const MapRef,
    __proj: *mut __identity,
) -> *const MapRef {
    __find_generic_const_MapRef_ptr_874b(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_5d99(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __value: *const OpIndex,
    __proj: *mut __identity,
) -> *const OpIndex {
    __find_generic_0c27(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_219f(
    __first: *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut StatsCollector_AllocationObserver,
    __value: *const *mut rt::c_void,
    __proj: *mut __identity,
) -> *mut *mut StatsCollector_AllocationObserver {
    __find_generic_c35c(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_3b88(
    __first: *mut pair_String16_5977,
    __last: *mut pair_String16_5977,
    __value: *const pair_String16_5977,
    __proj: *mut __identity,
) -> *mut pair_String16_5977 {
    __find_generic_288f(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_cc6a(
    __first: *mut __Cr_pair_fn_void_ptr_b2c61,
    __last: *mut __Cr_pair_fn_void_ptr_b2c61,
    __value: *const __Cr_pair_fn_void_ptr_b2c61,
    __proj: *mut __identity,
) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    __find_generic_0f90(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_b88d(
    __first: *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut __Cr_pair_fn_void_ptr_77475,
    __value: *const __Cr_pair_fn_void_ptr_77475,
    __proj: *mut __identity,
) -> *mut __Cr_pair_fn_void_ptr_77475 {
    __find_generic_dc94(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_836d(
    __first: *mut __Cr_shared_ptr_BackingStore_908c5,
    __last: *mut __Cr_shared_ptr_BackingStore_908c5,
    __value: *const __Cr_shared_ptr_BackingStore_908c5,
    __proj: *mut __identity,
) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
    __find_generic_715b(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string_ptr_7fef(
    __first: *mut string,
    __last: *mut string,
    __value: *const string,
    __proj: *mut __identity,
) -> *mut string {
    __find_generic_string_ptr_acbf(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_const_iterator_1e70(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __value: *const MapRef,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    __find_generic_const_iterator_3e61(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_c1d2(
    __first: *mut InstructionOperand,
    __last: *mut InstructionOperand,
    __value: *const InstructionOperand,
    __proj: *mut __identity,
) -> *mut InstructionOperand {
    __find_generic_e70b(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_String16_ptr_56d6(
    __first: *mut String16,
    __last: *mut String16,
    __value: *const String16,
    __proj: *mut __identity,
) -> *mut String16 {
    __find_generic_String16_ptr_3d0d(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_vectorized_const_u16_u16(mut __first: *const u16, __last: *const u16, __value: u16) -> *const u16 {
    {
        let unroll_count: usize = 4;
        let vec_size: usize = 16;
        let orig_first = __first;
        let values: rt::Vector<u16, 16> = rt::vector::splat::<u16, 16>(__value);
        while rt::ptr_diff(__last, __first) as usize >= unroll_count.wrapping_mul(vec_size) {
            {
                let mut lhs = rt::room!([rt::Vector<u16, 16>; 4]);
                let mut i: usize = 0;
                while i != unroll_count {
                    *(&raw mut lhs as *mut rt::Vector<u16, 16>).add(i) =
                        __Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_08b61(
                            __first.add(i.wrapping_mul(vec_size)),
                        );
                    i = i.wrapping_add(1);
                }
                let mut i_2: usize = 0;
                while i_2 != unroll_count {
                    {
                        let cmp_res: rt::Vector<i16, 16> =
                            rt::vector::eq(*(&raw mut lhs as *mut rt::Vector<u16, 16>).add(i_2), values);
                        if __any_of_i16_16(cmp_res) {
                            let offset: usize =
                                i_2.wrapping_mul(vec_size).wrapping_add(__find_first_set_i16_16(cmp_res));
                            return __first.add(offset);
                        }
                    }
                    i_2 = i_2.wrapping_add(1);
                }
                __first = __first.add(unroll_count.wrapping_mul(vec_size));
            }
        }
        // check the remaining 0-3 vectors
        while rt::ptr_diff(__last, __first) as usize >= vec_size {
            {
                let cmp_res_2: rt::Vector<i16, 16> =
                    rt::vector::eq(__Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_08b61(__first), values);
                if __any_of_i16_16(cmp_res_2) {
                    return __first.add(__find_first_set_i16_16(cmp_res_2));
                }
            }
            __first = __first.add(vec_size);
        }
        if rt::ptr_diff(__last, __first) == 0 {
            return __first;
        }
        // Check if we can load elements in front of the current pointer. If that's the case load a vector at
        // (last - vector_size) to check the remaining elements
        if rt::ptr_diff(__first, orig_first) as usize >= vec_size {
            __first = __last.offset((vec_size as isize).wrapping_neg());
            return __first.add(__find_first_set_i16_16(rt::vector::eq(
                __Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_08b61(__first),
                values,
            )));
        }
    }
    let mut proj = rt::room!(__identity);
    __find_generic_const_u16_ptr_f076(__first, __last, &raw const __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_vectorized_const_usize_usize(
    mut __first: *const usize,
    __last: *const usize,
    __value: usize,
) -> *const usize {
    {
        let unroll_count: usize = 4;
        let vec_size: usize = 4;
        let orig_first = __first;
        let values: rt::Vector<u64, 4> = rt::vector::splat::<u64, 4>(__value as u64);
        while rt::ptr_diff(__last, __first) as usize >= unroll_count.wrapping_mul(vec_size) {
            {
                let mut lhs = rt::room!([rt::Vector<u64, 4>; 4]);
                let mut i: usize = 0;
                while i != unroll_count {
                    *(&raw mut lhs as *mut rt::Vector<u64, 4>).add(i) =
                        __load_vector_usizex4_const_usize_ptr(__first.add(i.wrapping_mul(vec_size)));
                    i = i.wrapping_add(1);
                }
                let mut i_2: usize = 0;
                while i_2 != unroll_count {
                    {
                        let cmp_res: rt::x86::__m256i =
                            rt::vector::eq(*(&raw mut lhs as *mut rt::Vector<u64, 4>).add(i_2), values);
                        if __any_of_isize_4(cmp_res) {
                            let offset: usize =
                                i_2.wrapping_mul(vec_size).wrapping_add(__find_first_set_isize_4(cmp_res));
                            return __first.add(offset);
                        }
                    }
                    i_2 = i_2.wrapping_add(1);
                }
                __first = __first.add(unroll_count.wrapping_mul(vec_size));
            }
        }
        // check the remaining 0-3 vectors
        while rt::ptr_diff(__last, __first) as usize >= vec_size {
            {
                let cmp_res_2: rt::x86::__m256i =
                    rt::vector::eq(__load_vector_usizex4_const_usize_ptr(__first), values);
                if __any_of_isize_4(cmp_res_2) {
                    return __first.add(__find_first_set_isize_4(cmp_res_2));
                }
            }
            __first = __first.add(vec_size);
        }
        if rt::ptr_diff(__last, __first) == 0 {
            return __first;
        }
        // Check if we can load elements in front of the current pointer. If that's the case load a vector at
        // (last - vector_size) to check the remaining elements
        if rt::ptr_diff(__first, orig_first) as usize >= vec_size {
            __first = __last.offset((vec_size as isize).wrapping_neg());
            return __first
                .add(__find_first_set_isize_4(rt::vector::eq(__load_vector_usizex4_const_usize_ptr(__first), values)));
        }
    }
    let mut proj = rt::room!(__identity);
    __find_generic_const_usize_ptr_6fe7(__first, __last, &raw const __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_vectorized_usize_usize(mut __first: *mut usize, __last: *mut usize, __value: usize) -> *mut usize {
    {
        let unroll_count: usize = 4;
        let vec_size: usize = 4;
        let orig_first = __first;
        let values: rt::Vector<u64, 4> = rt::vector::splat::<u64, 4>(__value as u64);
        while rt::ptr_diff(__last, __first) as usize >= unroll_count.wrapping_mul(vec_size) {
            {
                let mut lhs = rt::room!([rt::Vector<u64, 4>; 4]);
                let mut i: usize = 0;
                while i != unroll_count {
                    *(&raw mut lhs as *mut rt::Vector<u64, 4>).add(i) =
                        __load_vector_usizex4_usize_ptr(__first.add(i.wrapping_mul(vec_size)));
                    i = i.wrapping_add(1);
                }
                let mut i_2: usize = 0;
                while i_2 != unroll_count {
                    {
                        let cmp_res: rt::x86::__m256i =
                            rt::vector::eq(*(&raw mut lhs as *mut rt::Vector<u64, 4>).add(i_2), values);
                        if __any_of_isize_4(cmp_res) {
                            let offset: usize =
                                i_2.wrapping_mul(vec_size).wrapping_add(__find_first_set_isize_4(cmp_res));
                            return __first.add(offset);
                        }
                    }
                    i_2 = i_2.wrapping_add(1);
                }
                __first = __first.add(unroll_count.wrapping_mul(vec_size));
            }
        }
        // check the remaining 0-3 vectors
        while rt::ptr_diff(__last, __first) as usize >= vec_size {
            {
                let cmp_res_2: rt::x86::__m256i = rt::vector::eq(__load_vector_usizex4_usize_ptr(__first), values);
                if __any_of_isize_4(cmp_res_2) {
                    return __first.add(__find_first_set_isize_4(cmp_res_2));
                }
            }
            __first = __first.add(vec_size);
        }
        if rt::ptr_diff(__last, __first) == 0 {
            return __first;
        }
        // Check if we can load elements in front of the current pointer. If that's the case load a vector at
        // (last - vector_size) to check the remaining elements
        if rt::ptr_diff(__first, orig_first) as usize >= vec_size {
            __first = __last.offset((vec_size as isize).wrapping_neg());
            return __first
                .add(__find_first_set_isize_4(rt::vector::eq(__load_vector_usizex4_usize_ptr(__first), values)));
        }
    }
    let mut proj = rt::room!(__identity);
    __find_generic_usize_ptr_9c99(__first, __last, &raw const __value, &raw mut proj)
}

// trivially equality comparable implementations
#[inline]
pub unsafe fn __find_const_i8_i8___identity_0(
    __first: *const i8,
    __last: *const i8,
    __value: i8,
    p4: __identity,
) -> *const i8 {
    let ret_ = __constexpr_memchr_const_i8_i8(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_const_u16_u16___identity_0(
    __first: *const u16,
    __last: *const u16,
    __value: u16,
    p4: __identity,
) -> *const u16 {
    __find_vectorized_const_u16_u16(__first, __last, __value)
}

#[inline]
pub unsafe fn __find_0bd7(
    __first: *const *const HeapObjectHeader,
    __last: *const *const HeapObjectHeader,
    __value: *const *const HeapObjectHeader,
    p4: __identity,
) -> *const *const HeapObjectHeader {
    let mut proj = rt::room!(__identity);
    __find_generic_8d26(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_const_usize_usize___identity_0(
    __first: *const usize,
    __last: *const usize,
    __value: usize,
    p4: __identity,
) -> *const usize {
    __find_vectorized_const_usize_usize(__first, __last, __value)
}

#[inline]
pub unsafe fn __find_db3a(
    __first: *const ExternalPointerTag,
    __last: *const ExternalPointerTag,
    __value: *const ExternalPointerTag,
    p4: __identity,
) -> *const ExternalPointerTag {
    let mut proj = rt::room!(__identity);
    __find_generic_8d5b(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_c91b(
    __first: *const SpeculationMode,
    __last: *const SpeculationMode,
    __value: SpeculationMode,
    p4: __identity,
) -> *const SpeculationMode {
    let ret_ = __constexpr_wmemchr_7c92(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __Cr___find_const_Kind_Kind___identity_0_Kind_ptr_Kind_ptr_Kind_ref___identity_ref_123_1a34c(
    __first: *const Simd128BinopOp_Kind,
    __last: *const Simd128BinopOp_Kind,
    __value: Simd128BinopOp_Kind,
    p4: __identity,
) -> *const Simd128BinopOp_Kind {
    let ret_ = __Cr___constexpr_memchr_const_Kind_Kind_Kind_ptr_Kind_usize_128_c384a(
        __first,
        __value,
        rt::ptr_diff(__last, __first) as usize,
    );
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __Cr___find_const_Kind_Kind___identity_0_Kind_ptr_Kind_ptr_Kind_ref___identity_ref_123_67746(
    __first: *const Simd128UnaryOp_Kind,
    __last: *const Simd128UnaryOp_Kind,
    __value: Simd128UnaryOp_Kind,
    p4: __identity,
) -> *const Simd128UnaryOp_Kind {
    let ret_ = __Cr___constexpr_memchr_const_Kind_Kind_Kind_ptr_Kind_usize_128_baaec(
        __first,
        __value,
        rt::ptr_diff(__last, __first) as usize,
    );
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_3022(
    __first: *const *const BasicBlock,
    __last: *const *const BasicBlock,
    __value: *const *const BasicBlock,
    p4: __identity,
) -> *const *const BasicBlock {
    let mut proj = rt::room!(__identity);
    __find_generic_51b7(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_a016(
    __first: *const *mut BasePage,
    __last: *const *mut BasePage,
    __value: *const *mut BasePage,
    p4: __identity,
) -> *const *mut BasePage {
    let mut proj = rt::room!(__identity);
    __find_generic_1052(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_HeapBase_ptr_5de9(
    __first: *mut *mut HeapBase,
    __last: *mut *mut HeapBase,
    __value: *const *mut HeapBase,
    p4: __identity,
) -> *mut *mut HeapBase {
    let mut proj = rt::room!(__identity);
    __find_generic_HeapBase_ptr_ptr_c2a6(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_MoveListener_ptr_90aa(
    __first: *mut *mut MoveListener,
    __last: *mut *mut MoveListener,
    __value: *const *mut MoveListener,
    p4: __identity,
) -> *mut *mut MoveListener {
    let mut proj = rt::room!(__identity);
    __find_generic_fd94(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_c6ea(
    __first: *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut StatsCollector_AllocationObserver,
    __value: *const *mut StatsCollector_AllocationObserver,
    p4: __identity,
) -> *mut *mut StatsCollector_AllocationObserver {
    let mut proj = rt::room!(__identity);
    __find_generic_b779(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_e301(
    __first: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __last: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __value: *const *mut Sweeper_SweepingOnMutatorThreadObserver,
    p4: __identity,
) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    let mut proj = rt::room!(__identity);
    __find_generic_4c90(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_i32_i32___identity_0(
    __first: *mut i32,
    __last: *mut i32,
    __value: i32,
    p4: __identity,
) -> *mut i32 {
    let ret_ = __constexpr_wmemchr_i32_i32(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_usize_usize___identity_0(
    __first: *mut usize,
    __last: *mut usize,
    __value: usize,
    p4: __identity,
) -> *mut usize {
    __find_vectorized_usize_usize(__first, __last, __value)
}

#[inline]
pub unsafe fn __find_1093(
    __first: *mut *mut GCRootsProvider,
    __last: *mut *mut GCRootsProvider,
    __value: *const *mut GCRootsProvider,
    p4: __identity,
) -> *mut *mut GCRootsProvider {
    let mut proj = rt::room!(__identity);
    __find_generic_18d6(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_591f(
    __first: *mut *mut HeapObjectAllocationTracker,
    __last: *mut *mut HeapObjectAllocationTracker,
    __value: *const *mut HeapObjectAllocationTracker,
    p4: __identity,
) -> *mut *mut HeapObjectAllocationTracker {
    let mut proj = rt::room!(__identity);
    __find_generic_a597(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_Isolate_ptr_d9c7(
    __first: *mut *mut Isolate,
    __last: *mut *mut Isolate,
    __value: *const *mut Isolate,
    p4: __identity,
) -> *mut *mut Isolate {
    let mut proj = rt::room!(__identity);
    __find_generic_Isolate_ptr_ptr_9993(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_Job_ptr_Job_ptr___identity_0(
    __first: *mut *mut LazyCompileDispatcher_Job,
    __last: *mut *mut LazyCompileDispatcher_Job,
    __value: *const *mut LazyCompileDispatcher_Job,
    p4: __identity,
) -> *mut *mut LazyCompileDispatcher_Job {
    let mut proj = rt::room!(__identity);
    __find_generic_Job_ptr_ptr_aa6a(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_1484(
    __first: *mut *mut LogEventListener,
    __last: *mut *mut LogEventListener,
    __value: *const *mut LogEventListener,
    p4: __identity,
) -> *mut *mut LogEventListener {
    let mut proj = rt::room!(__identity);
    __find_generic_8c16(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_MutablePage_ptr_e776(
    __first: *mut *mut MutablePage,
    __last: *mut *mut MutablePage,
    __value: *const *mut MutablePage,
    p4: __identity,
) -> *mut *mut MutablePage {
    let mut proj = rt::room!(__identity);
    __find_generic_7cd6(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_NormalPage_ptr_d8f8(
    __first: *mut *mut NormalPage,
    __last: *mut *mut NormalPage,
    __value: *const *mut NormalPage,
    p4: __identity,
) -> *mut *mut NormalPage {
    let mut proj = rt::room!(__identity);
    __find_generic_4597(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_Zone_ptr_Zone_ptr___identity_0(
    __first: *mut *mut Zone,
    __last: *mut *mut Zone,
    __value: *const *mut Zone,
    p4: __identity,
) -> *mut *mut Zone {
    let mut proj = rt::room!(__identity);
    __find_generic_Zone_ptr_ptr_d928(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_ee89(
    __first: *mut *mut GraphDecorator,
    __last: *mut *mut GraphDecorator,
    __value: *const *mut GraphDecorator,
    p4: __identity,
) -> *mut *mut GraphDecorator {
    let mut proj = rt::room!(__identity);
    __find_generic_e422(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_f225(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __value: *const *mut InstructionScheduler_ScheduleGraphNode,
    p4: __identity,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    let mut proj = rt::room!(__identity);
    __find_generic_63bb(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_e999(
    __first: *mut *mut TopLevelLiveRange,
    __last: *mut *mut TopLevelLiveRange,
    __value: *const *mut TopLevelLiveRange,
    p4: __identity,
) -> *mut *mut TopLevelLiveRange {
    let mut proj = rt::room!(__identity);
    __find_generic_1ee7(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_BasicBlock_ptr_8c8f(
    __first: *mut *mut BasicBlock,
    __last: *mut *mut BasicBlock,
    __value: *const *mut BasicBlock,
    p4: __identity,
) -> *mut *mut BasicBlock {
    let mut proj = rt::room!(__identity);
    __find_generic_50fb(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_Node_ptr_Node_ptr___identity_0(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __value: *const *mut Node,
    p4: __identity,
) -> *mut *mut Node {
    let mut proj = rt::room!(__identity);
    __find_generic_Node_ptr_ptr_3df7(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_Sampler_ptr_ee35(
    __first: *mut *mut Sampler,
    __last: *mut *mut Sampler,
    __value: *const *mut Sampler,
    p4: __identity,
) -> *mut *mut Sampler {
    let mut proj = rt::room!(__identity);
    __find_generic_Sampler_ptr_ptr_fa7e(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_f942(
    __first: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __last: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __value: *const *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    p4: __identity,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    let mut proj = rt::room!(__identity);
    __find_generic_271c(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_fn_fn___identity_0(
    __first: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    __last: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    __value: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    p4: __identity,
) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    let mut proj = rt::room!(__identity);
    __find_generic_fn_ptr_fn_ptr_fn___identity(__first, __last, __value, &raw mut proj)
}

// __bit_iterator implementation
#[inline]
pub unsafe fn __find_bool_0___bitset_2_128_1(
    mut __first: __bit_iterator___bitset_2_128_1,
    mut __n: usize,
) -> __bit_iterator___bitset_2_128_1 {
    let bits_per_word: i32 = 64;
    // do first partial word
    if __first.__ctz_ != 0 {
        let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_) as usize;
        let dn: usize = clz_f.min(__n);
        let m = __middle_mask_usize(clz_f.wrapping_sub(dn) as u32, __first.__ctz_);
        let b: usize = __invert_if_1_usize(*__first.__seg_) & m;
        if b != 0 {
            return __bit_iterator___bitset_2_128_1::new(__first.__seg_, __countr_zero_usize(b) as u32);
        }
        if __n == dn {
            return __first.op_add(__n as isize);
        }
        __n = __n.wrapping_sub(dn);
        __first.__seg_ = __first.__seg_.add(1);
    }
    // do middle whole words
    while __n >= bits_per_word as usize {
        let b_2 = __invert_if_1_usize(*__first.__seg_);
        if b_2 != 0 {
            return __bit_iterator___bitset_2_128_1::new(__first.__seg_, __countr_zero_usize(b_2) as u32);
        }
        __first.__seg_ = __first.__seg_.add(1);
        __n = __n.wrapping_sub(bits_per_word as usize);
    }
    // do last partial word
    if __n > 0 {
        let m_2 = __trailing_mask_usize((bits_per_word as usize).wrapping_sub(__n) as u32);
        let b_3: usize = __invert_if_1_usize(*__first.__seg_) & m_2;
        if b_3 != 0 {
            return __bit_iterator___bitset_2_128_1::new(__first.__seg_, __countr_zero_usize(b_3) as u32);
        }
    }
    __bit_iterator___bitset_2_128_1::new(__first.__seg_, __n as u32)
}

#[inline]
pub unsafe fn __find_bool_1___bitset_2_128_1(
    mut __first: __bit_iterator___bitset_2_128_1,
    mut __n: usize,
) -> __bit_iterator___bitset_2_128_1 {
    let bits_per_word: i32 = 64;
    // do first partial word
    if __first.__ctz_ != 0 {
        let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_) as usize;
        let dn: usize = clz_f.min(__n);
        let m = __middle_mask_usize(clz_f.wrapping_sub(dn) as u32, __first.__ctz_);
        let b: usize = __invert_if_0_usize(*__first.__seg_) & m;
        if b != 0 {
            return __bit_iterator___bitset_2_128_1::new(__first.__seg_, __countr_zero_usize(b) as u32);
        }
        if __n == dn {
            return __first.op_add(__n as isize);
        }
        __n = __n.wrapping_sub(dn);
        __first.__seg_ = __first.__seg_.add(1);
    }
    // do middle whole words
    while __n >= bits_per_word as usize {
        let b_2 = __invert_if_0_usize(*__first.__seg_);
        if b_2 != 0 {
            return __bit_iterator___bitset_2_128_1::new(__first.__seg_, __countr_zero_usize(b_2) as u32);
        }
        __first.__seg_ = __first.__seg_.add(1);
        __n = __n.wrapping_sub(bits_per_word as usize);
    }
    // do last partial word
    if __n > 0 {
        let m_2 = __trailing_mask_usize((bits_per_word as usize).wrapping_sub(__n) as u32);
        let b_3: usize = __invert_if_0_usize(*__first.__seg_) & m_2;
        if b_3 != 0 {
            return __bit_iterator___bitset_2_128_1::new(__first.__seg_, __countr_zero_usize(b_3) as u32);
        }
    }
    __bit_iterator___bitset_2_128_1::new(__first.__seg_, __n as u32)
}

#[inline]
pub unsafe fn __find___bitset_2_128_1_bb42(
    __first: __bit_iterator___bitset_2_128_1,
    __last: __bit_iterator___bitset_2_128_1,
    __value: bool,
    p4: __identity,
) -> __bit_iterator___bitset_2_128_1 {
    if __value {
        return __find_bool_1___bitset_2_128_1(
            __first,
            op_sub___bit_iterator___bitset_2_128_1_ref(__last, __first) as usize,
        );
    }
    __find_bool_0___bitset_2_128_1(__first, op_sub___bit_iterator___bitset_2_128_1_ref(__last, __first) as usize)
}

// public API
#[inline]
pub unsafe fn find_const_i8_ptr_i8(__first: *const i8, __last: *const i8, __value: i8) -> *const i8 {
    let proj = rt::room!(__identity);
    __rewrap_iter_const_i8_ptr_0f4a(
        __first,
        __find_const_i8_i8___identity_0(
            __unwrap_iter_const_i8_ptr_cc25(__first),
            __unwrap_iter_const_i8_ptr_cc25(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_const_u8_ptr_i8(__first: *const u8, __last: *const u8, __value: *const i8) -> *const u8 {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_const_u8_ptr_6cd8(
        __first,
        __find_const_u8_ptr_f393(
            __unwrap_iter_const_u8_ptr_e654(__first),
            __unwrap_iter_const_u8_ptr_e654(__last),
            __value,
            &raw mut proj,
        ),
    )
}

#[inline]
pub unsafe fn find_const_u16_ptr_i8(__first: *const u16, __last: *const u16, __value: *const i8) -> *const u16 {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_const_u16_ptr_2679(
        __first,
        __find_const_u16_ptr_9bfd(
            __unwrap_iter_const_u16_ptr_97a7(__first),
            __unwrap_iter_const_u16_ptr_97a7(__last),
            __value,
            &raw mut proj,
        ),
    )
}

#[inline]
pub unsafe fn find_0163(
    __first: *const SpeculationMode,
    __last: *const SpeculationMode,
    __value: SpeculationMode,
) -> *const SpeculationMode {
    let proj = rt::room!(__identity);
    __rewrap_iter_00bf(__first, __find_c91b(__unwrap_iter_9688(__first), __unwrap_iter_9688(__last), __value, proj))
}

#[inline]
pub unsafe fn find_const_MapRef_ptr_MapRef(
    __first: *const MapRef,
    __last: *const MapRef,
    __value: *const MapRef,
) -> *const MapRef {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_const_MapRef_ptr_fa12(
        __first,
        __find_const_MapRef_ptr_bcb0(
            __unwrap_iter_const_MapRef_ptr_1a59(__first),
            __unwrap_iter_const_MapRef_ptr_1a59(__last),
            __value,
            &raw mut proj,
        ),
    )
}

#[inline]
pub unsafe fn find_const_OpIndex_ptr_OpIndex(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __value: *const OpIndex,
) -> *const OpIndex {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_c627(
        __first,
        __find_5d99(__unwrap_iter_f0ad(__first), __unwrap_iter_f0ad(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_c8a0(
    __first: *const *const BasicBlock,
    __last: *const *const BasicBlock,
    __value: *const *const BasicBlock,
) -> *const *const BasicBlock {
    let proj = rt::room!(__identity);
    __rewrap_iter_4f6d(__first, __find_3022(__unwrap_iter_8357(__first), __unwrap_iter_8357(__last), __value, proj))
}

#[inline]
pub unsafe fn find_8dbb(
    __first: __bit_iterator___bitset_2_128_1,
    __last: __bit_iterator___bitset_2_128_1,
    __value: bool,
) -> __bit_iterator___bitset_2_128_1 {
    let proj = rt::room!(__identity);
    __rewrap_iter_f497(
        __first,
        __find___bitset_2_128_1_bb42(__unwrap_iter_bf9a(__first), __unwrap_iter_bf9a(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_const_i8_ptr_i8(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __value: i8,
) -> __wrap_iter_const_i8_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_63df(
        __first,
        __find_const_i8_i8___identity_0(__unwrap_iter_110d(__first), __unwrap_iter_110d(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_c203(
    __first: __wrap_iter_const_HeapObjectHeader_ptr_ptr,
    __last: __wrap_iter_const_HeapObjectHeader_ptr_ptr,
    __value: *const *const HeapObjectHeader,
) -> __wrap_iter_const_HeapObjectHeader_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_fcc9(__first, __find_0bd7(__unwrap_iter_033c(__first), __unwrap_iter_033c(__last), __value, proj))
}

#[inline]
pub unsafe fn find_2839(
    __first: __wrap_iter_const_usize_ptr,
    __last: __wrap_iter_const_usize_ptr,
    __value: usize,
) -> __wrap_iter_const_usize_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_da8c(
        __first,
        __find_const_usize_usize___identity_0(__unwrap_iter_f54a(__first), __unwrap_iter_f54a(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_b11f(
    __first: __wrap_iter_const_ExternalPointerTag_ptr,
    __last: __wrap_iter_const_ExternalPointerTag_ptr,
    __value: *const ExternalPointerTag,
) -> __wrap_iter_const_ExternalPointerTag_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_9c8d(__first, __find_db3a(__unwrap_iter_c3f3(__first), __unwrap_iter_c3f3(__last), __value, proj))
}

#[inline]
pub unsafe fn __Cr_find___wrap_iter_const_Kind_ptr_Kind___wrap_iter_const_Kind_ptr___wrap_iter_const_Ki_15089(
    __first: __Cr___wrap_iter_const_Kind_ptr_15281,
    __last: __Cr___wrap_iter_const_Kind_ptr_15281,
    __value: Simd128BinopOp_Kind,
) -> __Cr___wrap_iter_const_Kind_ptr_15281 {
    let proj = rt::room!(__identity);
    __rewrap_iter_dbfd(
        __first,
        __Cr___find_const_Kind_Kind___identity_0_Kind_ptr_Kind_ptr_Kind_ref___identity_ref_123_1a34c(
            __unwrap_iter_3b1e(__first),
            __unwrap_iter_3b1e(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn __Cr_find___wrap_iter_const_Kind_ptr_Kind___wrap_iter_const_Kind_ptr___wrap_iter_const_Ki_347b5(
    __first: __Cr___wrap_iter_const_Kind_ptr_d300a,
    __last: __Cr___wrap_iter_const_Kind_ptr_d300a,
    __value: Simd128UnaryOp_Kind,
) -> __Cr___wrap_iter_const_Kind_ptr_d300a {
    let proj = rt::room!(__identity);
    __rewrap_iter_83f4(
        __first,
        __Cr___find_const_Kind_Kind___identity_0_Kind_ptr_Kind_ptr_Kind_ref___identity_ref_123_67746(
            __unwrap_iter_ea0d(__first),
            __unwrap_iter_ea0d(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_cf8d(
    __first: __wrap_iter_const_BasePage_ptr_ptr,
    __last: __wrap_iter_const_BasePage_ptr_ptr,
    __value: *const *mut BasePage,
) -> __wrap_iter_const_BasePage_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_5147(__first, __find_a016(__unwrap_iter_9fc9(__first), __unwrap_iter_9fc9(__last), __value, proj))
}

#[inline]
pub unsafe fn find_5d42(
    __first: __wrap_iter_HeapBase_ptr_ptr,
    __last: __wrap_iter_HeapBase_ptr_ptr,
    __value: *const *mut HeapBase,
) -> __wrap_iter_HeapBase_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_ce3e(
        __first,
        __find_HeapBase_ptr_5de9(__unwrap_iter_813d(__first), __unwrap_iter_813d(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_82da(
    __first: __wrap_iter_MoveListener_ptr_ptr,
    __last: __wrap_iter_MoveListener_ptr_ptr,
    __value: *const *mut MoveListener,
) -> __wrap_iter_MoveListener_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_432a(
        __first,
        __find_MoveListener_ptr_90aa(__unwrap_iter_4c8a(__first), __unwrap_iter_4c8a(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_dca0(
    __first: __wrap_iter_AllocationObserver_ptr_ptr,
    __last: __wrap_iter_AllocationObserver_ptr_ptr,
    __value: *const *mut StatsCollector_AllocationObserver,
) -> __wrap_iter_AllocationObserver_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_28bc(__first, __find_c6ea(__unwrap_iter_90f6(__first), __unwrap_iter_90f6(__last), __value, proj))
}

#[inline]
pub unsafe fn find_effb(
    __first: __wrap_iter_AllocationObserver_ptr_ptr,
    __last: __wrap_iter_AllocationObserver_ptr_ptr,
    __value: *const *mut rt::c_void,
) -> __wrap_iter_AllocationObserver_ptr_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_28bc(
        __first,
        __find_219f(__unwrap_iter_90f6(__first), __unwrap_iter_90f6(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_c821(
    __first: __wrap_iter_9cd7,
    __last: __wrap_iter_9cd7,
    __value: *const *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> __wrap_iter_9cd7 {
    let proj = rt::room!(__identity);
    __rewrap_iter_293f(__first, __find_e301(__unwrap_iter_2ccb(__first), __unwrap_iter_2ccb(__last), __value, proj))
}

#[inline]
pub unsafe fn find___wrap_iter_i32_ptr_i32(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __value: i32,
) -> __wrap_iter_i32_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_f84f(
        __first,
        __find_i32_i32___identity_0(__unwrap_iter_1c2c(__first), __unwrap_iter_1c2c(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_3642(
    __first: __wrap_iter_2cb0,
    __last: __wrap_iter_2cb0,
    __value: *const pair_String16_5977,
) -> __wrap_iter_2cb0 {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_1adf(
        __first,
        __find_3b88(__unwrap_iter_d723(__first), __unwrap_iter_d723(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_4199(
    __first: __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321,
    __last: __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321,
    __value: *const __Cr_pair_fn_void_ptr_b2c61,
) -> __Cr___wrap_iter_pair_fn_void_ptr_ptr_11321 {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_8364(
        __first,
        __find_cc6a(__unwrap_iter_fc2c(__first), __unwrap_iter_fc2c(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_1437(
    __first: __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63,
    __last: __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63,
    __value: *const __Cr_pair_fn_void_ptr_77475,
) -> __Cr___wrap_iter_pair_fn_void_ptr_ptr_49f63 {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_f362(
        __first,
        __find_b88d(__unwrap_iter_440f(__first), __unwrap_iter_440f(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_1b6b(
    __first: __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86,
    __last: __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86,
    __value: *const __Cr_shared_ptr_BackingStore_908c5,
) -> __Cr___wrap_iter_shared_ptr_BackingStore_ptr_c2a86 {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_49c1(
        __first,
        __find_836d(__unwrap_iter_7494(__first), __unwrap_iter_7494(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_string_ptr_string(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __value: *const string,
) -> __wrap_iter_string_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_ed81(
        __first,
        __find_string_ptr_7fef(__unwrap_iter_5fb6(__first), __unwrap_iter_5fb6(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_usize_ptr_usize(
    __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    __value: usize,
) -> __wrap_iter_usize_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_cebf(
        __first,
        __find_usize_usize___identity_0(__unwrap_iter_06f9(__first), __unwrap_iter_06f9(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_0bf9(
    __first: __wrap_iter_dceb,
    __last: __wrap_iter_dceb,
    __value: *const *mut HeapObjectAllocationTracker,
) -> __wrap_iter_dceb {
    let proj = rt::room!(__identity);
    __rewrap_iter_02f6(__first, __find_591f(__unwrap_iter_9573(__first), __unwrap_iter_9573(__last), __value, proj))
}

#[inline]
pub unsafe fn find_6b89(
    __first: __wrap_iter_Isolate_ptr_ptr,
    __last: __wrap_iter_Isolate_ptr_ptr,
    __value: *const *mut Isolate,
) -> __wrap_iter_Isolate_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_7855(
        __first,
        __find_Isolate_ptr_d9c7(__unwrap_iter_0103(__first), __unwrap_iter_0103(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_Job_ptr_ptr_Job_ptr(
    __first: __wrap_iter_Job_ptr_ptr,
    __last: __wrap_iter_Job_ptr_ptr,
    __value: *const *mut LazyCompileDispatcher_Job,
) -> __wrap_iter_Job_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_af2f(
        __first,
        __find_Job_ptr_Job_ptr___identity_0(__unwrap_iter_90b4(__first), __unwrap_iter_90b4(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_2e97(
    __first: __wrap_iter_LogEventListener_ptr_ptr,
    __last: __wrap_iter_LogEventListener_ptr_ptr,
    __value: *const *mut LogEventListener,
) -> __wrap_iter_LogEventListener_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_d8ab(__first, __find_1484(__unwrap_iter_146b(__first), __unwrap_iter_146b(__last), __value, proj))
}

#[inline]
pub unsafe fn find_58d3(
    __first: __wrap_iter_MutablePage_ptr_ptr,
    __last: __wrap_iter_MutablePage_ptr_ptr,
    __value: *const *mut MutablePage,
) -> __wrap_iter_MutablePage_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_3a06(
        __first,
        __find_MutablePage_ptr_e776(__unwrap_iter_a013(__first), __unwrap_iter_a013(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_2fda(
    __first: __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d,
    __last: __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d,
    __value: *const *mut NormalPage,
) -> __Cr___wrap_iter_NormalPage_ptr_ptr_63c2d {
    let proj = rt::room!(__identity);
    __rewrap_iter_065c(
        __first,
        __find_NormalPage_ptr_d8f8(__unwrap_iter_ec49(__first), __unwrap_iter_ec49(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_9b78(
    __first: __wrap_iter_Zone_ptr_ptr,
    __last: __wrap_iter_Zone_ptr_ptr,
    __value: *const *mut Zone,
) -> __wrap_iter_Zone_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_3614(
        __first,
        __find_Zone_ptr_Zone_ptr___identity_0(__unwrap_iter_1d43(__first), __unwrap_iter_1d43(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_af0d(
    __first: __wrap_iter_Sampler_ptr_ptr,
    __last: __wrap_iter_Sampler_ptr_ptr,
    __value: *const *mut Sampler,
) -> __wrap_iter_Sampler_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_e057(
        __first,
        __find_Sampler_ptr_ee35(__unwrap_iter_f933(__first), __unwrap_iter_f933(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_1e5c(
    __first: __wrap_iter_String16_ptr,
    __last: __wrap_iter_String16_ptr,
    __value: *const String16,
) -> __wrap_iter_String16_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_3f5b(
        __first,
        __find_String16_ptr_56d6(__unwrap_iter_f89c(__first), __unwrap_iter_f89c(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_a5ec(
    __first: __wrap_iter_HeapSnapshotTask_ptr_ptr,
    __last: __wrap_iter_HeapSnapshotTask_ptr_ptr,
    __value: *const *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> __wrap_iter_HeapSnapshotTask_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_375f(__first, __find_f942(__unwrap_iter_2ed7(__first), __unwrap_iter_2ed7(__last), __value, proj))
}

#[inline]
pub unsafe fn find___wrap_iter_fn_ptr_fn(
    __first: __wrap_iter_fn_ptr,
    __last: __wrap_iter_fn_ptr,
    __value: *const Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) -> __wrap_iter_fn_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_3251(
        __first,
        __find_fn_fn___identity_0(__unwrap_iter_483e(__first), __unwrap_iter_483e(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_fe75(
    __first: *mut *mut GCRootsProvider,
    __last: *mut *mut GCRootsProvider,
    __value: *const *mut GCRootsProvider,
) -> *mut *mut GCRootsProvider {
    let proj = rt::room!(__identity);
    __rewrap_iter_9b9f(__first, __find_1093(__unwrap_iter_6d58(__first), __unwrap_iter_6d58(__last), __value, proj))
}

#[inline]
pub unsafe fn find_const_iterator_MapRef(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __value: *const MapRef,
) -> ZoneCompactSet_MapRef_const_iterator {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_const_iterator_9cdc(
        __first,
        __find_const_iterator_1e70(
            __unwrap_iter_const_iterator_00dc(__first),
            __unwrap_iter_const_iterator_00dc(__last),
            __value,
            &raw mut proj,
        ),
    )
}

#[inline]
pub unsafe fn find_3557(
    __first: *mut *mut GraphDecorator,
    __last: *mut *mut GraphDecorator,
    __value: *const *mut GraphDecorator,
) -> *mut *mut GraphDecorator {
    let proj = rt::room!(__identity);
    __rewrap_iter_f541(__first, __find_ee89(__unwrap_iter_959c(__first), __unwrap_iter_959c(__last), __value, proj))
}

#[inline]
pub unsafe fn find_96d7(
    __first: *mut InstructionOperand,
    __last: *mut InstructionOperand,
    __value: *const InstructionOperand,
) -> *mut InstructionOperand {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_243f(
        __first,
        __find_c1d2(__unwrap_iter_cdf1(__first), __unwrap_iter_cdf1(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_790e(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __value: *const *mut InstructionScheduler_ScheduleGraphNode,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    let proj = rt::room!(__identity);
    __rewrap_iter_c90d(__first, __find_f225(__unwrap_iter_a005(__first), __unwrap_iter_a005(__last), __value, proj))
}

#[inline]
pub unsafe fn find_1d69(
    __first: *mut *mut TopLevelLiveRange,
    __last: *mut *mut TopLevelLiveRange,
    __value: *const *mut TopLevelLiveRange,
) -> *mut *mut TopLevelLiveRange {
    let proj = rt::room!(__identity);
    __rewrap_iter_6402(__first, __find_e999(__unwrap_iter_12fd(__first), __unwrap_iter_12fd(__last), __value, proj))
}

#[inline]
pub unsafe fn find_10f1(
    __first: *mut *mut BasicBlock,
    __last: *mut *mut BasicBlock,
    __value: *const *mut BasicBlock,
) -> *mut *mut BasicBlock {
    let proj = rt::room!(__identity);
    __rewrap_iter_db7b(
        __first,
        __find_BasicBlock_ptr_8c8f(__unwrap_iter_4acb(__first), __unwrap_iter_4acb(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_Node_ptr_ptr_Node_ptr(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __value: *const *mut Node,
) -> *mut *mut Node {
    let proj = rt::room!(__identity);
    __rewrap_iter_Node_ptr_ptr_8471(
        __first,
        __find_Node_ptr_Node_ptr___identity_0(
            __unwrap_iter_Node_ptr_ptr_785f(__first),
            __unwrap_iter_Node_ptr_ptr_785f(__last),
            __value,
            proj,
        ),
    )
}
