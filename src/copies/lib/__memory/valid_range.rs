//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/valid_range.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::__algorithm::comp::__less;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_i8_ptr};
use crate::lib::__memory::pointer_traits::__to_address_usize;
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_908c5;
use crate::lib::string::string;
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::register_allocator::{SpillRange, TopLevelLiveRange, UseInterval, UsePosition};
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::turbofan_graph::GraphDecorator;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{EffectHandler, SwitchOp_Case};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_CallbackData_ptr_855c7, __Cr___wrap_iter_CallbackData_ptr_f6f0e, __wrap_iter_2ed5,
    __wrap_iter_AllocationObserverCounter_ptr, __wrap_iter_BasePage_ptr_ptr, __wrap_iter_Cluster_ptr_ptr,
    __wrap_iter_LargePage_ptr_ptr, __wrap_iter_PooledPage_ptr, __wrap_iter_PooledVirtualMemory_ptr,
    __wrap_iter_SweepingState_ptr, __wrap_iter_WeakScriptHandle_ptr, __wrap_iter_a013,
    __wrap_iter_const_ContextWorklistPair_ptr, __wrap_iter_const_Entry_ptr_ptr, __wrap_iter_const_WasmMemory_ptr,
    __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_eba5, __wrap_iter_f32_ptr, __wrap_iter_f64_ptr,
    __wrap_iter_u8_ptr, __wrap_iter_unique_ptr_CpuProfile_ptr, __wrap_iter_unique_ptr_HeapSnapshot_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_bc232, __Cr___to_address_CatchCase_CatchCase_ptr_141_159ae,
    __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7b589, __Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc,
    __Cr___to_address___wrap_iter_CallbackData_ptr_0___wrap_iter_CallbackData_ptr_ref_170_3b8a7,
    __Cr___to_address___wrap_iter_CallbackData_ptr_0___wrap_iter_CallbackData_ptr_ref_170_47c2e,
    __Cr___to_address_const_BasicBlock_ptr_BasicBlock_ptr_ptr_141_90f6f,
    __Cr___to_address_const_HeapObjectHeader_ptr_HeapObjectHeader_ptr_ptr_141_8316c,
    __Cr___to_address_const_u16_u16_ptr_141_9444a, __Cr___to_address_const_u16_u16_ptr_141_a1ae0,
    __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8,
    __Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382,
    __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_53bfd, __to_address_0186,
    __to_address_0892, __to_address_1337, __to_address_33bb, __to_address_34b7, __to_address_3615, __to_address_3895,
    __to_address_51cf, __to_address_6a1a, __to_address_6ddd, __to_address_AllocationObserver_ptr, __to_address_Case,
    __to_address_EffectHandler, __to_address_GCRootsProvider_ptr, __to_address_GraphDecorator_ptr,
    __to_address_HeapBase_ptr, __to_address_HeapObjectAllocationTracker_ptr, __to_address_HeapSnapshotTask_ptr,
    __to_address_InstructionOperand, __to_address_Isolate_ptr, __to_address_Job_ptr, __to_address_LogEventListener_ptr,
    __to_address_MaglevLoopPeelInfo, __to_address_MapRef, __to_address_MoveListener_ptr, __to_address_MutablePage_ptr,
    __to_address_RpoNumber, __to_address_Sampler_ptr, __to_address_ScheduleGraphNode_ptr, __to_address_SpillRange_ptr,
    __to_address_String16, __to_address_TopLevelLiveRange_ptr, __to_address_UseInterval, __to_address_UsePosition_ptr,
    __to_address_ValueNode_ptr, __to_address_Zone_ptr, __to_address___wrap_iter_BasePage_ptr_ptr_0,
    __to_address___wrap_iter_Cluster_ptr_ptr_0, __to_address___wrap_iter_LargePage_ptr_ptr_0,
    __to_address___wrap_iter_PooledPage_ptr_0, __to_address___wrap_iter_SweepingState_ptr_0,
    __to_address___wrap_iter_const_string_ptr_0, __to_address___wrap_iter_const_u32_ptr_0,
    __to_address___wrap_iter_const_u8_ptr_0, __to_address___wrap_iter_f32_ptr_0, __to_address___wrap_iter_f64_ptr_0,
    __to_address___wrap_iter_i8_ptr_0, __to_address___wrap_iter_u8_ptr_0, __to_address_a628, __to_address_bcc0,
    __to_address_const_BasePage_ptr, __to_address_const_ExternalPointerTag, __to_address_const_MapRef,
    __to_address_const_OpIndex, __to_address_const_UsePosition_ptr, __to_address_const_ValueType,
    __to_address_const_WasmDataSegment, __to_address_const_bool, __to_address_const_string, __to_address_const_u8,
    __to_address_const_usize, __to_address_db0e, __to_address_fn, __to_address_pair_InstanceType_MapRef,
    __to_address_string, __to_address_u32,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61, pair_InstanceType_MapRef, pair_String16_5977,
};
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
use crate::src::maglev::maglev_graph::MaglevLoopPeelInfo;
use crate::src::maglev::maglev_ir::{Node, ValueNode};
use crate::src::wasm::function_body_decoder_impl::CatchCase;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module_builder::WasmModuleBuilder_WasmDataSegment;
use crate::src::zone::zone::Zone;

