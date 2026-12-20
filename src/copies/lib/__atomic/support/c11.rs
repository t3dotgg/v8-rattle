//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support/c11.h

use crate::include::cppgc::internal::persistent_node::PersistentNode;
use crate::include::v8_isolate::{Isolate_Priority, MemoryPressureLevel};
use crate::lib::__atomic::atomic::atomic_i32;
use crate::lib::__atomic::memory_order::memory_order;
use crate::lib::__atomic::support::c11::{
    __cxx_atomic_base_impl_bool, __cxx_atomic_base_impl_i32, __cxx_atomic_base_impl_isize, __cxx_atomic_base_impl_u32,
    __cxx_atomic_base_impl_u8, __cxx_atomic_base_impl_usize, __cxx_atomic_base_impl_void_ptr, __to_failure_order,
};
use crate::opaque::NumberRangeFormatterImpl;
use crate::src::base::enum_set::EnumSet_Flag_u16;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::thread_id::ThreadId;
use crate::src::codegen::signature::MachineSignature;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job_State;
use crate::src::copies::lib::__atomic::clear_padding::{
    __Cr___atomic_cas_with_clear_padding_i32_i32_Lambda_0_i32_ptr_i32_Lambda_ref_45_bd5b5,
    __Cr___atomic_cas_with_clear_padding_i32_i32_Lambda_0_i32_ptr_i32_Lambda_ref_45_e4efd,
    __Cr___atomic_cas_with_clear_padding_usize_usize_Lambda_0_usize_ptr_usize_Lambda_ref_45_48773,
    __Cr___atomic_cas_with_clear_padding_usize_usize_Lambda_0_usize_ptr_usize_Lambda_ref_45_97601,
    __Cr___clear_padding_if_needed_FreelistHead_0_FreelistHead_ref_33_08197,
    __Cr___clear_padding_if_needed_FreelistHead_0_FreelistHead_ref_33_4bed8,
    __Cr___clear_padding_if_needed_FreelistHead_0_FreelistHead_ref_33_5c268,
    __Cr___clear_padding_if_needed_FreelistHead_0_FreelistHead_ref_33_b218a,
    __Cr___clear_padding_if_needed_FreelistHead_0_FreelistHead_ref_33_cea97,
    __Cr___clear_padding_if_needed_Status_0_Status_ref_33_057ce,
    __Cr___clear_padding_if_needed_Status_0_Status_ref_33_13a9c, __atomic_cas_with_clear_padding_7dff,
    __atomic_cas_with_clear_padding_9326, __atomic_cas_with_clear_padding_9e4b,
    __atomic_cas_with_clear_padding_EnumSet_Flag_u16_7e10, __atomic_cas_with_clear_padding_FreelistHead_5d59,
    __atomic_cas_with_clear_padding_FreelistHead_668f, __atomic_cas_with_clear_padding_FreelistHead_6be6,
    __atomic_cas_with_clear_padding_FreelistHead_79fd, __atomic_cas_with_clear_padding_FreelistHead_fc4c,
    __atomic_cas_with_clear_padding_Hash_Hash_Lambda_0, __atomic_cas_with_clear_padding_Status_Status_Lambda_0,
    __atomic_cas_with_clear_padding_Unit_ptr_Unit_ptr_Lambda_0, __atomic_cas_with_clear_padding_V8StartupState_e9ea,
    __atomic_cas_with_clear_padding_bool_bool_Lambda_0, __atomic_cas_with_clear_padding_c501,
    __atomic_cas_with_clear_padding_ed1c, __atomic_cas_with_clear_padding_f64_f64_Lambda_0,
    __atomic_cas_with_clear_padding_isize_isize_Lambda_0, __atomic_cas_with_clear_padding_u16_u16_Lambda_0,
    __atomic_cas_with_clear_padding_u32_u32_Lambda_0, __atomic_cas_with_clear_padding_u8_u8_Lambda_0,
    __clear_padding_if_needed_BaseSpace_ptr_0, __clear_padding_if_needed_BlockVector_ptr_0,
    __clear_padding_if_needed_ConcurrentSweepingState_0, __clear_padding_if_needed_CoverageMode_0,
    __clear_padding_if_needed_Data_ptr_0, __clear_padding_if_needed_EntryStackItem_ptr_0,
    __clear_padding_if_needed_EnumSet_Flag_u16_0, __clear_padding_if_needed_Flags_0,
    __clear_padding_if_needed_GcState_0, __clear_padding_if_needed_HeapState_0,
    __clear_padding_if_needed_Isolate_ptr_0, __clear_padding_if_needed_MemoryPressureLevel_0,
    __clear_padding_if_needed_NumberRangeFormatterImpl_ptr_0, __clear_padding_if_needed_Priority_0,
    __clear_padding_if_needed_Segment_ptr_0, __clear_padding_if_needed_State_0, __clear_padding_if_needed_ThreadId_0,
    __clear_padding_if_needed_TimeTicks_0, __clear_padding_if_needed_Unit_ptr_0,
    __clear_padding_if_needed_WasmCode_ptr_0, __clear_padding_if_needed_WasmDetectedFeatures_0,
    __clear_padding_if_needed_WellKnownImport_0, __clear_padding_if_needed_atomic_i32_ptr_0,
    __clear_padding_if_needed_const_CanonicalType_ptr_0, __clear_padding_if_needed_const_MachineSignature_ptr_0,
    __clear_padding_if_needed_f64_0, __clear_padding_if_needed_u16_0, __clear_padding_if_needed_u8_0,
    __clear_padding_if_needed_u8_ptr_0, __clear_padding_if_needed_vector_MemoryRange_ptr_0,
    __clear_padding_if_needed_void_ptr_0,
};
use crate::src::copies::lib::__vector::vector::vector_MemoryRange;
use crate::src::debug::interface_types::CoverageMode;
use crate::src::execution::isolate::{Isolate, Isolate_EntryStackItem};
use crate::src::heap::array_buffer_sweeper::ArrayBufferSweeper_SweepingState_Status;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::Heap_HeapState;
use crate::src::heap::mutable_page::MutablePage_ConcurrentSweepingState;
use crate::src::init::v8::V8StartupState;
use crate::src::objects::contexts::ContextCell_State;
use crate::src::objects::descriptor_array::DescriptorArray_Flags;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension_GcState, JSArrayBufferView_Bits, JSArrayBuffer_Bits};
use crate::src::objects::map::{ExtendedMap_BitsEx, Map_Bits1, Map_Bits3};
use crate::src::objects::name::Name_Hash;
use crate::src::objects::scope_info::ScopeInfo_Flags;
use crate::src::objects::shared_function_info::SharedFunctionInfo_Flags;
use crate::src::objects::string_forwarding_table::StringForwardingTable_BlockVector;
use crate::src::objects::string_table::StringTable_Data;
use crate::src::objects::templates::FunctionTemplateInfo_Flags;
use crate::src::sandbox::segmented_table::{
    SegmentedTable_63dc_FreelistHead, SegmentedTable_6649_FreelistHead,
    SegmentedTable_JSDispatchEntry_536870912_FreelistHead, SegmentedTable_b8f1_FreelistHead,
    SegmentedTable_f810_FreelistHead,
};
use crate::src::sandbox::tagged_payload::{
    TaggedPayload_1ede, TaggedPayload_TrustedPointerTaggingScheme, TaggedPayload_c6e9,
};
use crate::src::tasks::cancelable_task::Cancelable_Status;
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalType, TypeCanonicalizer_CanonicalTypeVector_Segment};
use crate::src::wasm::module_compiler::ValidateFunctionsStreamingJobData_Unit;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::well_known_imports::WellKnownImport;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_const_u8_ptr {
    pub __a_value: *const u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_const_MachineSignature_ptr {
    pub __a_value: *const MachineSignature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_const_CanonicalType_ptr {
    pub __a_value: *const TypeCanonicalizer_CanonicalType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_const_void_ptr {
    pub __a_value: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_PersistentNode_ptr {
    pub __a_value: *mut PersistentNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_f64 {
    pub __a_value: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_f32 {
    pub __a_value: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_NumberRangeFormatterImpl_ptr {
    pub __a_value: *mut NumberRangeFormatterImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_i16 {
    pub __a_value: i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_i8 {
    pub __a_value: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_atomic_i32_ptr {
    pub __a_value: *mut atomic_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_vector_MemoryRange_ptr {
    pub __a_value: *mut vector_MemoryRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_u8_ptr {
    pub __a_value: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_usize_ptr {
    pub __a_value: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_u16 {
    pub __a_value: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_Priority {
    pub __a_value: Isolate_Priority,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_MemoryPressureLevel {
    pub __a_value: MemoryPressureLevel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_EnumSet_Flag_u16 {
    pub __a_value: EnumSet_Flag_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_ThreadId {
    pub __a_value: ThreadId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_TimeTicks {
    pub __a_value: TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_CoverageMode {
    pub __a_value: CoverageMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_V8StartupState {
    pub __a_value: V8StartupState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_GcState {
    pub __a_value: ArrayBufferExtension_GcState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_Status_8291e {
    pub __a_value: ArrayBufferSweeper_SweepingState_Status,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_BaseSpace_ptr {
    pub __a_value: *mut BaseSpace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_Status_5da60 {
    pub __a_value: Cancelable_Status,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_State_de82c {
    pub __a_value: ContextCell_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_Flags_28ac2 {
    pub __a_value: DescriptorArray_Flags,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_BitsEx {
    pub __a_value: ExtendedMap_BitsEx,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_Flags_16b94 {
    pub __a_value: FunctionTemplateInfo_Flags,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_HeapState {
    pub __a_value: Heap_HeapState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_Isolate_ptr {
    pub __a_value: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_EntryStackItem_ptr {
    pub __a_value: *mut Isolate_EntryStackItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_Bits_0a4d8 {
    pub __a_value: JSArrayBuffer_Bits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_Bits_0e157 {
    pub __a_value: JSArrayBufferView_Bits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_State_45199 {
    pub __a_value: LazyCompileDispatcher_Job_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_Bits1 {
    pub __a_value: Map_Bits1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_Bits3 {
    pub __a_value: Map_Bits3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_ConcurrentSweepingState {
    pub __a_value: MutablePage_ConcurrentSweepingState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_Hash {
    pub __a_value: Name_Hash,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_Flags_63e64 {
    pub __a_value: ScopeInfo_Flags,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_FreelistHead_a9651 {
    pub __a_value: SegmentedTable_f810_FreelistHead,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_FreelistHead_cd901 {
    pub __a_value: SegmentedTable_63dc_FreelistHead,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_FreelistHead_f6780 {
    pub __a_value: SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_FreelistHead_779b7 {
    pub __a_value: SegmentedTable_6649_FreelistHead,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_FreelistHead_3358f {
    pub __a_value: SegmentedTable_b8f1_FreelistHead,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_Flags_71a13 {
    pub __a_value: SharedFunctionInfo_Flags,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_BlockVector_ptr {
    pub __a_value: *mut StringForwardingTable_BlockVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_Data_ptr {
    pub __a_value: *mut StringTable_Data,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_7a3c {
    pub __a_value: TaggedPayload_1ede,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_fae3 {
    pub __a_value: TaggedPayload_c6e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_1c13 {
    pub __a_value: TaggedPayload_TrustedPointerTaggingScheme,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_Segment_ptr {
    pub __a_value: *mut TypeCanonicalizer_CanonicalTypeVector_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_Unit_ptr {
    pub __a_value: *mut ValidateFunctionsStreamingJobData_Unit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_WasmCode_ptr {
    pub __a_value: *mut WasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_WasmDetectedFeatures {
    pub __a_value: WasmDetectedFeatures,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_WellKnownImport {
    pub __a_value: WellKnownImport,
}

impl __cxx_atomic_base_impl_const_MachineSignature_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *const MachineSignature) -> Self {
        Self { __a_value: *__clear_padding_if_needed_const_MachineSignature_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_const_CanonicalType_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *const TypeCanonicalizer_CanonicalType) -> Self {
        Self { __a_value: *__clear_padding_if_needed_const_CanonicalType_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_f64 {
    #[inline]
    pub unsafe fn new(mut __value: f64) -> Self {
        Self { __a_value: *__clear_padding_if_needed_f64_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_NumberRangeFormatterImpl_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut NumberRangeFormatterImpl) -> Self {
        Self { __a_value: *__clear_padding_if_needed_NumberRangeFormatterImpl_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_atomic_i32_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut atomic_i32) -> Self {
        Self { __a_value: *__clear_padding_if_needed_atomic_i32_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_vector_MemoryRange_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut vector_MemoryRange) -> Self {
        Self { __a_value: *__clear_padding_if_needed_vector_MemoryRange_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_u8_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut u8) -> Self {
        Self { __a_value: *__clear_padding_if_needed_u8_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_u8 {
    #[inline]
    pub unsafe fn new(mut __value: u8) -> Self { Self { __a_value: *__clear_padding_if_needed_u8_0(&raw mut __value) } }
}

impl __cxx_atomic_base_impl_u16 {
    #[inline]
    pub unsafe fn new(mut __value: u16) -> Self {
        Self { __a_value: *__clear_padding_if_needed_u16_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_Priority {
    #[inline]
    pub unsafe fn new(mut __value: Isolate_Priority) -> Self {
        Self { __a_value: *__clear_padding_if_needed_Priority_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_MemoryPressureLevel {
    #[inline]
    pub unsafe fn new(mut __value: MemoryPressureLevel) -> Self {
        Self { __a_value: *__clear_padding_if_needed_MemoryPressureLevel_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_EnumSet_Flag_u16 {
    #[inline]
    pub unsafe fn new(mut __value: EnumSet_Flag_u16) -> Self {
        Self { __a_value: *__clear_padding_if_needed_EnumSet_Flag_u16_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_ThreadId {
    #[inline]
    pub unsafe fn new(mut __value: ThreadId) -> Self {
        Self { __a_value: *__clear_padding_if_needed_ThreadId_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_TimeTicks {
    #[inline]
    pub unsafe fn new(mut __value: TimeTicks) -> Self {
        Self { __a_value: *__clear_padding_if_needed_TimeTicks_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_CoverageMode {
    #[inline]
    pub unsafe fn new(mut __value: CoverageMode) -> Self {
        Self { __a_value: *__clear_padding_if_needed_CoverageMode_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_GcState {
    #[inline]
    pub unsafe fn new(mut __value: ArrayBufferExtension_GcState) -> Self {
        Self { __a_value: *__clear_padding_if_needed_GcState_0(&raw mut __value) }
    }
}

impl __Cr___cxx_atomic_base_impl_Status_8291e {
    #[inline]
    pub unsafe fn new(mut __value: ArrayBufferSweeper_SweepingState_Status) -> Self {
        Self { __a_value: *__Cr___clear_padding_if_needed_Status_0_Status_ref_33_13a9c(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_BaseSpace_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut BaseSpace) -> Self {
        Self { __a_value: *__clear_padding_if_needed_BaseSpace_ptr_0(&raw mut __value) }
    }
}

impl __Cr___cxx_atomic_base_impl_Status_5da60 {
    #[inline]
    pub unsafe fn new(mut __value: Cancelable_Status) -> Self {
        Self { __a_value: *__Cr___clear_padding_if_needed_Status_0_Status_ref_33_057ce(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_HeapState {
    #[inline]
    pub unsafe fn new(mut __value: Heap_HeapState) -> Self {
        Self { __a_value: *__clear_padding_if_needed_HeapState_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_Isolate_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut Isolate) -> Self {
        Self { __a_value: *__clear_padding_if_needed_Isolate_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_EntryStackItem_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut Isolate_EntryStackItem) -> Self {
        Self { __a_value: *__clear_padding_if_needed_EntryStackItem_ptr_0(&raw mut __value) }
    }
}

impl __Cr___cxx_atomic_base_impl_State_45199 {
    #[inline]
    pub unsafe fn new(mut __value: LazyCompileDispatcher_Job_State) -> Self {
        Self { __a_value: *__clear_padding_if_needed_State_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_ConcurrentSweepingState {
    #[inline]
    pub unsafe fn new(mut __value: MutablePage_ConcurrentSweepingState) -> Self {
        Self { __a_value: *__clear_padding_if_needed_ConcurrentSweepingState_0(&raw mut __value) }
    }
}

impl __Cr___cxx_atomic_base_impl_FreelistHead_a9651 {
    #[inline]
    pub unsafe fn new(mut __value: SegmentedTable_f810_FreelistHead) -> Self {
        Self { __a_value: *__Cr___clear_padding_if_needed_FreelistHead_0_FreelistHead_ref_33_08197(&raw mut __value) }
    }
}

impl __Cr___cxx_atomic_base_impl_FreelistHead_cd901 {
    #[inline]
    pub unsafe fn new(mut __value: SegmentedTable_63dc_FreelistHead) -> Self {
        Self { __a_value: *__Cr___clear_padding_if_needed_FreelistHead_0_FreelistHead_ref_33_4bed8(&raw mut __value) }
    }
}

impl __Cr___cxx_atomic_base_impl_FreelistHead_f6780 {
    #[inline]
    pub unsafe fn new(mut __value: SegmentedTable_JSDispatchEntry_536870912_FreelistHead) -> Self {
        Self { __a_value: *__Cr___clear_padding_if_needed_FreelistHead_0_FreelistHead_ref_33_5c268(&raw mut __value) }
    }
}

impl __Cr___cxx_atomic_base_impl_FreelistHead_779b7 {
    #[inline]
    pub unsafe fn new(mut __value: SegmentedTable_6649_FreelistHead) -> Self {
        Self { __a_value: *__Cr___clear_padding_if_needed_FreelistHead_0_FreelistHead_ref_33_cea97(&raw mut __value) }
    }
}

impl __Cr___cxx_atomic_base_impl_FreelistHead_3358f {
    #[inline]
    pub unsafe fn new(mut __value: SegmentedTable_b8f1_FreelistHead) -> Self {
        Self { __a_value: *__Cr___clear_padding_if_needed_FreelistHead_0_FreelistHead_ref_33_b218a(&raw mut __value) }
    }
}

impl __Cr___cxx_atomic_base_impl_Flags_71a13 {
    #[inline]
    pub unsafe fn new(mut __value: SharedFunctionInfo_Flags) -> Self {
        Self { __a_value: *__clear_padding_if_needed_Flags_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_BlockVector_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut StringForwardingTable_BlockVector) -> Self {
        Self { __a_value: *__clear_padding_if_needed_BlockVector_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_Data_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut StringTable_Data) -> Self {
        Self { __a_value: *__clear_padding_if_needed_Data_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_Segment_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut TypeCanonicalizer_CanonicalTypeVector_Segment) -> Self {
        Self { __a_value: *__clear_padding_if_needed_Segment_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_Unit_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut ValidateFunctionsStreamingJobData_Unit) -> Self {
        Self { __a_value: *__clear_padding_if_needed_Unit_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_WasmCode_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut WasmCode) -> Self {
        Self { __a_value: *__clear_padding_if_needed_WasmCode_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_WasmDetectedFeatures {
    #[inline]
    pub unsafe fn new(mut __value: WasmDetectedFeatures) -> Self {
        Self { __a_value: *__clear_padding_if_needed_WasmDetectedFeatures_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_WellKnownImport {
    #[inline]
    pub unsafe fn new(mut __value: WellKnownImport) -> Self {
        Self { __a_value: *__clear_padding_if_needed_WellKnownImport_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_void_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut rt::c_void) -> Self {
        Self { __a_value: *__clear_padding_if_needed_void_ptr_0(&raw mut __value) }
    }
}

pub unsafe fn __cxx_atomic_store_const_u8_ptr(
    __a: *mut __cxx_atomic_base_impl_const_u8_ptr,
    __val: *const u8,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_const_MachineSignature_ptr(
    __a: *mut __cxx_atomic_base_impl_const_MachineSignature_ptr,
    __val: *const MachineSignature,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_const_CanonicalType_ptr(
    __a: *mut __cxx_atomic_base_impl_const_CanonicalType_ptr,
    __val: *const TypeCanonicalizer_CanonicalType,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_PersistentNode_ptr(
    __a: *mut __cxx_atomic_base_impl_PersistentNode_ptr,
    __val: *mut PersistentNode,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_f64(__a: *mut __cxx_atomic_base_impl_f64, __val: f64, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_f32(__a: *mut __cxx_atomic_base_impl_f32, __val: f32, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_isize(__a: *mut __cxx_atomic_base_impl_isize, __val: isize, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_i16(__a: *mut __cxx_atomic_base_impl_i16, __val: i16, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_i8(__a: *mut __cxx_atomic_base_impl_i8, __val: i8, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_atomic_i32_ptr(
    __a: *mut __cxx_atomic_base_impl_atomic_i32_ptr,
    __val: *mut atomic_i32,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_vector_MemoryRange_ptr(
    __a: *mut __cxx_atomic_base_impl_vector_MemoryRange_ptr,
    __val: *mut vector_MemoryRange,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_u8_ptr(
    __a: *mut __cxx_atomic_base_impl_u8_ptr,
    __val: *mut u8,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_u32(__a: *mut __cxx_atomic_base_impl_u32, __val: u32, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_usize_ptr(
    __a: *mut __cxx_atomic_base_impl_usize_ptr,
    __val: *mut usize,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_u16(__a: *mut __cxx_atomic_base_impl_u16, __val: u16, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_Priority(
    __a: *mut __cxx_atomic_base_impl_Priority,
    __val: Isolate_Priority,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_MemoryPressureLevel(
    __a: *mut __cxx_atomic_base_impl_MemoryPressureLevel,
    __val: MemoryPressureLevel,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_EnumSet_Flag_u16(
    __a: *mut __cxx_atomic_base_impl_EnumSet_Flag_u16,
    __val: EnumSet_Flag_u16,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_ThreadId(
    __a: *mut __cxx_atomic_base_impl_ThreadId,
    __val: ThreadId,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_TimeTicks(
    __a: *mut __cxx_atomic_base_impl_TimeTicks,
    __val: TimeTicks,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_CoverageMode(
    __a: *mut __cxx_atomic_base_impl_CoverageMode,
    __val: CoverageMode,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_Status(
    __a: *mut __Cr___cxx_atomic_base_impl_Status_8291e,
    __val: ArrayBufferSweeper_SweepingState_Status,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_BaseSpace_ptr(
    __a: *mut __cxx_atomic_base_impl_BaseSpace_ptr,
    __val: *mut BaseSpace,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_State___cxx_atomic_base_impl_State_ptr_State_memory_o_ed5f7(
    __a: *mut __Cr___cxx_atomic_base_impl_State_de82c,
    __val: ContextCell_State,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_Flags___cxx_atomic_base_impl_Flags_ptr_Flags_memory_o_3d5aa(
    __a: *mut __Cr___cxx_atomic_base_impl_Flags_28ac2,
    __val: DescriptorArray_Flags,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_BitsEx(
    __a: *mut __cxx_atomic_base_impl_BitsEx,
    __val: ExtendedMap_BitsEx,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_Flags___cxx_atomic_base_impl_Flags_ptr_Flags_memory_o_8dd07(
    __a: *mut __Cr___cxx_atomic_base_impl_Flags_16b94,
    __val: FunctionTemplateInfo_Flags,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_HeapState(
    __a: *mut __cxx_atomic_base_impl_HeapState,
    __val: Heap_HeapState,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_Isolate_ptr(
    __a: *mut __cxx_atomic_base_impl_Isolate_ptr,
    __val: *mut Isolate,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_EntryStackItem_ptr(
    __a: *mut __cxx_atomic_base_impl_EntryStackItem_ptr,
    __val: *mut Isolate_EntryStackItem,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_Bits___cxx_atomic_base_impl_Bits_ptr_Bits_memory_ord_5c75c(
    __a: *mut __Cr___cxx_atomic_base_impl_Bits_0a4d8,
    __val: JSArrayBuffer_Bits,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_Bits___cxx_atomic_base_impl_Bits_ptr_Bits_memory_ord_6dda2(
    __a: *mut __Cr___cxx_atomic_base_impl_Bits_0e157,
    __val: JSArrayBufferView_Bits,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_State___cxx_atomic_base_impl_State_ptr_State_memory_o_42ac1(
    __a: *mut __Cr___cxx_atomic_base_impl_State_45199,
    __val: LazyCompileDispatcher_Job_State,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_Bits1(
    __a: *mut __cxx_atomic_base_impl_Bits1,
    __val: Map_Bits1,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_Bits3(
    __a: *mut __cxx_atomic_base_impl_Bits3,
    __val: Map_Bits3,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_ConcurrentSweepingState(
    __a: *mut __cxx_atomic_base_impl_ConcurrentSweepingState,
    __val: MutablePage_ConcurrentSweepingState,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_Hash(__a: *mut __cxx_atomic_base_impl_Hash, __val: Name_Hash, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_Flags___cxx_atomic_base_impl_Flags_ptr_Flags_memory_o_9cdf3(
    __a: *mut __Cr___cxx_atomic_base_impl_Flags_63e64,
    __val: ScopeInfo_Flags,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_ea65d(
    __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_a9651,
    __val: SegmentedTable_f810_FreelistHead,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_ab016(
    __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
    __val: SegmentedTable_63dc_FreelistHead,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_af071(
    __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_f6780,
    __val: SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_e3b92(
    __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
    __val: SegmentedTable_6649_FreelistHead,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_200ee(
    __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_3358f,
    __val: SegmentedTable_b8f1_FreelistHead,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_Flags___cxx_atomic_base_impl_Flags_ptr_Flags_memory_o_55857(
    __a: *mut __Cr___cxx_atomic_base_impl_Flags_71a13,
    __val: SharedFunctionInfo_Flags,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_BlockVector_ptr(
    __a: *mut __cxx_atomic_base_impl_BlockVector_ptr,
    __val: *mut StringForwardingTable_BlockVector,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_Data_ptr(
    __a: *mut __cxx_atomic_base_impl_Data_ptr,
    __val: *mut StringTable_Data,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_8546(
    __a: *mut __cxx_atomic_base_impl_7a3c,
    __val: TaggedPayload_1ede,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_dfea(
    __a: *mut __cxx_atomic_base_impl_fae3,
    __val: TaggedPayload_c6e9,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_4fc5(
    __a: *mut __cxx_atomic_base_impl_1c13,
    __val: TaggedPayload_TrustedPointerTaggingScheme,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_Segment_ptr(
    __a: *mut __cxx_atomic_base_impl_Segment_ptr,
    __val: *mut TypeCanonicalizer_CanonicalTypeVector_Segment,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_Unit_ptr(
    __a: *mut __cxx_atomic_base_impl_Unit_ptr,
    __val: *mut ValidateFunctionsStreamingJobData_Unit,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_WasmCode_ptr(
    __a: *mut __cxx_atomic_base_impl_WasmCode_ptr,
    __val: *mut WasmCode,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_WellKnownImport(
    __a: *mut __cxx_atomic_base_impl_WellKnownImport,
    __val: WellKnownImport,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_void_ptr(
    __a: *mut __cxx_atomic_base_impl_void_ptr,
    __val: *mut rt::c_void,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_load_const_u8_ptr(
    __a: *const __cxx_atomic_base_impl_const_u8_ptr,
    __order: memory_order,
) -> *const u8 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_const_MachineSignature_ptr(
    __a: *const __cxx_atomic_base_impl_const_MachineSignature_ptr,
    __order: memory_order,
) -> *const MachineSignature {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_const_CanonicalType_ptr(
    __a: *const __cxx_atomic_base_impl_const_CanonicalType_ptr,
    __order: memory_order,
) -> *const TypeCanonicalizer_CanonicalType {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_const_void_ptr(
    __a: *const __cxx_atomic_base_impl_const_void_ptr,
    __order: memory_order,
) -> *const rt::c_void {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_f64(__a: *const __cxx_atomic_base_impl_f64, __order: memory_order) -> f64 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_f32(__a: *const __cxx_atomic_base_impl_f32, __order: memory_order) -> f32 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_isize(__a: *const __cxx_atomic_base_impl_isize, __order: memory_order) -> isize {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_i16(__a: *const __cxx_atomic_base_impl_i16, __order: memory_order) -> i16 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_i8(__a: *const __cxx_atomic_base_impl_i8, __order: memory_order) -> i8 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_atomic_i32_ptr(
    __a: *const __cxx_atomic_base_impl_atomic_i32_ptr,
    __order: memory_order,
) -> *mut atomic_i32 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_vector_MemoryRange_ptr(
    __a: *const __cxx_atomic_base_impl_vector_MemoryRange_ptr,
    __order: memory_order,
) -> *mut vector_MemoryRange {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_u8_ptr(__a: *const __cxx_atomic_base_impl_u8_ptr, __order: memory_order) -> *mut u8 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_usize_ptr(
    __a: *const __cxx_atomic_base_impl_usize_ptr,
    __order: memory_order,
) -> *mut usize {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_u16(__a: *const __cxx_atomic_base_impl_u16, __order: memory_order) -> u16 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_Priority(
    __a: *const __cxx_atomic_base_impl_Priority,
    __order: memory_order,
) -> Isolate_Priority {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_MemoryPressureLevel(
    __a: *const __cxx_atomic_base_impl_MemoryPressureLevel,
    __order: memory_order,
) -> MemoryPressureLevel {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_EnumSet_Flag_u16(
    __a: *const __cxx_atomic_base_impl_EnumSet_Flag_u16,
    __order: memory_order,
) -> EnumSet_Flag_u16 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_ThreadId(
    __a: *const __cxx_atomic_base_impl_ThreadId,
    __order: memory_order,
) -> ThreadId {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_TimeTicks(
    __a: *const __cxx_atomic_base_impl_TimeTicks,
    __order: memory_order,
) -> TimeTicks {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_CoverageMode(
    __a: *const __cxx_atomic_base_impl_CoverageMode,
    __order: memory_order,
) -> CoverageMode {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_V8StartupState(
    __a: *const __cxx_atomic_base_impl_V8StartupState,
    __order: memory_order,
) -> V8StartupState {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_GcState(
    __a: *const __cxx_atomic_base_impl_GcState,
    __order: memory_order,
) -> ArrayBufferExtension_GcState {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_Status(
    __a: *const __Cr___cxx_atomic_base_impl_Status_8291e,
    __order: memory_order,
) -> ArrayBufferSweeper_SweepingState_Status {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_BaseSpace_ptr(
    __a: *const __cxx_atomic_base_impl_BaseSpace_ptr,
    __order: memory_order,
) -> *mut BaseSpace {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_State___cxx_atomic_base_impl_State_ptr_memory_order_8_21f40(
    __a: *const __Cr___cxx_atomic_base_impl_State_de82c,
    __order: memory_order,
) -> ContextCell_State {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_Flags___cxx_atomic_base_impl_Flags_ptr_memory_order_8_cdb98(
    __a: *const __Cr___cxx_atomic_base_impl_Flags_28ac2,
    __order: memory_order,
) -> DescriptorArray_Flags {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_BitsEx(
    __a: *const __cxx_atomic_base_impl_BitsEx,
    __order: memory_order,
) -> ExtendedMap_BitsEx {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_Flags___cxx_atomic_base_impl_Flags_ptr_memory_order_8_8a82c(
    __a: *const __Cr___cxx_atomic_base_impl_Flags_16b94,
    __order: memory_order,
) -> FunctionTemplateInfo_Flags {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_HeapState(
    __a: *const __cxx_atomic_base_impl_HeapState,
    __order: memory_order,
) -> Heap_HeapState {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_Isolate_ptr(
    __a: *const __cxx_atomic_base_impl_Isolate_ptr,
    __order: memory_order,
) -> *mut Isolate {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_EntryStackItem_ptr(
    __a: *const __cxx_atomic_base_impl_EntryStackItem_ptr,
    __order: memory_order,
) -> *mut Isolate_EntryStackItem {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_Bits___cxx_atomic_base_impl_Bits_ptr_memory_order_89_9de5e(
    __a: *const __Cr___cxx_atomic_base_impl_Bits_0a4d8,
    __order: memory_order,
) -> JSArrayBuffer_Bits {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_Bits___cxx_atomic_base_impl_Bits_ptr_memory_order_89_1d076(
    __a: *const __Cr___cxx_atomic_base_impl_Bits_0e157,
    __order: memory_order,
) -> JSArrayBufferView_Bits {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_State___cxx_atomic_base_impl_State_ptr_memory_order_8_e7a17(
    __a: *const __Cr___cxx_atomic_base_impl_State_45199,
    __order: memory_order,
) -> LazyCompileDispatcher_Job_State {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_Bits1(__a: *const __cxx_atomic_base_impl_Bits1, __order: memory_order) -> Map_Bits1 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_Bits3(__a: *const __cxx_atomic_base_impl_Bits3, __order: memory_order) -> Map_Bits3 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_ConcurrentSweepingState(
    __a: *const __cxx_atomic_base_impl_ConcurrentSweepingState,
    __order: memory_order,
) -> MutablePage_ConcurrentSweepingState {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_Hash(__a: *const __cxx_atomic_base_impl_Hash, __order: memory_order) -> Name_Hash {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_Flags___cxx_atomic_base_impl_Flags_ptr_memory_order_8_2eb73(
    __a: *const __Cr___cxx_atomic_base_impl_Flags_63e64,
    __order: memory_order,
) -> ScopeInfo_Flags {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__4c789(
    __a: *const __Cr___cxx_atomic_base_impl_FreelistHead_a9651,
    __order: memory_order,
) -> SegmentedTable_f810_FreelistHead {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__47835(
    __a: *const __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
    __order: memory_order,
) -> SegmentedTable_63dc_FreelistHead {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__e08e1(
    __a: *const __Cr___cxx_atomic_base_impl_FreelistHead_f6780,
    __order: memory_order,
) -> SegmentedTable_JSDispatchEntry_536870912_FreelistHead {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__57704(
    __a: *const __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
    __order: memory_order,
) -> SegmentedTable_6649_FreelistHead {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__f76fa(
    __a: *const __Cr___cxx_atomic_base_impl_FreelistHead_3358f,
    __order: memory_order,
) -> SegmentedTable_b8f1_FreelistHead {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_Flags___cxx_atomic_base_impl_Flags_ptr_memory_order_8_f6ddc(
    __a: *const __Cr___cxx_atomic_base_impl_Flags_71a13,
    __order: memory_order,
) -> SharedFunctionInfo_Flags {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_BlockVector_ptr(
    __a: *const __cxx_atomic_base_impl_BlockVector_ptr,
    __order: memory_order,
) -> *mut StringForwardingTable_BlockVector {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_Data_ptr(
    __a: *const __cxx_atomic_base_impl_Data_ptr,
    __order: memory_order,
) -> *mut StringTable_Data {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_b21a(
    __a: *const __cxx_atomic_base_impl_7a3c,
    __order: memory_order,
) -> TaggedPayload_1ede {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_4472(
    __a: *const __cxx_atomic_base_impl_fae3,
    __order: memory_order,
) -> TaggedPayload_c6e9 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_b7cc(
    __a: *const __cxx_atomic_base_impl_1c13,
    __order: memory_order,
) -> TaggedPayload_TrustedPointerTaggingScheme {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_Segment_ptr(
    __a: *const __cxx_atomic_base_impl_Segment_ptr,
    __order: memory_order,
) -> *mut TypeCanonicalizer_CanonicalTypeVector_Segment {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_Unit_ptr(
    __a: *const __cxx_atomic_base_impl_Unit_ptr,
    __order: memory_order,
) -> *mut ValidateFunctionsStreamingJobData_Unit {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_WasmCode_ptr(
    __a: *const __cxx_atomic_base_impl_WasmCode_ptr,
    __order: memory_order,
) -> *mut WasmCode {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_WasmDetectedFeatures(
    __a: *const __cxx_atomic_base_impl_WasmDetectedFeatures,
    __order: memory_order,
) -> WasmDetectedFeatures {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_WellKnownImport(
    __a: *const __cxx_atomic_base_impl_WellKnownImport,
    __order: memory_order,
) -> WellKnownImport {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_void_ptr(
    __a: *const __cxx_atomic_base_impl_void_ptr,
    __order: memory_order,
) -> *mut rt::c_void {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_exchange_bool(
    __a: *mut __cxx_atomic_base_impl_bool,
    __value: bool,
    __order: memory_order,
) -> bool {
    rt::atomic_exchange(&raw mut (*__a).__a_value, __value, __order as i32)
}

pub unsafe fn __cxx_atomic_exchange_isize(
    __a: *mut __cxx_atomic_base_impl_isize,
    __value: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_exchange(&raw mut (*__a).__a_value, __value, __order as i32)
}

pub unsafe fn __cxx_atomic_exchange_usize(
    __a: *mut __cxx_atomic_base_impl_usize,
    __value: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_exchange(&raw mut (*__a).__a_value, __value, __order as i32)
}

pub unsafe fn __cxx_atomic_exchange_MemoryPressureLevel(
    __a: *mut __cxx_atomic_base_impl_MemoryPressureLevel,
    __value: MemoryPressureLevel,
    __order: memory_order,
) -> MemoryPressureLevel {
    rt::atomic_exchange(&raw mut (*__a).__a_value, __value, __order as i32)
}

pub unsafe fn __cxx_atomic_exchange_GcState(
    __a: *mut __cxx_atomic_base_impl_GcState,
    __value: ArrayBufferExtension_GcState,
    __order: memory_order,
) -> ArrayBufferExtension_GcState {
    rt::atomic_exchange(&raw mut (*__a).__a_value, __value, __order as i32)
}

pub unsafe fn __cxx_atomic_compare_exchange_strong_bool(
    __a: *mut __cxx_atomic_base_impl_bool,
    __expected: *mut bool,
    __value: bool,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_bool_bool_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_bool_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_strong_i32(
    __a: *mut __cxx_atomic_base_impl_i32,
    __expected: *mut i32,
    __value: i32,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __Cr___atomic_cas_with_clear_padding_i32_i32_Lambda_0_i32_ptr_i32_Lambda_ref_45_e4efd(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_i32_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_strong_usize(
    __a: *mut __cxx_atomic_base_impl_usize,
    __expected: *mut usize,
    __value: usize,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __Cr___atomic_cas_with_clear_padding_usize_usize_Lambda_0_usize_ptr_usize_Lambda_ref_45_48773(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_usize_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_strong_u16(
    __a: *mut __cxx_atomic_base_impl_u16,
    __expected: *mut u16,
    __value: u16,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_u16_u16_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_u16_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_strong_V8StartupState(
    __a: *mut __cxx_atomic_base_impl_V8StartupState,
    __expected: *mut V8StartupState,
    __value: V8StartupState,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_V8StartupState_e9ea(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_V8StartupState_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_strong_Status(
    __a: *mut __Cr___cxx_atomic_base_impl_Status_5da60,
    __expected: *mut Cancelable_Status,
    __value: Cancelable_Status,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_Status_Status_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_Status_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_strong_Hash(
    __a: *mut __cxx_atomic_base_impl_Hash,
    __expected: *mut Name_Hash,
    __value: Name_Hash,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_Hash_Hash_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_Hash_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_7bbd4(
    __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_a9651,
    __expected: *mut SegmentedTable_f810_FreelistHead,
    __value: SegmentedTable_f810_FreelistHead,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_FreelistHead_fc4c(
        __expected,
        __value,
        &mut __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_1ae26 { __a, __success, __failure },
    )
}

pub unsafe fn __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_72554(
    __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
    __expected: *mut SegmentedTable_63dc_FreelistHead,
    __value: SegmentedTable_63dc_FreelistHead,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_FreelistHead_5d59(
        __expected,
        __value,
        &mut __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_0ffb8 { __a, __success, __failure },
    )
}

pub unsafe fn __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_f8af6(
    __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_f6780,
    __expected: *mut SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
    __value: SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_FreelistHead_668f(
        __expected,
        __value,
        &mut __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_c5952 { __a, __success, __failure },
    )
}

pub unsafe fn __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_61a54(
    __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
    __expected: *mut SegmentedTable_6649_FreelistHead,
    __value: SegmentedTable_6649_FreelistHead,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_FreelistHead_6be6(
        __expected,
        __value,
        &mut __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_18d03 { __a, __success, __failure },
    )
}

pub unsafe fn __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_18ed3(
    __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_3358f,
    __expected: *mut SegmentedTable_b8f1_FreelistHead,
    __value: SegmentedTable_b8f1_FreelistHead,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_FreelistHead_79fd(
        __expected,
        __value,
        &mut __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_3b2d5 { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_strong_215e(
    __a: *mut __cxx_atomic_base_impl_fae3,
    __expected: *mut TaggedPayload_c6e9,
    __value: TaggedPayload_c6e9,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_ed1c(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_215e_Lambda { __a, __success, __failure },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_c5952 {
    pub __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_f6780,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_V8StartupState_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_V8StartupState,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_usize_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_usize,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_i32_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_i32,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_18d03 {
    pub __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_u16_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_u16,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_215e_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_fae3,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_Hash_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_Hash,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_0ffb8 {
    pub __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_1ae26 {
    pub __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_a9651,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_3b2d5 {
    pub __a: *mut __Cr___cxx_atomic_base_impl_FreelistHead_3358f,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_bool_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_bool,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_Status_Lambda {
    pub __a: *mut __Cr___cxx_atomic_base_impl_Status_5da60,
    pub __success: memory_order,
    pub __failure: memory_order,
}

impl __cxx_atomic_compare_exchange_strong_bool_Lambda {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut bool, __value_maybe_padding_cleared: bool) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_strong_i32_Lambda {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut i32, __value_maybe_padding_cleared: i32) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_strong_usize_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut usize,
        __value_maybe_padding_cleared: usize,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_strong_u16_Lambda {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut u16, __value_maybe_padding_cleared: u16) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_strong_V8StartupState_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut V8StartupState,
        __value_maybe_padding_cleared: V8StartupState,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_strong_Status_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut Cancelable_Status,
        __value_maybe_padding_cleared: Cancelable_Status,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_strong_Hash_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut Name_Hash,
        __value_maybe_padding_cleared: Name_Hash,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_1ae26 {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut SegmentedTable_f810_FreelistHead,
        __value_maybe_padding_cleared: SegmentedTable_f810_FreelistHead,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_0ffb8 {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut SegmentedTable_63dc_FreelistHead,
        __value_maybe_padding_cleared: SegmentedTable_63dc_FreelistHead,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_c5952 {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
        __value_maybe_padding_cleared: SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_18d03 {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut SegmentedTable_6649_FreelistHead,
        __value_maybe_padding_cleared: SegmentedTable_6649_FreelistHead,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_3b2d5 {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut SegmentedTable_b8f1_FreelistHead,
        __value_maybe_padding_cleared: SegmentedTable_b8f1_FreelistHead,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_strong_215e_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut TaggedPayload_c6e9,
        __value_maybe_padding_cleared: TaggedPayload_c6e9,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_f64(
    __a: *mut __cxx_atomic_base_impl_f64,
    __expected: *mut f64,
    __value: f64,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_f64_f64_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_f64_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_i32(
    __a: *mut __cxx_atomic_base_impl_i32,
    __expected: *mut i32,
    __value: i32,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __Cr___atomic_cas_with_clear_padding_i32_i32_Lambda_0_i32_ptr_i32_Lambda_ref_45_bd5b5(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_i32_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_isize(
    __a: *mut __cxx_atomic_base_impl_isize,
    __expected: *mut isize,
    __value: isize,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_isize_isize_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_isize_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_u8(
    __a: *mut __cxx_atomic_base_impl_u8,
    __expected: *mut u8,
    __value: u8,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_u8_u8_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_u8_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_u32(
    __a: *mut __cxx_atomic_base_impl_u32,
    __expected: *mut u32,
    __value: u32,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_u32_u32_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_u32_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_usize(
    __a: *mut __cxx_atomic_base_impl_usize,
    __expected: *mut usize,
    __value: usize,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __Cr___atomic_cas_with_clear_padding_usize_usize_Lambda_0_usize_ptr_usize_Lambda_ref_45_97601(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_usize_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_EnumSet_Flag_u16(
    __a: *mut __cxx_atomic_base_impl_EnumSet_Flag_u16,
    __expected: *mut EnumSet_Flag_u16,
    __value: EnumSet_Flag_u16,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_EnumSet_Flag_u16_7e10(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_EnumSet_Flag_u16_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_1ffd(
    __a: *mut __cxx_atomic_base_impl_7a3c,
    __expected: *mut TaggedPayload_1ede,
    __value: TaggedPayload_1ede,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_9326(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_1ffd_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_f94f(
    __a: *mut __cxx_atomic_base_impl_fae3,
    __expected: *mut TaggedPayload_c6e9,
    __value: TaggedPayload_c6e9,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_c501(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_f94f_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_6856(
    __a: *mut __cxx_atomic_base_impl_1c13,
    __expected: *mut TaggedPayload_TrustedPointerTaggingScheme,
    __value: TaggedPayload_TrustedPointerTaggingScheme,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_7dff(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_6856_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_Unit_ptr(
    __a: *mut __cxx_atomic_base_impl_Unit_ptr,
    __expected: *mut *mut ValidateFunctionsStreamingJobData_Unit,
    __value: *mut ValidateFunctionsStreamingJobData_Unit,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_Unit_ptr_Unit_ptr_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_Unit_ptr_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_WasmDetectedFeatures(
    __a: *mut __cxx_atomic_base_impl_WasmDetectedFeatures,
    __expected: *mut WasmDetectedFeatures,
    __value: WasmDetectedFeatures,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_9e4b(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_WasmDetectedFeatures_Lambda { __a, __success, __failure },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_isize_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_isize,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_usize_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_usize,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_i32_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_i32,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_f94f_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_fae3,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_1ffd_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_7a3c,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_EnumSet_Flag_u16_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_EnumSet_Flag_u16,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_Unit_ptr_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_Unit_ptr,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_6856_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_1c13,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_WasmDetectedFeatures_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_WasmDetectedFeatures,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_u32_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_u32,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_f64_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_f64,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_u8_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_u8,
    pub __success: memory_order,
    pub __failure: memory_order,
}

impl __cxx_atomic_compare_exchange_weak_f64_Lambda {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut f64, __value_maybe_padding_cleared: f64) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_weak_i32_Lambda {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut i32, __value_maybe_padding_cleared: i32) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_weak_isize_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut isize,
        __value_maybe_padding_cleared: isize,
    ) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_weak_u8_Lambda {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut u8, __value_maybe_padding_cleared: u8) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_weak_u32_Lambda {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut u32, __value_maybe_padding_cleared: u32) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_weak_usize_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut usize,
        __value_maybe_padding_cleared: usize,
    ) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_weak_EnumSet_Flag_u16_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut EnumSet_Flag_u16,
        __value_maybe_padding_cleared: EnumSet_Flag_u16,
    ) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_weak_1ffd_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut TaggedPayload_1ede,
        __value_maybe_padding_cleared: TaggedPayload_1ede,
    ) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_weak_f94f_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut TaggedPayload_c6e9,
        __value_maybe_padding_cleared: TaggedPayload_c6e9,
    ) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_weak_6856_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut TaggedPayload_TrustedPointerTaggingScheme,
        __value_maybe_padding_cleared: TaggedPayload_TrustedPointerTaggingScheme,
    ) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_weak_Unit_ptr_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut *mut ValidateFunctionsStreamingJobData_Unit,
        __value_maybe_padding_cleared: *mut ValidateFunctionsStreamingJobData_Unit,
    ) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_weak_WasmDetectedFeatures_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut WasmDetectedFeatures,
        __value_maybe_padding_cleared: WasmDetectedFeatures,
    ) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

pub unsafe fn __cxx_atomic_fetch_add_isize(
    __a: *mut __cxx_atomic_base_impl_isize,
    __delta: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_add(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_add_u32(
    __a: *mut __cxx_atomic_base_impl_u32,
    __delta: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_add(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_isize(
    __a: *mut __cxx_atomic_base_impl_isize,
    __delta: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_sub(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_u32(
    __a: *mut __cxx_atomic_base_impl_u32,
    __delta: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_sub(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_isize(
    __a: *mut __cxx_atomic_base_impl_isize,
    __pattern: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_and(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_u8(
    __a: *mut __cxx_atomic_base_impl_u8,
    __pattern: u8,
    __order: memory_order,
) -> u8 {
    rt::atomic_fetch_and(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_u32(
    __a: *mut __cxx_atomic_base_impl_u32,
    __pattern: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_and(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_isize(
    __a: *mut __cxx_atomic_base_impl_isize,
    __pattern: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_or(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_u8(
    __a: *mut __cxx_atomic_base_impl_u8,
    __pattern: u8,
    __order: memory_order,
) -> u8 {
    rt::atomic_fetch_or(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_u32(
    __a: *mut __cxx_atomic_base_impl_u32,
    __pattern: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_or(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_xor_isize(
    __a: *mut __cxx_atomic_base_impl_isize,
    __pattern: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_xor(&raw mut (*__a).__a_value, __pattern, __order as i32)
}
