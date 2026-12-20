//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support.h

pub mod c11;

use crate::include::v8_isolate::{Isolate_Priority, MemoryPressureLevel};
use crate::lib::__atomic::atomic::atomic_i32;
use crate::lib::__atomic::support::{__cxx_atomic_impl_u8, __cxx_atomic_impl_void_ptr};
use crate::lib::__atomic::support::c11::{__cxx_atomic_base_impl_u8, __cxx_atomic_base_impl_void_ptr};
use crate::opaque::NumberRangeFormatterImpl;
use crate::src::base::enum_set::EnumSet_Flag_u16;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::thread_id::ThreadId;
use crate::src::codegen::signature::MachineSignature;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job_State;
use crate::src::copies::lib::__atomic::support::c11::{
    __Cr___cxx_atomic_base_impl_Bits_0a4d8, __Cr___cxx_atomic_base_impl_Bits_0e157,
    __Cr___cxx_atomic_base_impl_Flags_16b94, __Cr___cxx_atomic_base_impl_Flags_28ac2,
    __Cr___cxx_atomic_base_impl_Flags_63e64, __Cr___cxx_atomic_base_impl_Flags_71a13,
    __Cr___cxx_atomic_base_impl_FreelistHead_3358f, __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
    __Cr___cxx_atomic_base_impl_FreelistHead_a9651, __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
    __Cr___cxx_atomic_base_impl_FreelistHead_f6780, __Cr___cxx_atomic_base_impl_State_45199,
    __Cr___cxx_atomic_base_impl_State_de82c, __Cr___cxx_atomic_base_impl_Status_5da60,
    __Cr___cxx_atomic_base_impl_Status_8291e, __cxx_atomic_base_impl_1c13, __cxx_atomic_base_impl_7a3c,
    __cxx_atomic_base_impl_BaseSpace_ptr, __cxx_atomic_base_impl_Bits1, __cxx_atomic_base_impl_Bits3,
    __cxx_atomic_base_impl_BitsEx, __cxx_atomic_base_impl_BlockVector_ptr,
    __cxx_atomic_base_impl_ConcurrentSweepingState, __cxx_atomic_base_impl_CoverageMode,
    __cxx_atomic_base_impl_Data_ptr, __cxx_atomic_base_impl_EntryStackItem_ptr,
    __cxx_atomic_base_impl_EnumSet_Flag_u16, __cxx_atomic_base_impl_GcState, __cxx_atomic_base_impl_Hash,
    __cxx_atomic_base_impl_HeapState, __cxx_atomic_base_impl_Isolate_ptr, __cxx_atomic_base_impl_MemoryPressureLevel,
    __cxx_atomic_base_impl_NumberRangeFormatterImpl_ptr, __cxx_atomic_base_impl_PersistentNode_ptr,
    __cxx_atomic_base_impl_Priority, __cxx_atomic_base_impl_Segment_ptr, __cxx_atomic_base_impl_ThreadId,
    __cxx_atomic_base_impl_TimeTicks, __cxx_atomic_base_impl_Unit_ptr, __cxx_atomic_base_impl_V8StartupState,
    __cxx_atomic_base_impl_WasmCode_ptr, __cxx_atomic_base_impl_WasmDetectedFeatures,
    __cxx_atomic_base_impl_WellKnownImport, __cxx_atomic_base_impl_atomic_i32_ptr,
    __cxx_atomic_base_impl_const_CanonicalType_ptr, __cxx_atomic_base_impl_const_MachineSignature_ptr,
    __cxx_atomic_base_impl_const_u8_ptr, __cxx_atomic_base_impl_const_void_ptr, __cxx_atomic_base_impl_f32,
    __cxx_atomic_base_impl_f64, __cxx_atomic_base_impl_fae3, __cxx_atomic_base_impl_i16, __cxx_atomic_base_impl_i8,
    __cxx_atomic_base_impl_u16, __cxx_atomic_base_impl_u8_ptr, __cxx_atomic_base_impl_usize_ptr,
    __cxx_atomic_base_impl_vector_MemoryRange_ptr,
};
use crate::src::copies::lib::__vector::vector::vector_MemoryRange;
use crate::src::debug::interface_types::CoverageMode;
use crate::src::execution::isolate::{Isolate, Isolate_EntryStackItem};
use crate::src::heap::array_buffer_sweeper::ArrayBufferSweeper_SweepingState_Status;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::Heap_HeapState;
use crate::src::heap::mutable_page::MutablePage_ConcurrentSweepingState;
use crate::src::objects::js_array_buffer::ArrayBufferExtension_GcState;
use crate::src::objects::shared_function_info::SharedFunctionInfo_Flags;
use crate::src::objects::string_forwarding_table::StringForwardingTable_BlockVector;
use crate::src::objects::string_table::StringTable_Data;
use crate::src::sandbox::segmented_table::{
    SegmentedTable_63dc_FreelistHead, SegmentedTable_6649_FreelistHead,
    SegmentedTable_JSDispatchEntry_536870912_FreelistHead, SegmentedTable_b8f1_FreelistHead,
    SegmentedTable_f810_FreelistHead,
};
use crate::src::tasks::cancelable_task::Cancelable_Status;
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalType, TypeCanonicalizer_CanonicalTypeVector_Segment};
use crate::src::wasm::module_compiler::ValidateFunctionsStreamingJobData_Unit;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::well_known_imports::WellKnownImport;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_const_u8_ptr {
    pub base: __cxx_atomic_base_impl_const_u8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_const_MachineSignature_ptr {
    pub base: __cxx_atomic_base_impl_const_MachineSignature_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_const_CanonicalType_ptr {
    pub base: __cxx_atomic_base_impl_const_CanonicalType_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_const_void_ptr {
    pub base: __cxx_atomic_base_impl_const_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_PersistentNode_ptr {
    pub base: __cxx_atomic_base_impl_PersistentNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_f64 {
    pub base: __cxx_atomic_base_impl_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_f32 {
    pub base: __cxx_atomic_base_impl_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_NumberRangeFormatterImpl_ptr {
    pub base: __cxx_atomic_base_impl_NumberRangeFormatterImpl_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_i16 {
    pub base: __cxx_atomic_base_impl_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_i8 {
    pub base: __cxx_atomic_base_impl_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_atomic_i32_ptr {
    pub base: __cxx_atomic_base_impl_atomic_i32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_vector_MemoryRange_ptr {
    pub base: __cxx_atomic_base_impl_vector_MemoryRange_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_u8_ptr {
    pub base: __cxx_atomic_base_impl_u8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_usize_ptr {
    pub base: __cxx_atomic_base_impl_usize_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_u16 {
    pub base: __cxx_atomic_base_impl_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_Priority {
    pub base: __cxx_atomic_base_impl_Priority,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_MemoryPressureLevel {
    pub base: __cxx_atomic_base_impl_MemoryPressureLevel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_EnumSet_Flag_u16 {
    pub base: __cxx_atomic_base_impl_EnumSet_Flag_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_ThreadId {
    pub base: __cxx_atomic_base_impl_ThreadId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_TimeTicks {
    pub base: __cxx_atomic_base_impl_TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_CoverageMode {
    pub base: __cxx_atomic_base_impl_CoverageMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_V8StartupState {
    pub base: __cxx_atomic_base_impl_V8StartupState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_GcState {
    pub base: __cxx_atomic_base_impl_GcState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_Status_c463b {
    pub base: __Cr___cxx_atomic_base_impl_Status_8291e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_BaseSpace_ptr {
    pub base: __cxx_atomic_base_impl_BaseSpace_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_Status_fdfb0 {
    pub base: __Cr___cxx_atomic_base_impl_Status_5da60,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_State_14cde {
    pub base: __Cr___cxx_atomic_base_impl_State_de82c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_Flags_f62a7 {
    pub base: __Cr___cxx_atomic_base_impl_Flags_28ac2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_BitsEx {
    pub base: __cxx_atomic_base_impl_BitsEx,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_Flags_d3d98 {
    pub base: __Cr___cxx_atomic_base_impl_Flags_16b94,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_HeapState {
    pub base: __cxx_atomic_base_impl_HeapState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_Isolate_ptr {
    pub base: __cxx_atomic_base_impl_Isolate_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_EntryStackItem_ptr {
    pub base: __cxx_atomic_base_impl_EntryStackItem_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_Bits_7c85e {
    pub base: __Cr___cxx_atomic_base_impl_Bits_0a4d8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_Bits_379de {
    pub base: __Cr___cxx_atomic_base_impl_Bits_0e157,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_State_15fd5 {
    pub base: __Cr___cxx_atomic_base_impl_State_45199,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_Bits1 {
    pub base: __cxx_atomic_base_impl_Bits1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_Bits3 {
    pub base: __cxx_atomic_base_impl_Bits3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_ConcurrentSweepingState {
    pub base: __cxx_atomic_base_impl_ConcurrentSweepingState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_Hash {
    pub base: __cxx_atomic_base_impl_Hash,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_Flags_65e9a {
    pub base: __Cr___cxx_atomic_base_impl_Flags_63e64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_FreelistHead_56f30 {
    pub base: __Cr___cxx_atomic_base_impl_FreelistHead_a9651,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_FreelistHead_29645 {
    pub base: __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_FreelistHead_f80d0 {
    pub base: __Cr___cxx_atomic_base_impl_FreelistHead_f6780,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_FreelistHead_f56fc {
    pub base: __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_FreelistHead_77c8a {
    pub base: __Cr___cxx_atomic_base_impl_FreelistHead_3358f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_Flags_2cf3f {
    pub base: __Cr___cxx_atomic_base_impl_Flags_71a13,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_BlockVector_ptr {
    pub base: __cxx_atomic_base_impl_BlockVector_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_Data_ptr {
    pub base: __cxx_atomic_base_impl_Data_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_daa3 {
    pub base: __cxx_atomic_base_impl_7a3c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_bc46 {
    pub base: __cxx_atomic_base_impl_fae3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_78c6 {
    pub base: __cxx_atomic_base_impl_1c13,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_Segment_ptr {
    pub base: __cxx_atomic_base_impl_Segment_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_Unit_ptr {
    pub base: __cxx_atomic_base_impl_Unit_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_WasmCode_ptr {
    pub base: __cxx_atomic_base_impl_WasmCode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_WasmDetectedFeatures {
    pub base: __cxx_atomic_base_impl_WasmDetectedFeatures,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_WellKnownImport {
    pub base: __cxx_atomic_base_impl_WellKnownImport,
}

impl __cxx_atomic_impl_const_MachineSignature_ptr {
    #[inline]
    pub unsafe fn new(__value: *const MachineSignature) -> Self {
        Self { base: __cxx_atomic_base_impl_const_MachineSignature_ptr::new(__value) }
    }
}

impl __cxx_atomic_impl_const_CanonicalType_ptr {
    #[inline]
    pub unsafe fn new(__value: *const TypeCanonicalizer_CanonicalType) -> Self {
        Self { base: __cxx_atomic_base_impl_const_CanonicalType_ptr::new(__value) }
    }
}

impl __cxx_atomic_impl_f64 {
    #[inline]
    pub unsafe fn new(__value: f64) -> Self { Self { base: __cxx_atomic_base_impl_f64::new(__value) } }
}

impl __cxx_atomic_impl_NumberRangeFormatterImpl_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut NumberRangeFormatterImpl) -> Self {
        Self { base: __cxx_atomic_base_impl_NumberRangeFormatterImpl_ptr::new(__value) }
    }
}

impl __cxx_atomic_impl_atomic_i32_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut atomic_i32) -> Self {
        Self { base: __cxx_atomic_base_impl_atomic_i32_ptr::new(__value) }
    }
}

impl __cxx_atomic_impl_vector_MemoryRange_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut vector_MemoryRange) -> Self {
        Self { base: __cxx_atomic_base_impl_vector_MemoryRange_ptr::new(__value) }
    }
}

impl __cxx_atomic_impl_u8_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut u8) -> Self { Self { base: __cxx_atomic_base_impl_u8_ptr::new(__value) } }
}

impl __cxx_atomic_impl_u8 {
    #[inline]
    pub unsafe fn new(__value: u8) -> Self { Self { base: __cxx_atomic_base_impl_u8::new(__value) } }
}

impl __cxx_atomic_impl_u16 {
    #[inline]
    pub unsafe fn new(__value: u16) -> Self { Self { base: __cxx_atomic_base_impl_u16::new(__value) } }
}

impl __cxx_atomic_impl_Priority {
    #[inline]
    pub unsafe fn new(__value: Isolate_Priority) -> Self {
        Self { base: __cxx_atomic_base_impl_Priority::new(__value) }
    }
}

impl __cxx_atomic_impl_MemoryPressureLevel {
    #[inline]
    pub unsafe fn new(__value: MemoryPressureLevel) -> Self {
        Self { base: __cxx_atomic_base_impl_MemoryPressureLevel::new(__value) }
    }
}

impl __cxx_atomic_impl_EnumSet_Flag_u16 {
    #[inline]
    pub unsafe fn new(__value: EnumSet_Flag_u16) -> Self {
        Self { base: __cxx_atomic_base_impl_EnumSet_Flag_u16::new(__value) }
    }
}

impl __cxx_atomic_impl_ThreadId {
    #[inline]
    pub unsafe fn new(__value: ThreadId) -> Self { Self { base: __cxx_atomic_base_impl_ThreadId::new(__value) } }
}

impl __cxx_atomic_impl_TimeTicks {
    #[inline]
    pub unsafe fn new(__value: TimeTicks) -> Self { Self { base: __cxx_atomic_base_impl_TimeTicks::new(__value) } }
}

impl __cxx_atomic_impl_CoverageMode {
    #[inline]
    pub unsafe fn new(__value: CoverageMode) -> Self {
        Self { base: __cxx_atomic_base_impl_CoverageMode::new(__value) }
    }
}

impl __cxx_atomic_impl_GcState {
    #[inline]
    pub unsafe fn new(__value: ArrayBufferExtension_GcState) -> Self {
        Self { base: __cxx_atomic_base_impl_GcState::new(__value) }
    }
}

impl __Cr___cxx_atomic_impl_Status_c463b {
    #[inline]
    pub unsafe fn new(__value: ArrayBufferSweeper_SweepingState_Status) -> Self {
        Self { base: __Cr___cxx_atomic_base_impl_Status_8291e::new(__value) }
    }
}

impl __cxx_atomic_impl_BaseSpace_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut BaseSpace) -> Self {
        Self { base: __cxx_atomic_base_impl_BaseSpace_ptr::new(__value) }
    }
}

impl __Cr___cxx_atomic_impl_Status_fdfb0 {
    #[inline]
    pub unsafe fn new(__value: Cancelable_Status) -> Self {
        Self { base: __Cr___cxx_atomic_base_impl_Status_5da60::new(__value) }
    }
}

impl __cxx_atomic_impl_HeapState {
    #[inline]
    pub unsafe fn new(__value: Heap_HeapState) -> Self { Self { base: __cxx_atomic_base_impl_HeapState::new(__value) } }
}

impl __cxx_atomic_impl_Isolate_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut Isolate) -> Self { Self { base: __cxx_atomic_base_impl_Isolate_ptr::new(__value) } }
}

impl __cxx_atomic_impl_EntryStackItem_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut Isolate_EntryStackItem) -> Self {
        Self { base: __cxx_atomic_base_impl_EntryStackItem_ptr::new(__value) }
    }
}

impl __Cr___cxx_atomic_impl_State_15fd5 {
    #[inline]
    pub unsafe fn new(__value: LazyCompileDispatcher_Job_State) -> Self {
        Self { base: __Cr___cxx_atomic_base_impl_State_45199::new(__value) }
    }
}

impl __cxx_atomic_impl_ConcurrentSweepingState {
    #[inline]
    pub unsafe fn new(__value: MutablePage_ConcurrentSweepingState) -> Self {
        Self { base: __cxx_atomic_base_impl_ConcurrentSweepingState::new(__value) }
    }
}

impl __Cr___cxx_atomic_impl_FreelistHead_56f30 {
    #[inline]
    pub unsafe fn new(__value: SegmentedTable_f810_FreelistHead) -> Self {
        Self { base: __Cr___cxx_atomic_base_impl_FreelistHead_a9651::new(__value) }
    }
}

impl __Cr___cxx_atomic_impl_FreelistHead_29645 {
    #[inline]
    pub unsafe fn new(__value: SegmentedTable_63dc_FreelistHead) -> Self {
        Self { base: __Cr___cxx_atomic_base_impl_FreelistHead_cd901::new(__value) }
    }
}

impl __Cr___cxx_atomic_impl_FreelistHead_f80d0 {
    #[inline]
    pub unsafe fn new(__value: SegmentedTable_JSDispatchEntry_536870912_FreelistHead) -> Self {
        Self { base: __Cr___cxx_atomic_base_impl_FreelistHead_f6780::new(__value) }
    }
}

impl __Cr___cxx_atomic_impl_FreelistHead_f56fc {
    #[inline]
    pub unsafe fn new(__value: SegmentedTable_6649_FreelistHead) -> Self {
        Self { base: __Cr___cxx_atomic_base_impl_FreelistHead_779b7::new(__value) }
    }
}

impl __Cr___cxx_atomic_impl_FreelistHead_77c8a {
    #[inline]
    pub unsafe fn new(__value: SegmentedTable_b8f1_FreelistHead) -> Self {
        Self { base: __Cr___cxx_atomic_base_impl_FreelistHead_3358f::new(__value) }
    }
}

impl __Cr___cxx_atomic_impl_Flags_2cf3f {
    #[inline]
    pub unsafe fn new(__value: SharedFunctionInfo_Flags) -> Self {
        Self { base: __Cr___cxx_atomic_base_impl_Flags_71a13::new(__value) }
    }
}

impl __cxx_atomic_impl_BlockVector_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut StringForwardingTable_BlockVector) -> Self {
        Self { base: __cxx_atomic_base_impl_BlockVector_ptr::new(__value) }
    }
}

impl __cxx_atomic_impl_Data_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut StringTable_Data) -> Self {
        Self { base: __cxx_atomic_base_impl_Data_ptr::new(__value) }
    }
}

impl __cxx_atomic_impl_Segment_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut TypeCanonicalizer_CanonicalTypeVector_Segment) -> Self {
        Self { base: __cxx_atomic_base_impl_Segment_ptr::new(__value) }
    }
}

impl __cxx_atomic_impl_Unit_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut ValidateFunctionsStreamingJobData_Unit) -> Self {
        Self { base: __cxx_atomic_base_impl_Unit_ptr::new(__value) }
    }
}

impl __cxx_atomic_impl_WasmCode_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut WasmCode) -> Self {
        Self { base: __cxx_atomic_base_impl_WasmCode_ptr::new(__value) }
    }
}

impl __cxx_atomic_impl_WasmDetectedFeatures {
    #[inline]
    pub unsafe fn new(__value: WasmDetectedFeatures) -> Self {
        Self { base: __cxx_atomic_base_impl_WasmDetectedFeatures::new(__value) }
    }
}

impl __cxx_atomic_impl_WellKnownImport {
    #[inline]
    pub unsafe fn new(__value: WellKnownImport) -> Self {
        Self { base: __cxx_atomic_base_impl_WellKnownImport::new(__value) }
    }
}

impl __cxx_atomic_impl_void_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut rt::c_void) -> Self { Self { base: __cxx_atomic_base_impl_void_ptr::new(__value) } }
}