// This function attempts to detect invalid ranges as defined above. Specifically, it checks bullet (2). This also means
// that it doesn't return whether a range is actually valid, but only whether a range is definitely not valid.
// The checks may be extended in the future.
#[inline]
pub unsafe fn __is_valid_range_u16(__first: *const u16, __last: *const u16) -> bool {
    !rt::zeroed!(__less).call_const_u16_ptr_const_u16_ptr(__last, __first)
}

#[inline]
pub unsafe fn __is_valid_range_i8(__first: *const i8, __last: *const i8) -> bool {
    !rt::zeroed!(__less).__Cr_call_const_i8_ptr_const_i8_ptr_i8_ptr_ref_i8_ptr_ref_const_42_d23cf(__last, __first)
}

#[inline]
pub unsafe fn __is_valid_range_u8(__first: *const u8, __last: *const u8) -> bool {
    !rt::zeroed!(__less).call_const_u8_ptr_const_u8_ptr(__last, __first)
}

// This function allows the compiler to assume that [__first, __last) is a valid range as defined above.
//
// In practice, we only add explicit assumptions for bullets (1) and (3). These assumptions allow (currently only
// clang-based compilers) to auto-vectorize algorithms that contain early returns.
#[inline]
pub unsafe fn __assume_valid_range_bool_ptr_ref_bool_ptr_ref(__first: *mut *const bool, __last: *mut *const bool) {
    std::convert::identity(__to_address_const_bool(*__first));
    std::convert::identity(__to_address_const_bool(*__last));
}

#[inline]
pub unsafe fn __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_c11cd(
    __first: *mut *const u16,
    __last: *mut *const u16,
) {
    std::convert::identity(__Cr___to_address_const_u16_u16_ptr_141_9444a(*__first));
    std::convert::identity(__Cr___to_address_const_u16_u16_ptr_141_9444a(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_a88e(
    __first: *mut *const *const HeapObjectHeader,
    __last: *mut *const *const HeapObjectHeader,
) {
    std::convert::identity(__Cr___to_address_const_HeapObjectHeader_ptr_HeapObjectHeader_ptr_ptr_141_8316c(*__first));
    std::convert::identity(__Cr___to_address_const_HeapObjectHeader_ptr_HeapObjectHeader_ptr_ptr_141_8316c(*__last));
}

#[inline]
pub unsafe fn __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_406c9(
    __first: *mut *const string,
    __last: *mut *const string,
) {
    std::convert::identity(__to_address_const_string(*__first));
    std::convert::identity(__to_address_const_string(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_u8_ptr_ref_u8_ptr_ref(__first: *mut *const u8, __last: *mut *const u8) {
    std::convert::identity(__to_address_const_u8(*__first));
    std::convert::identity(__to_address_const_u8(*__last));
}

#[inline]
pub unsafe fn __Cr___assume_valid_range_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_56_031ef(
    __first: *mut *const usize,
    __last: *mut *const usize,
) {
    std::convert::identity(__to_address_const_usize(*__first));
    std::convert::identity(__to_address_const_usize(*__last));
}

#[inline]
pub unsafe fn __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
    __first: *mut *const u16,
    __last: *mut *const u16,
) {
    std::convert::identity(__Cr___to_address_const_u16_u16_ptr_141_a1ae0(*__first));
    std::convert::identity(__Cr___to_address_const_u16_u16_ptr_141_a1ae0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_c46c(
    __first: *mut *const ExternalPointerTag,
    __last: *mut *const ExternalPointerTag,
) {
    std::convert::identity(__to_address_const_ExternalPointerTag(*__first));
    std::convert::identity(__to_address_const_ExternalPointerTag(*__last));
}

#[inline]
pub unsafe fn __Cr___assume_valid_range_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_56_d2df1(
    __first: *mut *const MapRef,
    __last: *mut *const MapRef,
) {
    std::convert::identity(__to_address_const_MapRef(*__first));
    std::convert::identity(__to_address_const_MapRef(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(
    __first: *mut *const OpIndex,
    __last: *mut *const OpIndex,
) {
    std::convert::identity(__to_address_const_OpIndex(*__first));
    std::convert::identity(__to_address_const_OpIndex(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_89cd(__first: *mut *const *const BasicBlock, __last: *mut *const *const BasicBlock) {
    std::convert::identity(__Cr___to_address_const_BasicBlock_ptr_BasicBlock_ptr_ptr_141_90f6f(*__first));
    std::convert::identity(__Cr___to_address_const_BasicBlock_ptr_BasicBlock_ptr_ptr_141_90f6f(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_ca39(__first: *mut *const ValueType, __last: *mut *const ValueType) {
    std::convert::identity(__to_address_const_ValueType(*__first));
    std::convert::identity(__to_address_const_ValueType(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_ff69(
    __first: *mut *const WasmModuleBuilder_WasmDataSegment,
    __last: *mut *const WasmModuleBuilder_WasmDataSegment,
) {
    std::convert::identity(__to_address_const_WasmDataSegment(*__first));
    std::convert::identity(__to_address_const_WasmDataSegment(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_6e69(__first: *mut *const *mut BasePage, __last: *mut *const *mut BasePage) {
    std::convert::identity(__to_address_const_BasePage_ptr(*__first));
    std::convert::identity(__to_address_const_BasePage_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_0bbd(__first: *mut *mut *mut HeapBase, __last: *mut *mut *mut HeapBase) {
    std::convert::identity(__to_address_HeapBase_ptr(*__first));
    std::convert::identity(__to_address_HeapBase_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_6eb4(__first: *mut *mut *mut MoveListener, __last: *mut *mut *mut MoveListener) {
    std::convert::identity(__to_address_MoveListener_ptr(*__first));
    std::convert::identity(__to_address_MoveListener_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_f498(
    __first: *mut *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut *mut StatsCollector_AllocationObserver,
) {
    std::convert::identity(__to_address_AllocationObserver_ptr(*__first));
    std::convert::identity(__to_address_AllocationObserver_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_633f(
    __first: *mut *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __last: *mut *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) {
    std::convert::identity(__to_address_0892(*__first));
    std::convert::identity(__to_address_0892(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_ea9e(__first: *mut __wrap_iter_i8_ptr, __last: *mut __wrap_iter_i8_ptr) {
    std::convert::identity(__to_address___wrap_iter_i8_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_i8_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_5d03(
    __first: *mut __wrap_iter_const_string_ptr,
    __last: *mut __wrap_iter_const_string_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_const_string_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_const_string_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_63ea(__first: *mut __wrap_iter_const_u8_ptr, __last: *mut __wrap_iter_const_u8_ptr) {
    std::convert::identity(__to_address___wrap_iter_const_u8_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_const_u8_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_70ce(
    __first: *mut __wrap_iter_const_u32_ptr,
    __last: *mut __wrap_iter_const_u32_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_const_u32_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_const_u32_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_38bf(
    __first: *mut __wrap_iter_const_ContextWorklistPair_ptr,
    __last: *mut __wrap_iter_const_ContextWorklistPair_ptr,
) {
    std::convert::identity(__to_address_34b7(*__first));
    std::convert::identity(__to_address_34b7(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_a8dc(
    __first: *mut __wrap_iter_const_WasmMemory_ptr,
    __last: *mut __wrap_iter_const_WasmMemory_ptr,
) {
    std::convert::identity(__to_address_db0e(*__first));
    std::convert::identity(__to_address_db0e(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_cb29(
    __first: *mut __wrap_iter_SweepingState_ptr,
    __last: *mut __wrap_iter_SweepingState_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_SweepingState_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_SweepingState_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_f09e(
    __first: *mut __wrap_iter_BasePage_ptr_ptr,
    __last: *mut __wrap_iter_BasePage_ptr_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_BasePage_ptr_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_BasePage_ptr_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_ecc8(__first: *mut __wrap_iter_eba5, __last: *mut __wrap_iter_eba5) {
    std::convert::identity(__to_address_6ddd(*__first));
    std::convert::identity(__to_address_6ddd(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_edeb(
    __first: *mut __wrap_iter_const_Entry_ptr_ptr,
    __last: *mut __wrap_iter_const_Entry_ptr_ptr,
) {
    std::convert::identity(__to_address_bcc0(*__first));
    std::convert::identity(__to_address_bcc0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_7020(__first: *mut __wrap_iter_f64_ptr, __last: *mut __wrap_iter_f64_ptr) {
    std::convert::identity(__to_address___wrap_iter_f64_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_f64_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_d403(__first: *mut __wrap_iter_f32_ptr, __last: *mut __wrap_iter_f32_ptr) {
    std::convert::identity(__to_address___wrap_iter_f32_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_f32_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_9c70(__first: *mut __wrap_iter_2ed5, __last: *mut __wrap_iter_2ed5) {
    std::convert::identity(__to_address_0186(*__first));
    std::convert::identity(__to_address_0186(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_26b8(
    __first: *mut __wrap_iter_unique_ptr_CpuProfile_ptr,
    __last: *mut __wrap_iter_unique_ptr_CpuProfile_ptr,
) {
    std::convert::identity(__to_address_33bb(*__first));
    std::convert::identity(__to_address_33bb(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_3885(
    __first: *mut __wrap_iter_unique_ptr_HeapSnapshot_ptr,
    __last: *mut __wrap_iter_unique_ptr_HeapSnapshot_ptr,
) {
    std::convert::identity(__to_address_1337(*__first));
    std::convert::identity(__to_address_1337(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_c75e(__first: *mut __wrap_iter_a013, __last: *mut __wrap_iter_a013) {
    std::convert::identity(__to_address_51cf(*__first));
    std::convert::identity(__to_address_51cf(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_a7c6(__first: *mut __wrap_iter_u8_ptr, __last: *mut __wrap_iter_u8_ptr) {
    std::convert::identity(__to_address___wrap_iter_u8_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_u8_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_10d2(
    __first: *mut __wrap_iter_AllocationObserverCounter_ptr,
    __last: *mut __wrap_iter_AllocationObserverCounter_ptr,
) {
    std::convert::identity(__to_address_a628(*__first));
    std::convert::identity(__to_address_a628(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_4234(
    __first: *mut __wrap_iter_Cluster_ptr_ptr,
    __last: *mut __wrap_iter_Cluster_ptr_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_Cluster_ptr_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_Cluster_ptr_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_cb6e(
    __first: *mut __Cr___wrap_iter_CallbackData_ptr_855c7,
    __last: *mut __Cr___wrap_iter_CallbackData_ptr_855c7,
) {
    std::convert::identity(
        __Cr___to_address___wrap_iter_CallbackData_ptr_0___wrap_iter_CallbackData_ptr_ref_170_47c2e(*__first),
    );
    std::convert::identity(
        __Cr___to_address___wrap_iter_CallbackData_ptr_0___wrap_iter_CallbackData_ptr_ref_170_47c2e(*__last),
    );
}

#[inline]
pub unsafe fn __assume_valid_range_e091(
    __first: *mut __Cr___wrap_iter_CallbackData_ptr_f6f0e,
    __last: *mut __Cr___wrap_iter_CallbackData_ptr_f6f0e,
) {
    std::convert::identity(
        __Cr___to_address___wrap_iter_CallbackData_ptr_0___wrap_iter_CallbackData_ptr_ref_170_3b8a7(*__first),
    );
    std::convert::identity(
        __Cr___to_address___wrap_iter_CallbackData_ptr_0___wrap_iter_CallbackData_ptr_ref_170_3b8a7(*__last),
    );
}

#[inline]
pub unsafe fn __assume_valid_range_c119(
    __first: *mut __wrap_iter_LargePage_ptr_ptr,
    __last: *mut __wrap_iter_LargePage_ptr_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_LargePage_ptr_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_LargePage_ptr_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_3def(
    __first: *mut __wrap_iter_PooledVirtualMemory_ptr,
    __last: *mut __wrap_iter_PooledVirtualMemory_ptr,
) {
    std::convert::identity(__to_address_6a1a(*__first));
    std::convert::identity(__to_address_6a1a(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_6548(
    __first: *mut __wrap_iter_PooledPage_ptr,
    __last: *mut __wrap_iter_PooledPage_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_PooledPage_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_PooledPage_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_ac3e(
    __first: *mut __wrap_iter_WeakScriptHandle_ptr,
    __last: *mut __wrap_iter_WeakScriptHandle_ptr,
) {
    std::convert::identity(__to_address_3895(*__first));
    std::convert::identity(__to_address_3895(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_7686(
    __first: *mut *mut pair_InstanceType_MapRef,
    __last: *mut *mut pair_InstanceType_MapRef,
) {
    std::convert::identity(__to_address_pair_InstanceType_MapRef(*__first));
    std::convert::identity(__to_address_pair_InstanceType_MapRef(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_d5f2(__first: *mut *mut pair_String16_5977, __last: *mut *mut pair_String16_5977) {
    std::convert::identity(__to_address_3615(*__first));
    std::convert::identity(__to_address_3615(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_eeca(
    __first: *mut *mut __Cr_pair_fn_void_ptr_b2c61,
    __last: *mut *mut __Cr_pair_fn_void_ptr_b2c61,
) {
    std::convert::identity(__Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8(*__first));
    std::convert::identity(__Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_12fc8(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_d676(
    __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
) {
    std::convert::identity(__Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382(*__first));
    std::convert::identity(__Cr___to_address_pair_fn_void_ptr_pair_fn_void_ptr_ptr_141_86382(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_d296(
    __first: *mut *mut __Cr_shared_ptr_BackingStore_908c5,
    __last: *mut *mut __Cr_shared_ptr_BackingStore_908c5,
) {
    std::convert::identity(__Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_53bfd(*__first));
    std::convert::identity(__Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_53bfd(*__last));
}

#[inline]
pub unsafe fn __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_146e3(
    __first: *mut *mut string,
    __last: *mut *mut string,
) {
    std::convert::identity(__to_address_string(*__first));
    std::convert::identity(__to_address_string(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_u32_ptr_ref_u32_ptr_ref(__first: *mut *mut u32, __last: *mut *mut u32) {
    std::convert::identity(__to_address_u32(*__first));
    std::convert::identity(__to_address_u32(*__last));
}

#[inline]
pub unsafe fn __Cr___assume_valid_range_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_56_d505b(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
) {
    std::convert::identity(__to_address_usize(*__first));
    std::convert::identity(__to_address_usize(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_616d(
    __first: *mut *mut *mut GCRootsProvider,
    __last: *mut *mut *mut GCRootsProvider,
) {
    std::convert::identity(__to_address_GCRootsProvider_ptr(*__first));
    std::convert::identity(__to_address_GCRootsProvider_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_3dce(
    __first: *mut *mut *mut HeapObjectAllocationTracker,
    __last: *mut *mut *mut HeapObjectAllocationTracker,
) {
    std::convert::identity(__to_address_HeapObjectAllocationTracker_ptr(*__first));
    std::convert::identity(__to_address_HeapObjectAllocationTracker_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_1531(__first: *mut *mut *mut Isolate, __last: *mut *mut *mut Isolate) {
    std::convert::identity(__to_address_Isolate_ptr(*__first));
    std::convert::identity(__to_address_Isolate_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_Job_ptr_ptr_ref_Job_ptr_ptr_ref(
    __first: *mut *mut *mut LazyCompileDispatcher_Job,
    __last: *mut *mut *mut LazyCompileDispatcher_Job,
) {
    std::convert::identity(__to_address_Job_ptr(*__first));
    std::convert::identity(__to_address_Job_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_e190(
    __first: *mut *mut *mut LogEventListener,
    __last: *mut *mut *mut LogEventListener,
) {
    std::convert::identity(__to_address_LogEventListener_ptr(*__first));
    std::convert::identity(__to_address_LogEventListener_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_af1e(__first: *mut *mut *mut MutablePage, __last: *mut *mut *mut MutablePage) {
    std::convert::identity(__to_address_MutablePage_ptr(*__first));
    std::convert::identity(__to_address_MutablePage_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_883c(__first: *mut *mut *mut NormalPage, __last: *mut *mut *mut NormalPage) {
    std::convert::identity(__Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc(*__first));
    std::convert::identity(__Cr___to_address_NormalPage_ptr_NormalPage_ptr_ptr_141_66ccc(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_Zone_ptr_ptr_ref_5257(__first: *mut *mut *mut Zone, __last: *mut *mut *mut Zone) {
    std::convert::identity(__to_address_Zone_ptr(*__first));
    std::convert::identity(__to_address_Zone_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_9847(__first: *mut *mut *mut GraphDecorator, __last: *mut *mut *mut GraphDecorator) {
    std::convert::identity(__to_address_GraphDecorator_ptr(*__first));
    std::convert::identity(__to_address_GraphDecorator_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_0ce5(__first: *mut *mut InstructionOperand, __last: *mut *mut InstructionOperand) {
    std::convert::identity(__to_address_InstructionOperand(*__first));
    std::convert::identity(__to_address_InstructionOperand(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_0ef4(
    __first: *mut *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut *mut InstructionScheduler_ScheduleGraphNode,
) {
    std::convert::identity(__to_address_ScheduleGraphNode_ptr(*__first));
    std::convert::identity(__to_address_ScheduleGraphNode_ptr(*__last));
}

#[inline]
pub unsafe fn __Cr___assume_valid_range_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_56_d2c41(
    __first: *mut *mut MapRef,
    __last: *mut *mut MapRef,
) {
    std::convert::identity(__to_address_MapRef(*__first));
    std::convert::identity(__to_address_MapRef(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_b28b(__first: *mut *mut RpoNumber, __last: *mut *mut RpoNumber) {
    std::convert::identity(__to_address_RpoNumber(*__first));
    std::convert::identity(__to_address_RpoNumber(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_dc48(__first: *mut *mut *mut SpillRange, __last: *mut *mut *mut SpillRange) {
    std::convert::identity(__to_address_SpillRange_ptr(*__first));
    std::convert::identity(__to_address_SpillRange_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_e58a(
    __first: *mut *mut *mut TopLevelLiveRange,
    __last: *mut *mut *mut TopLevelLiveRange,
) {
    std::convert::identity(__to_address_TopLevelLiveRange_ptr(*__first));
    std::convert::identity(__to_address_TopLevelLiveRange_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_95c5(__first: *mut *mut UseInterval, __last: *mut *mut UseInterval) {
    std::convert::identity(__to_address_UseInterval(*__first));
    std::convert::identity(__to_address_UseInterval(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_9957(__first: *mut *mut *mut UsePosition, __last: *mut *mut *mut UsePosition) {
    std::convert::identity(__to_address_UsePosition_ptr(*__first));
    std::convert::identity(__to_address_UsePosition_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_2860(__first: *mut *const *mut UsePosition, __last: *mut *const *mut UsePosition) {
    std::convert::identity(__to_address_const_UsePosition_ptr(*__first));
    std::convert::identity(__to_address_const_UsePosition_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_6bdf(__first: *mut *mut EffectHandler, __last: *mut *mut EffectHandler) {
    std::convert::identity(__to_address_EffectHandler(*__first));
    std::convert::identity(__to_address_EffectHandler(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_Case_ptr_ref_Case_ptr_ref(
    __first: *mut *mut SwitchOp_Case,
    __last: *mut *mut SwitchOp_Case,
) {
    std::convert::identity(__to_address_Case(*__first));
    std::convert::identity(__to_address_Case(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_3108(__first: *mut *mut *mut BasicBlock, __last: *mut *mut *mut BasicBlock) {
    std::convert::identity(__Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_bc232(*__first));
    std::convert::identity(__Cr___to_address_BasicBlock_ptr_BasicBlock_ptr_ptr_141_bc232(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_ca85(__first: *mut *mut MaglevLoopPeelInfo, __last: *mut *mut MaglevLoopPeelInfo) {
    std::convert::identity(__to_address_MaglevLoopPeelInfo(*__first));
    std::convert::identity(__to_address_MaglevLoopPeelInfo(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_Node_ptr_ptr_ref_f883(__first: *mut *mut *mut Node, __last: *mut *mut *mut Node) {
    std::convert::identity(__Cr___to_address_Node_ptr_Node_ptr_ptr_141_7b589(*__first));
    std::convert::identity(__Cr___to_address_Node_ptr_Node_ptr_ptr_141_7b589(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_d7bb(__first: *mut *mut *mut ValueNode, __last: *mut *mut *mut ValueNode) {
    std::convert::identity(__to_address_ValueNode_ptr(*__first));
    std::convert::identity(__to_address_ValueNode_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_577b(__first: *mut *mut CatchCase, __last: *mut *mut CatchCase) {
    std::convert::identity(__Cr___to_address_CatchCase_CatchCase_ptr_141_159ae(*__first));
    std::convert::identity(__Cr___to_address_CatchCase_CatchCase_ptr_141_159ae(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_f829(__first: *mut *mut *mut Sampler, __last: *mut *mut *mut Sampler) {
    std::convert::identity(__to_address_Sampler_ptr(*__first));
    std::convert::identity(__to_address_Sampler_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_String16_ptr_ref_af7f(__first: *mut *mut String16, __last: *mut *mut String16) {
    std::convert::identity(__to_address_String16(*__first));
    std::convert::identity(__to_address_String16(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_7300(
    __first: *mut *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __last: *mut *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) {
    std::convert::identity(__to_address_HeapSnapshotTask_ptr(*__first));
    std::convert::identity(__to_address_HeapSnapshotTask_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_fn_ptr_ref_fn_ptr_ref(
    __first: *mut *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    __last: *mut *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) {
    std::convert::identity(__to_address_fn(*__first));
    std::convert::identity(__to_address_fn(*__last));
}
