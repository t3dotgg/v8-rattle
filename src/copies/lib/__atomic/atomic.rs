//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use crate::include::cppgc::internal::persistent_node::PersistentNode;
use crate::include::v8_isolate::{Isolate_Priority, MemoryPressureLevel};
use crate::lib::__atomic::atomic::{
    __atomic_base_bool_0, __atomic_base_i32_0, __atomic_base_i32_1, __atomic_base_isize_0, __atomic_base_isize_1,
    __atomic_base_u32_0, __atomic_base_u32_1, __atomic_base_u8_0, __atomic_base_u8_1, __atomic_base_usize_0,
    __atomic_base_usize_1, __atomic_base_void_ptr_0, atomic_bool, atomic_i32, atomic_isize, atomic_u32, atomic_u8,
    atomic_usize, atomic_void_ptr,
};
use crate::lib::__atomic::memory_order::{memory_order, memory_order_seq_cst};
use crate::lib::__atomic::support::{
    __cxx_atomic_impl_bool, __cxx_atomic_impl_i32, __cxx_atomic_impl_u32, __cxx_atomic_impl_u8,
    __cxx_atomic_impl_void_ptr,
};
use crate::lib::__atomic::support::c11::{
    __cxx_atomic_base_impl_bool, __cxx_atomic_base_impl_i32, __cxx_atomic_base_impl_isize, __cxx_atomic_base_impl_u32,
    __cxx_atomic_base_impl_u8, __cxx_atomic_base_impl_usize, __cxx_atomic_base_impl_void_ptr,
    __cxx_atomic_compare_exchange_strong_u32,
};
use crate::opaque::NumberRangeFormatterImpl;
use crate::src::base::enum_set::EnumSet_Flag_u16;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::thread_id::ThreadId;
use crate::src::codegen::signature::MachineSignature;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job_State;
use crate::src::copies::lib::__atomic::support::{
    __Cr___cxx_atomic_impl_Bits_379de, __Cr___cxx_atomic_impl_Bits_7c85e, __Cr___cxx_atomic_impl_Flags_2cf3f,
    __Cr___cxx_atomic_impl_Flags_65e9a, __Cr___cxx_atomic_impl_Flags_d3d98, __Cr___cxx_atomic_impl_Flags_f62a7,
    __Cr___cxx_atomic_impl_FreelistHead_29645, __Cr___cxx_atomic_impl_FreelistHead_56f30,
    __Cr___cxx_atomic_impl_FreelistHead_77c8a, __Cr___cxx_atomic_impl_FreelistHead_f56fc,
    __Cr___cxx_atomic_impl_FreelistHead_f80d0, __Cr___cxx_atomic_impl_State_14cde, __Cr___cxx_atomic_impl_State_15fd5,
    __Cr___cxx_atomic_impl_Status_c463b, __Cr___cxx_atomic_impl_Status_fdfb0, __cxx_atomic_impl_78c6,
    __cxx_atomic_impl_BaseSpace_ptr, __cxx_atomic_impl_Bits1, __cxx_atomic_impl_Bits3, __cxx_atomic_impl_BitsEx,
    __cxx_atomic_impl_BlockVector_ptr, __cxx_atomic_impl_ConcurrentSweepingState, __cxx_atomic_impl_CoverageMode,
    __cxx_atomic_impl_Data_ptr, __cxx_atomic_impl_EntryStackItem_ptr, __cxx_atomic_impl_EnumSet_Flag_u16,
    __cxx_atomic_impl_GcState, __cxx_atomic_impl_Hash, __cxx_atomic_impl_HeapState, __cxx_atomic_impl_Isolate_ptr,
    __cxx_atomic_impl_MemoryPressureLevel, __cxx_atomic_impl_NumberRangeFormatterImpl_ptr,
    __cxx_atomic_impl_PersistentNode_ptr, __cxx_atomic_impl_Priority, __cxx_atomic_impl_Segment_ptr,
    __cxx_atomic_impl_ThreadId, __cxx_atomic_impl_TimeTicks, __cxx_atomic_impl_Unit_ptr,
    __cxx_atomic_impl_V8StartupState, __cxx_atomic_impl_WasmCode_ptr, __cxx_atomic_impl_WasmDetectedFeatures,
    __cxx_atomic_impl_WellKnownImport, __cxx_atomic_impl_atomic_i32_ptr, __cxx_atomic_impl_bc46,
    __cxx_atomic_impl_const_CanonicalType_ptr, __cxx_atomic_impl_const_MachineSignature_ptr,
    __cxx_atomic_impl_const_u8_ptr, __cxx_atomic_impl_const_void_ptr, __cxx_atomic_impl_daa3, __cxx_atomic_impl_f32,
    __cxx_atomic_impl_f64, __cxx_atomic_impl_i16, __cxx_atomic_impl_i8, __cxx_atomic_impl_u16,
    __cxx_atomic_impl_u8_ptr, __cxx_atomic_impl_usize_ptr, __cxx_atomic_impl_vector_MemoryRange_ptr,
};
use crate::src::copies::lib::__atomic::support::c11::{
    __Cr___cxx_atomic_base_impl_Bits_0a4d8, __Cr___cxx_atomic_base_impl_Bits_0e157,
    __Cr___cxx_atomic_base_impl_Flags_16b94, __Cr___cxx_atomic_base_impl_Flags_28ac2,
    __Cr___cxx_atomic_base_impl_Flags_63e64, __Cr___cxx_atomic_base_impl_Flags_71a13,
    __Cr___cxx_atomic_base_impl_FreelistHead_3358f, __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
    __Cr___cxx_atomic_base_impl_FreelistHead_a9651, __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
    __Cr___cxx_atomic_base_impl_FreelistHead_f6780, __Cr___cxx_atomic_base_impl_State_45199,
    __Cr___cxx_atomic_base_impl_State_de82c, __Cr___cxx_atomic_base_impl_Status_5da60,
    __Cr___cxx_atomic_base_impl_Status_8291e,
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_18ed3,
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_61a54,
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_72554,
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_7bbd4,
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_f8af6,
    __Cr___cxx_atomic_load_Bits___cxx_atomic_base_impl_Bits_ptr_memory_order_89_1d076,
    __Cr___cxx_atomic_load_Bits___cxx_atomic_base_impl_Bits_ptr_memory_order_89_9de5e,
    __Cr___cxx_atomic_load_Flags___cxx_atomic_base_impl_Flags_ptr_memory_order_8_2eb73,
    __Cr___cxx_atomic_load_Flags___cxx_atomic_base_impl_Flags_ptr_memory_order_8_8a82c,
    __Cr___cxx_atomic_load_Flags___cxx_atomic_base_impl_Flags_ptr_memory_order_8_cdb98,
    __Cr___cxx_atomic_load_Flags___cxx_atomic_base_impl_Flags_ptr_memory_order_8_f6ddc,
    __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__47835,
    __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__4c789,
    __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__57704,
    __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__e08e1,
    __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__f76fa,
    __Cr___cxx_atomic_load_State___cxx_atomic_base_impl_State_ptr_memory_order_8_21f40,
    __Cr___cxx_atomic_load_State___cxx_atomic_base_impl_State_ptr_memory_order_8_e7a17,
    __Cr___cxx_atomic_store_Bits___cxx_atomic_base_impl_Bits_ptr_Bits_memory_ord_5c75c,
    __Cr___cxx_atomic_store_Bits___cxx_atomic_base_impl_Bits_ptr_Bits_memory_ord_6dda2,
    __Cr___cxx_atomic_store_Flags___cxx_atomic_base_impl_Flags_ptr_Flags_memory_o_3d5aa,
    __Cr___cxx_atomic_store_Flags___cxx_atomic_base_impl_Flags_ptr_Flags_memory_o_55857,
    __Cr___cxx_atomic_store_Flags___cxx_atomic_base_impl_Flags_ptr_Flags_memory_o_8dd07,
    __Cr___cxx_atomic_store_Flags___cxx_atomic_base_impl_Flags_ptr_Flags_memory_o_9cdf3,
    __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_200ee,
    __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_ab016,
    __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_af071,
    __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_e3b92,
    __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_ea65d,
    __Cr___cxx_atomic_store_State___cxx_atomic_base_impl_State_ptr_State_memory_o_42ac1,
    __Cr___cxx_atomic_store_State___cxx_atomic_base_impl_State_ptr_State_memory_o_ed5f7, __cxx_atomic_base_impl_1c13,
    __cxx_atomic_base_impl_7a3c, __cxx_atomic_base_impl_BaseSpace_ptr, __cxx_atomic_base_impl_Bits1,
    __cxx_atomic_base_impl_Bits3, __cxx_atomic_base_impl_BitsEx, __cxx_atomic_base_impl_BlockVector_ptr,
    __cxx_atomic_base_impl_ConcurrentSweepingState, __cxx_atomic_base_impl_CoverageMode,
    __cxx_atomic_base_impl_Data_ptr, __cxx_atomic_base_impl_EntryStackItem_ptr,
    __cxx_atomic_base_impl_EnumSet_Flag_u16, __cxx_atomic_base_impl_GcState, __cxx_atomic_base_impl_Hash,
    __cxx_atomic_base_impl_HeapState, __cxx_atomic_base_impl_Isolate_ptr, __cxx_atomic_base_impl_MemoryPressureLevel,
    __cxx_atomic_base_impl_PersistentNode_ptr, __cxx_atomic_base_impl_Priority, __cxx_atomic_base_impl_Segment_ptr,
    __cxx_atomic_base_impl_ThreadId, __cxx_atomic_base_impl_TimeTicks, __cxx_atomic_base_impl_Unit_ptr,
    __cxx_atomic_base_impl_V8StartupState, __cxx_atomic_base_impl_WasmCode_ptr,
    __cxx_atomic_base_impl_WasmDetectedFeatures, __cxx_atomic_base_impl_WellKnownImport,
    __cxx_atomic_base_impl_atomic_i32_ptr, __cxx_atomic_base_impl_const_CanonicalType_ptr,
    __cxx_atomic_base_impl_const_MachineSignature_ptr, __cxx_atomic_base_impl_const_u8_ptr,
    __cxx_atomic_base_impl_const_void_ptr, __cxx_atomic_base_impl_f32, __cxx_atomic_base_impl_f64,
    __cxx_atomic_base_impl_fae3, __cxx_atomic_base_impl_i16, __cxx_atomic_base_impl_i8, __cxx_atomic_base_impl_u16,
    __cxx_atomic_base_impl_u8_ptr, __cxx_atomic_base_impl_usize_ptr, __cxx_atomic_base_impl_vector_MemoryRange_ptr,
    __cxx_atomic_compare_exchange_strong_215e, __cxx_atomic_compare_exchange_strong_Hash,
    __cxx_atomic_compare_exchange_strong_Status, __cxx_atomic_compare_exchange_strong_V8StartupState,
    __cxx_atomic_compare_exchange_strong_bool, __cxx_atomic_compare_exchange_strong_i32,
    __cxx_atomic_compare_exchange_strong_u16, __cxx_atomic_compare_exchange_strong_usize,
    __cxx_atomic_compare_exchange_weak_1ffd, __cxx_atomic_compare_exchange_weak_6856,
    __cxx_atomic_compare_exchange_weak_EnumSet_Flag_u16, __cxx_atomic_compare_exchange_weak_Unit_ptr,
    __cxx_atomic_compare_exchange_weak_WasmDetectedFeatures, __cxx_atomic_compare_exchange_weak_f64,
    __cxx_atomic_compare_exchange_weak_f94f, __cxx_atomic_compare_exchange_weak_i32,
    __cxx_atomic_compare_exchange_weak_isize, __cxx_atomic_compare_exchange_weak_u32,
    __cxx_atomic_compare_exchange_weak_u8, __cxx_atomic_compare_exchange_weak_usize, __cxx_atomic_exchange_GcState,
    __cxx_atomic_exchange_MemoryPressureLevel, __cxx_atomic_exchange_bool, __cxx_atomic_exchange_isize,
    __cxx_atomic_exchange_usize, __cxx_atomic_fetch_add_isize, __cxx_atomic_fetch_add_u32,
    __cxx_atomic_fetch_and_isize, __cxx_atomic_fetch_and_u32, __cxx_atomic_fetch_and_u8, __cxx_atomic_fetch_or_isize,
    __cxx_atomic_fetch_or_u32, __cxx_atomic_fetch_or_u8, __cxx_atomic_fetch_sub_isize, __cxx_atomic_fetch_sub_u32,
    __cxx_atomic_fetch_xor_isize, __cxx_atomic_load_4472, __cxx_atomic_load_BaseSpace_ptr, __cxx_atomic_load_Bits1,
    __cxx_atomic_load_Bits3, __cxx_atomic_load_BitsEx, __cxx_atomic_load_BlockVector_ptr,
    __cxx_atomic_load_ConcurrentSweepingState, __cxx_atomic_load_CoverageMode, __cxx_atomic_load_Data_ptr,
    __cxx_atomic_load_EntryStackItem_ptr, __cxx_atomic_load_EnumSet_Flag_u16, __cxx_atomic_load_GcState,
    __cxx_atomic_load_Hash, __cxx_atomic_load_HeapState, __cxx_atomic_load_Isolate_ptr,
    __cxx_atomic_load_MemoryPressureLevel, __cxx_atomic_load_Priority, __cxx_atomic_load_Segment_ptr,
    __cxx_atomic_load_Status, __cxx_atomic_load_ThreadId, __cxx_atomic_load_TimeTicks, __cxx_atomic_load_Unit_ptr,
    __cxx_atomic_load_V8StartupState, __cxx_atomic_load_WasmCode_ptr, __cxx_atomic_load_WasmDetectedFeatures,
    __cxx_atomic_load_WellKnownImport, __cxx_atomic_load_atomic_i32_ptr, __cxx_atomic_load_b21a,
    __cxx_atomic_load_b7cc, __cxx_atomic_load_const_CanonicalType_ptr, __cxx_atomic_load_const_MachineSignature_ptr,
    __cxx_atomic_load_const_u8_ptr, __cxx_atomic_load_const_void_ptr, __cxx_atomic_load_f32, __cxx_atomic_load_f64,
    __cxx_atomic_load_i16, __cxx_atomic_load_i8, __cxx_atomic_load_isize, __cxx_atomic_load_u16,
    __cxx_atomic_load_u8_ptr, __cxx_atomic_load_usize_ptr, __cxx_atomic_load_vector_MemoryRange_ptr,
    __cxx_atomic_load_void_ptr, __cxx_atomic_store_4fc5, __cxx_atomic_store_8546, __cxx_atomic_store_BaseSpace_ptr,
    __cxx_atomic_store_Bits1, __cxx_atomic_store_Bits3, __cxx_atomic_store_BitsEx, __cxx_atomic_store_BlockVector_ptr,
    __cxx_atomic_store_ConcurrentSweepingState, __cxx_atomic_store_CoverageMode, __cxx_atomic_store_Data_ptr,
    __cxx_atomic_store_EntryStackItem_ptr, __cxx_atomic_store_EnumSet_Flag_u16, __cxx_atomic_store_Hash,
    __cxx_atomic_store_HeapState, __cxx_atomic_store_Isolate_ptr, __cxx_atomic_store_MemoryPressureLevel,
    __cxx_atomic_store_PersistentNode_ptr, __cxx_atomic_store_Priority, __cxx_atomic_store_Segment_ptr,
    __cxx_atomic_store_Status, __cxx_atomic_store_ThreadId, __cxx_atomic_store_TimeTicks, __cxx_atomic_store_Unit_ptr,
    __cxx_atomic_store_WasmCode_ptr, __cxx_atomic_store_WellKnownImport, __cxx_atomic_store_atomic_i32_ptr,
    __cxx_atomic_store_const_CanonicalType_ptr, __cxx_atomic_store_const_MachineSignature_ptr,
    __cxx_atomic_store_const_u8_ptr, __cxx_atomic_store_dfea, __cxx_atomic_store_f32, __cxx_atomic_store_f64,
    __cxx_atomic_store_i16, __cxx_atomic_store_i8, __cxx_atomic_store_isize, __cxx_atomic_store_u16,
    __cxx_atomic_store_u32, __cxx_atomic_store_u8_ptr, __cxx_atomic_store_usize_ptr,
    __cxx_atomic_store_vector_MemoryRange_ptr, __cxx_atomic_store_void_ptr,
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
pub struct __atomic_base_const_u8_ptr_0 {
    pub __a_: __cxx_atomic_impl_const_u8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_const_MachineSignature_ptr_0 {
    pub __a_: __cxx_atomic_impl_const_MachineSignature_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_const_CanonicalType_ptr_0 {
    pub __a_: __cxx_atomic_impl_const_CanonicalType_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_const_void_ptr_0 {
    pub __a_: __cxx_atomic_impl_const_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_PersistentNode_ptr_0 {
    pub __a_: __cxx_atomic_impl_PersistentNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_f64_0 {
    pub __a_: __cxx_atomic_impl_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_f32_0 {
    pub __a_: __cxx_atomic_impl_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_NumberRangeFormatterImpl_ptr_0 {
    pub __a_: __cxx_atomic_impl_NumberRangeFormatterImpl_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_i16_0 {
    pub __a_: __cxx_atomic_impl_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_i8_0 {
    pub __a_: __cxx_atomic_impl_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_atomic_i32_ptr_0 {
    pub __a_: __cxx_atomic_impl_atomic_i32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_vector_MemoryRange_ptr_0 {
    pub __a_: __cxx_atomic_impl_vector_MemoryRange_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_u8_ptr_0 {
    pub __a_: __cxx_atomic_impl_u8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_usize_ptr_0 {
    pub __a_: __cxx_atomic_impl_usize_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_u16_0 {
    pub __a_: __cxx_atomic_impl_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_Priority_0 {
    pub __a_: __cxx_atomic_impl_Priority,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_MemoryPressureLevel_0 {
    pub __a_: __cxx_atomic_impl_MemoryPressureLevel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_EnumSet_Flag_u16_0 {
    pub __a_: __cxx_atomic_impl_EnumSet_Flag_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_ThreadId_0 {
    pub __a_: __cxx_atomic_impl_ThreadId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_TimeTicks_0 {
    pub __a_: __cxx_atomic_impl_TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_CoverageMode_0 {
    pub __a_: __cxx_atomic_impl_CoverageMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_V8StartupState_0 {
    pub __a_: __cxx_atomic_impl_V8StartupState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_GcState_0 {
    pub __a_: __cxx_atomic_impl_GcState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_Status_0_6cac2 {
    pub __a_: __Cr___cxx_atomic_impl_Status_c463b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_BaseSpace_ptr_0 {
    pub __a_: __cxx_atomic_impl_BaseSpace_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_Status_0_1fa55 {
    pub __a_: __Cr___cxx_atomic_impl_Status_fdfb0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_State_0_606e5 {
    pub __a_: __Cr___cxx_atomic_impl_State_14cde,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_Flags_0_a245a {
    pub __a_: __Cr___cxx_atomic_impl_Flags_f62a7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_BitsEx_0 {
    pub __a_: __cxx_atomic_impl_BitsEx,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_Flags_0_bec3c {
    pub __a_: __Cr___cxx_atomic_impl_Flags_d3d98,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_HeapState_0 {
    pub __a_: __cxx_atomic_impl_HeapState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_Isolate_ptr_0 {
    pub __a_: __cxx_atomic_impl_Isolate_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_EntryStackItem_ptr_0 {
    pub __a_: __cxx_atomic_impl_EntryStackItem_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_Bits_0_0f223 {
    pub __a_: __Cr___cxx_atomic_impl_Bits_7c85e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_Bits_0_6f306 {
    pub __a_: __Cr___cxx_atomic_impl_Bits_379de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_State_0_be5e6 {
    pub __a_: __Cr___cxx_atomic_impl_State_15fd5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_Bits1_0 {
    pub __a_: __cxx_atomic_impl_Bits1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_Bits3_0 {
    pub __a_: __cxx_atomic_impl_Bits3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_ConcurrentSweepingState_0 {
    pub __a_: __cxx_atomic_impl_ConcurrentSweepingState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_Hash_0 {
    pub __a_: __cxx_atomic_impl_Hash,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_Flags_0_34f59 {
    pub __a_: __Cr___cxx_atomic_impl_Flags_65e9a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_FreelistHead_0_a99c2 {
    pub __a_: __Cr___cxx_atomic_impl_FreelistHead_56f30,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_FreelistHead_0_a5c3a {
    pub __a_: __Cr___cxx_atomic_impl_FreelistHead_29645,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_FreelistHead_0_f9213 {
    pub __a_: __Cr___cxx_atomic_impl_FreelistHead_f80d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_FreelistHead_0_e805e {
    pub __a_: __Cr___cxx_atomic_impl_FreelistHead_f56fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_FreelistHead_0_031f4 {
    pub __a_: __Cr___cxx_atomic_impl_FreelistHead_77c8a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_Flags_0_f7ff6 {
    pub __a_: __Cr___cxx_atomic_impl_Flags_2cf3f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_BlockVector_ptr_0 {
    pub __a_: __cxx_atomic_impl_BlockVector_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_Data_ptr_0 {
    pub __a_: __cxx_atomic_impl_Data_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_e7bb {
    pub __a_: __cxx_atomic_impl_daa3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_42d4 {
    pub __a_: __cxx_atomic_impl_bc46,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_0b20 {
    pub __a_: __cxx_atomic_impl_78c6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_Segment_ptr_0 {
    pub __a_: __cxx_atomic_impl_Segment_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_Unit_ptr_0 {
    pub __a_: __cxx_atomic_impl_Unit_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_WasmCode_ptr_0 {
    pub __a_: __cxx_atomic_impl_WasmCode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_WasmDetectedFeatures_0 {
    pub __a_: __cxx_atomic_impl_WasmDetectedFeatures,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_WellKnownImport_0 {
    pub __a_: __cxx_atomic_impl_WellKnownImport,
}

impl __atomic_base_const_u8_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *const u8, __m: memory_order) {
        __cxx_atomic_store_const_u8_ptr(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_const_u8_ptr, __d, __m);
    }
}

impl __atomic_base_const_MachineSignature_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *const MachineSignature, __m: memory_order) {
        __cxx_atomic_store_const_MachineSignature_ptr(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_const_MachineSignature_ptr,
            __d,
            __m,
        );
    }
}

impl __atomic_base_const_CanonicalType_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *const TypeCanonicalizer_CanonicalType, __m: memory_order) {
        __cxx_atomic_store_const_CanonicalType_ptr(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_const_CanonicalType_ptr,
            __d,
            __m,
        );
    }
}

impl __atomic_base_PersistentNode_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut PersistentNode, __m: memory_order) {
        __cxx_atomic_store_PersistentNode_ptr(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_PersistentNode_ptr,
            __d,
            __m,
        );
    }
}

impl __atomic_base_f64_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: f64, __m: memory_order) {
        __cxx_atomic_store_f64(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_f64, __d, __m);
    }
}

impl __atomic_base_f32_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: f32, __m: memory_order) {
        __cxx_atomic_store_f32(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_f32, __d, __m);
    }
}

impl __atomic_base_isize_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: isize, __m: memory_order) {
        __cxx_atomic_store_isize(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_isize, __d, __m);
    }
}

impl __atomic_base_i16_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: i16, __m: memory_order) {
        __cxx_atomic_store_i16(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_i16, __d, __m);
    }
}

impl __atomic_base_i8_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: i8, __m: memory_order) {
        __cxx_atomic_store_i8(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_i8, __d, __m);
    }
}

impl __atomic_base_atomic_i32_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut atomic_i32, __m: memory_order) {
        __cxx_atomic_store_atomic_i32_ptr(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_atomic_i32_ptr,
            __d,
            __m,
        );
    }
}

impl __atomic_base_vector_MemoryRange_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut vector_MemoryRange, __m: memory_order) {
        __cxx_atomic_store_vector_MemoryRange_ptr(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_vector_MemoryRange_ptr,
            __d,
            __m,
        );
    }
}

impl __atomic_base_u8_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut u8, __m: memory_order) {
        __cxx_atomic_store_u8_ptr(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_u8_ptr, __d, __m);
    }
}

impl __atomic_base_u32_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: u32, __m: memory_order) {
        __cxx_atomic_store_u32(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_u32, __d, __m);
    }
}

impl __atomic_base_usize_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut usize, __m: memory_order) {
        __cxx_atomic_store_usize_ptr(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_usize_ptr, __d, __m);
    }
}

impl __atomic_base_u16_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: u16, __m: memory_order) {
        __cxx_atomic_store_u16(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_u16, __d, __m);
    }
}

impl __atomic_base_Priority_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: Isolate_Priority, __m: memory_order) {
        __cxx_atomic_store_Priority(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_Priority, __d, __m);
    }
}

impl __atomic_base_MemoryPressureLevel_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: MemoryPressureLevel, __m: memory_order) {
        __cxx_atomic_store_MemoryPressureLevel(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_MemoryPressureLevel,
            __d,
            __m,
        );
    }
}

impl __atomic_base_EnumSet_Flag_u16_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: EnumSet_Flag_u16, __m: memory_order) {
        __cxx_atomic_store_EnumSet_Flag_u16(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_EnumSet_Flag_u16,
            __d,
            __m,
        );
    }
}

impl __atomic_base_ThreadId_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: ThreadId, __m: memory_order) {
        __cxx_atomic_store_ThreadId(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_ThreadId, __d, __m);
    }
}

impl __atomic_base_TimeTicks_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: TimeTicks, __m: memory_order) {
        __cxx_atomic_store_TimeTicks(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_TimeTicks, __d, __m);
    }
}

impl __atomic_base_CoverageMode_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: CoverageMode, __m: memory_order) {
        __cxx_atomic_store_CoverageMode(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_CoverageMode, __d, __m);
    }
}

impl __Cr___atomic_base_Status_0_6cac2 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: ArrayBufferSweeper_SweepingState_Status, __m: memory_order) {
        __cxx_atomic_store_Status(&raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_Status_8291e, __d, __m);
    }
}

impl __atomic_base_BaseSpace_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut BaseSpace, __m: memory_order) {
        __cxx_atomic_store_BaseSpace_ptr(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_BaseSpace_ptr, __d, __m);
    }
}

impl __Cr___atomic_base_State_0_606e5 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: ContextCell_State, __m: memory_order) {
        __Cr___cxx_atomic_store_State___cxx_atomic_base_impl_State_ptr_State_memory_o_ed5f7(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_State_de82c,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_Flags_0_a245a {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: DescriptorArray_Flags, __m: memory_order) {
        __Cr___cxx_atomic_store_Flags___cxx_atomic_base_impl_Flags_ptr_Flags_memory_o_3d5aa(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_Flags_28ac2,
            __d,
            __m,
        );
    }
}

impl __atomic_base_BitsEx_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: ExtendedMap_BitsEx, __m: memory_order) {
        __cxx_atomic_store_BitsEx(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_BitsEx, __d, __m);
    }
}

impl __Cr___atomic_base_Flags_0_bec3c {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: FunctionTemplateInfo_Flags, __m: memory_order) {
        __Cr___cxx_atomic_store_Flags___cxx_atomic_base_impl_Flags_ptr_Flags_memory_o_8dd07(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_Flags_16b94,
            __d,
            __m,
        );
    }
}

impl __atomic_base_HeapState_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: Heap_HeapState, __m: memory_order) {
        __cxx_atomic_store_HeapState(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_HeapState, __d, __m);
    }
}

impl __atomic_base_Isolate_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut Isolate, __m: memory_order) {
        __cxx_atomic_store_Isolate_ptr(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_Isolate_ptr, __d, __m);
    }
}

impl __atomic_base_EntryStackItem_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut Isolate_EntryStackItem, __m: memory_order) {
        __cxx_atomic_store_EntryStackItem_ptr(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_EntryStackItem_ptr,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_Bits_0_0f223 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: JSArrayBuffer_Bits, __m: memory_order) {
        __Cr___cxx_atomic_store_Bits___cxx_atomic_base_impl_Bits_ptr_Bits_memory_ord_5c75c(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_Bits_0a4d8,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_Bits_0_6f306 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: JSArrayBufferView_Bits, __m: memory_order) {
        __Cr___cxx_atomic_store_Bits___cxx_atomic_base_impl_Bits_ptr_Bits_memory_ord_6dda2(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_Bits_0e157,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_State_0_be5e6 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: LazyCompileDispatcher_Job_State, __m: memory_order) {
        __Cr___cxx_atomic_store_State___cxx_atomic_base_impl_State_ptr_State_memory_o_42ac1(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_State_45199,
            __d,
            __m,
        );
    }
}

impl __atomic_base_Bits1_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: Map_Bits1, __m: memory_order) {
        __cxx_atomic_store_Bits1(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_Bits1, __d, __m);
    }
}

impl __atomic_base_Bits3_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: Map_Bits3, __m: memory_order) {
        __cxx_atomic_store_Bits3(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_Bits3, __d, __m);
    }
}

impl __atomic_base_ConcurrentSweepingState_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: MutablePage_ConcurrentSweepingState, __m: memory_order) {
        __cxx_atomic_store_ConcurrentSweepingState(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_ConcurrentSweepingState,
            __d,
            __m,
        );
    }
}

impl __atomic_base_Hash_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: Name_Hash, __m: memory_order) {
        __cxx_atomic_store_Hash(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_Hash, __d, __m);
    }
}

impl __Cr___atomic_base_Flags_0_34f59 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: ScopeInfo_Flags, __m: memory_order) {
        __Cr___cxx_atomic_store_Flags___cxx_atomic_base_impl_Flags_ptr_Flags_memory_o_9cdf3(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_Flags_63e64,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_FreelistHead_0_a99c2 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: SegmentedTable_f810_FreelistHead, __m: memory_order) {
        __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_ea65d(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_FreelistHead_a9651,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_FreelistHead_0_a5c3a {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: SegmentedTable_63dc_FreelistHead, __m: memory_order) {
        __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_ab016(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_FreelistHead_0_f9213 {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        __d: SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
        __m: memory_order,
    ) {
        __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_af071(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_FreelistHead_f6780,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_FreelistHead_0_e805e {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: SegmentedTable_6649_FreelistHead, __m: memory_order) {
        __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_e3b92(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_FreelistHead_0_031f4 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: SegmentedTable_b8f1_FreelistHead, __m: memory_order) {
        __Cr___cxx_atomic_store_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_200ee(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_FreelistHead_3358f,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_Flags_0_f7ff6 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: SharedFunctionInfo_Flags, __m: memory_order) {
        __Cr___cxx_atomic_store_Flags___cxx_atomic_base_impl_Flags_ptr_Flags_memory_o_55857(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_Flags_71a13,
            __d,
            __m,
        );
    }
}

impl __atomic_base_BlockVector_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut StringForwardingTable_BlockVector, __m: memory_order) {
        __cxx_atomic_store_BlockVector_ptr(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_BlockVector_ptr,
            __d,
            __m,
        );
    }
}

impl __atomic_base_Data_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut StringTable_Data, __m: memory_order) {
        __cxx_atomic_store_Data_ptr(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_Data_ptr, __d, __m);
    }
}

impl __atomic_base_e7bb {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: TaggedPayload_1ede, __m: memory_order) {
        __cxx_atomic_store_8546(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_7a3c, __d, __m);
    }
}

impl __atomic_base_42d4 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: TaggedPayload_c6e9, __m: memory_order) {
        __cxx_atomic_store_dfea(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_fae3, __d, __m);
    }
}

impl __atomic_base_0b20 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: TaggedPayload_TrustedPointerTaggingScheme, __m: memory_order) {
        __cxx_atomic_store_4fc5(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_1c13, __d, __m);
    }
}

impl __atomic_base_Segment_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut TypeCanonicalizer_CanonicalTypeVector_Segment, __m: memory_order) {
        __cxx_atomic_store_Segment_ptr(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_Segment_ptr, __d, __m);
    }
}

impl __atomic_base_Unit_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut ValidateFunctionsStreamingJobData_Unit, __m: memory_order) {
        __cxx_atomic_store_Unit_ptr(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_Unit_ptr, __d, __m);
    }
}

impl __atomic_base_WasmCode_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut WasmCode, __m: memory_order) {
        __cxx_atomic_store_WasmCode_ptr(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_WasmCode_ptr, __d, __m);
    }
}

impl __atomic_base_WellKnownImport_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: WellKnownImport, __m: memory_order) {
        __cxx_atomic_store_WellKnownImport(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_WellKnownImport,
            __d,
            __m,
        );
    }
}

impl __atomic_base_void_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut rt::c_void, __m: memory_order) {
        __cxx_atomic_store_void_ptr(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_void_ptr, __d, __m);
    }
}

impl __atomic_base_const_u8_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *const u8 {
        __cxx_atomic_load_const_u8_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_const_u8_ptr,
            __m,
        )
    }
}

impl __atomic_base_const_MachineSignature_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *const MachineSignature {
        __cxx_atomic_load_const_MachineSignature_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_const_MachineSignature_ptr,
            __m,
        )
    }
}

impl __atomic_base_const_CanonicalType_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *const TypeCanonicalizer_CanonicalType {
        __cxx_atomic_load_const_CanonicalType_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_const_CanonicalType_ptr,
            __m,
        )
    }
}

impl __atomic_base_const_void_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *const rt::c_void {
        __cxx_atomic_load_const_void_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_const_void_ptr,
            __m,
        )
    }
}

impl __atomic_base_f64_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> f64 {
        __cxx_atomic_load_f64(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_f64, __m)
    }
}

impl __atomic_base_f32_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> f32 {
        __cxx_atomic_load_f32(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_f32, __m)
    }
}

impl __atomic_base_isize_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> isize {
        __cxx_atomic_load_isize(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_isize, __m)
    }
}

impl __atomic_base_i16_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> i16 {
        __cxx_atomic_load_i16(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_i16, __m)
    }
}

impl __atomic_base_i8_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> i8 {
        __cxx_atomic_load_i8(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_i8, __m)
    }
}

impl __atomic_base_atomic_i32_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut atomic_i32 {
        __cxx_atomic_load_atomic_i32_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_atomic_i32_ptr,
            __m,
        )
    }
}

impl __atomic_base_vector_MemoryRange_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut vector_MemoryRange {
        __cxx_atomic_load_vector_MemoryRange_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_vector_MemoryRange_ptr,
            __m,
        )
    }
}

impl __atomic_base_u8_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut u8 {
        __cxx_atomic_load_u8_ptr(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_u8_ptr, __m)
    }
}

impl __atomic_base_usize_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut usize {
        __cxx_atomic_load_usize_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_usize_ptr,
            __m,
        )
    }
}

impl __atomic_base_u16_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> u16 {
        __cxx_atomic_load_u16(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_u16, __m)
    }
}

impl __atomic_base_Priority_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> Isolate_Priority {
        __cxx_atomic_load_Priority(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_Priority, __m)
    }
}

impl __atomic_base_MemoryPressureLevel_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> MemoryPressureLevel {
        __cxx_atomic_load_MemoryPressureLevel(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_MemoryPressureLevel,
            __m,
        )
    }
}

impl __atomic_base_EnumSet_Flag_u16_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> EnumSet_Flag_u16 {
        __cxx_atomic_load_EnumSet_Flag_u16(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_EnumSet_Flag_u16,
            __m,
        )
    }
}

impl __atomic_base_ThreadId_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> ThreadId {
        __cxx_atomic_load_ThreadId(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_ThreadId, __m)
    }
}

impl __atomic_base_TimeTicks_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> TimeTicks {
        __cxx_atomic_load_TimeTicks(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_TimeTicks,
            __m,
        )
    }
}

impl __atomic_base_CoverageMode_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> CoverageMode {
        __cxx_atomic_load_CoverageMode(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_CoverageMode,
            __m,
        )
    }
}

impl __atomic_base_V8StartupState_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> V8StartupState {
        __cxx_atomic_load_V8StartupState(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_V8StartupState,
            __m,
        )
    }
}

impl __atomic_base_GcState_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> ArrayBufferExtension_GcState {
        __cxx_atomic_load_GcState(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_GcState, __m)
    }
}

impl __Cr___atomic_base_Status_0_6cac2 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> ArrayBufferSweeper_SweepingState_Status {
        __cxx_atomic_load_Status(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_Status_8291e,
            __m,
        )
    }
}

impl __atomic_base_BaseSpace_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut BaseSpace {
        __cxx_atomic_load_BaseSpace_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_BaseSpace_ptr,
            __m,
        )
    }
}

impl __Cr___atomic_base_State_0_606e5 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> ContextCell_State {
        __Cr___cxx_atomic_load_State___cxx_atomic_base_impl_State_ptr_memory_order_8_21f40(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_State_de82c,
            __m,
        )
    }
}

impl __Cr___atomic_base_Flags_0_a245a {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> DescriptorArray_Flags {
        __Cr___cxx_atomic_load_Flags___cxx_atomic_base_impl_Flags_ptr_memory_order_8_cdb98(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_Flags_28ac2,
            __m,
        )
    }
}

impl __atomic_base_BitsEx_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> ExtendedMap_BitsEx {
        __cxx_atomic_load_BitsEx(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_BitsEx, __m)
    }
}

impl __Cr___atomic_base_Flags_0_bec3c {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> FunctionTemplateInfo_Flags {
        __Cr___cxx_atomic_load_Flags___cxx_atomic_base_impl_Flags_ptr_memory_order_8_8a82c(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_Flags_16b94,
            __m,
        )
    }
}

impl __atomic_base_HeapState_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> Heap_HeapState {
        __cxx_atomic_load_HeapState(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_HeapState,
            __m,
        )
    }
}

impl __atomic_base_Isolate_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut Isolate {
        __cxx_atomic_load_Isolate_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_Isolate_ptr,
            __m,
        )
    }
}

impl __atomic_base_EntryStackItem_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut Isolate_EntryStackItem {
        __cxx_atomic_load_EntryStackItem_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_EntryStackItem_ptr,
            __m,
        )
    }
}

impl __Cr___atomic_base_Bits_0_0f223 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> JSArrayBuffer_Bits {
        __Cr___cxx_atomic_load_Bits___cxx_atomic_base_impl_Bits_ptr_memory_order_89_9de5e(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_Bits_0a4d8,
            __m,
        )
    }
}

impl __Cr___atomic_base_Bits_0_6f306 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> JSArrayBufferView_Bits {
        __Cr___cxx_atomic_load_Bits___cxx_atomic_base_impl_Bits_ptr_memory_order_89_1d076(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_Bits_0e157,
            __m,
        )
    }
}

impl __Cr___atomic_base_State_0_be5e6 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> LazyCompileDispatcher_Job_State {
        __Cr___cxx_atomic_load_State___cxx_atomic_base_impl_State_ptr_memory_order_8_e7a17(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_State_45199,
            __m,
        )
    }
}

impl __atomic_base_Bits1_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> Map_Bits1 {
        __cxx_atomic_load_Bits1(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_Bits1, __m)
    }
}

impl __atomic_base_Bits3_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> Map_Bits3 {
        __cxx_atomic_load_Bits3(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_Bits3, __m)
    }
}

impl __atomic_base_ConcurrentSweepingState_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> MutablePage_ConcurrentSweepingState {
        __cxx_atomic_load_ConcurrentSweepingState(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_ConcurrentSweepingState,
            __m,
        )
    }
}

impl __atomic_base_Hash_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> Name_Hash {
        __cxx_atomic_load_Hash(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_Hash, __m)
    }
}

impl __Cr___atomic_base_Flags_0_34f59 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> ScopeInfo_Flags {
        __Cr___cxx_atomic_load_Flags___cxx_atomic_base_impl_Flags_ptr_memory_order_8_2eb73(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_Flags_63e64,
            __m,
        )
    }
}

impl __Cr___atomic_base_FreelistHead_0_a99c2 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> SegmentedTable_f810_FreelistHead {
        __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__4c789(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_FreelistHead_a9651,
            __m,
        )
    }
}

impl __Cr___atomic_base_FreelistHead_0_a5c3a {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> SegmentedTable_63dc_FreelistHead {
        __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__47835(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
            __m,
        )
    }
}

impl __Cr___atomic_base_FreelistHead_0_f9213 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> SegmentedTable_JSDispatchEntry_536870912_FreelistHead {
        __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__e08e1(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_FreelistHead_f6780,
            __m,
        )
    }
}

impl __Cr___atomic_base_FreelistHead_0_e805e {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> SegmentedTable_6649_FreelistHead {
        __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__57704(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
            __m,
        )
    }
}

impl __Cr___atomic_base_FreelistHead_0_031f4 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> SegmentedTable_b8f1_FreelistHead {
        __Cr___cxx_atomic_load_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_memory__f76fa(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_FreelistHead_3358f,
            __m,
        )
    }
}

impl __Cr___atomic_base_Flags_0_f7ff6 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> SharedFunctionInfo_Flags {
        __Cr___cxx_atomic_load_Flags___cxx_atomic_base_impl_Flags_ptr_memory_order_8_f6ddc(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_Flags_71a13,
            __m,
        )
    }
}

impl __atomic_base_BlockVector_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut StringForwardingTable_BlockVector {
        __cxx_atomic_load_BlockVector_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_BlockVector_ptr,
            __m,
        )
    }
}

impl __atomic_base_Data_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut StringTable_Data {
        __cxx_atomic_load_Data_ptr(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_Data_ptr, __m)
    }
}

impl __atomic_base_e7bb {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> TaggedPayload_1ede {
        __cxx_atomic_load_b21a(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_7a3c, __m)
    }
}

impl __atomic_base_42d4 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> TaggedPayload_c6e9 {
        __cxx_atomic_load_4472(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_fae3, __m)
    }
}

impl __atomic_base_0b20 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> TaggedPayload_TrustedPointerTaggingScheme {
        __cxx_atomic_load_b7cc(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_1c13, __m)
    }
}

impl __atomic_base_Segment_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut TypeCanonicalizer_CanonicalTypeVector_Segment {
        __cxx_atomic_load_Segment_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_Segment_ptr,
            __m,
        )
    }
}

impl __atomic_base_Unit_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut ValidateFunctionsStreamingJobData_Unit {
        __cxx_atomic_load_Unit_ptr(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_Unit_ptr, __m)
    }
}

impl __atomic_base_WasmCode_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut WasmCode {
        __cxx_atomic_load_WasmCode_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_WasmCode_ptr,
            __m,
        )
    }
}

impl __atomic_base_WasmDetectedFeatures_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> WasmDetectedFeatures {
        __cxx_atomic_load_WasmDetectedFeatures(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_WasmDetectedFeatures,
            __m,
        )
    }
}

impl __atomic_base_WellKnownImport_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> WellKnownImport {
        __cxx_atomic_load_WellKnownImport(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_WellKnownImport,
            __m,
        )
    }
}

impl __atomic_base_void_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut rt::c_void {
        __cxx_atomic_load_void_ptr(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_void_ptr, __m)
    }
}

impl __atomic_base_bool_0 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { Self::load(this, memory_order_seq_cst) }
}

impl __atomic_base_const_MachineSignature_ptr_0 {
    #[inline]
    pub unsafe fn to_MachineSignature_ptr(this: *const Self) -> *const MachineSignature {
        Self::load(this, memory_order_seq_cst)
    }
}

impl __atomic_base_isize_0 {
    #[inline]
    pub unsafe fn to_isize(this: *const Self) -> isize { Self::load(this, memory_order_seq_cst) }
}

impl __atomic_base_u8_0 {
    #[inline]
    pub unsafe fn to_u8(this: *const Self) -> u8 { Self::load(this, memory_order_seq_cst) }
}

impl __atomic_base_u32_0 {
    #[inline]
    pub unsafe fn to_u32(this: *const Self) -> u32 { Self::load(this, memory_order_seq_cst) }
}

impl __atomic_base_usize_0 {
    #[inline]
    pub unsafe fn to_usize(this: *const Self) -> usize { Self::load(this, memory_order_seq_cst) }
}

impl __atomic_base_Priority_0 {
    #[inline]
    pub unsafe fn to_Priority(this: *const Self) -> Isolate_Priority { Self::load(this, memory_order_seq_cst) }
}

impl __atomic_base_V8StartupState_0 {
    #[inline]
    pub unsafe fn to_V8StartupState(this: *const Self) -> V8StartupState { Self::load(this, memory_order_seq_cst) }
}

impl __atomic_base_BaseSpace_ptr_0 {
    #[inline]
    pub unsafe fn to_BaseSpace_ptr(this: *const Self) -> *mut BaseSpace { Self::load(this, memory_order_seq_cst) }
}

impl __atomic_base_EntryStackItem_ptr_0 {
    #[inline]
    pub unsafe fn to_EntryStackItem_ptr(this: *const Self) -> *mut Isolate_EntryStackItem {
        Self::load(this, memory_order_seq_cst)
    }
}

impl __Cr___atomic_base_State_0_be5e6 {
    #[inline]
    pub unsafe fn to_State(this: *const Self) -> LazyCompileDispatcher_Job_State {
        Self::load(this, memory_order_seq_cst)
    }
}

impl __atomic_base_ConcurrentSweepingState_0 {
    #[inline]
    pub unsafe fn to_ConcurrentSweepingState(this: *const Self) -> MutablePage_ConcurrentSweepingState {
        Self::load(this, memory_order_seq_cst)
    }
}

impl __atomic_base_Data_ptr_0 {
    #[inline]
    pub unsafe fn to_Data_ptr(this: *const Self) -> *mut StringTable_Data { Self::load(this, memory_order_seq_cst) }
}

impl __atomic_base_void_ptr_0 {
    #[inline]
    pub unsafe fn to_void_ptr(this: *const Self) -> *mut rt::c_void { Self::load(this, memory_order_seq_cst) }
}

impl __atomic_base_bool_0 {
    #[inline]
    pub unsafe fn exchange(this: *mut Self, __d: bool, __m: memory_order) -> bool {
        __cxx_atomic_exchange_bool(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_bool, __d, __m)
    }
}

impl __atomic_base_isize_0 {
    #[inline]
    pub unsafe fn exchange(this: *mut Self, __d: isize, __m: memory_order) -> isize {
        __cxx_atomic_exchange_isize(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_isize, __d, __m)
    }
}

impl __atomic_base_usize_0 {
    #[inline]
    pub unsafe fn exchange(this: *mut Self, __d: usize, __m: memory_order) -> usize {
        __cxx_atomic_exchange_usize(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_usize, __d, __m)
    }
}

impl __atomic_base_MemoryPressureLevel_0 {
    #[inline]
    pub unsafe fn exchange(this: *mut Self, __d: MemoryPressureLevel, __m: memory_order) -> MemoryPressureLevel {
        __cxx_atomic_exchange_MemoryPressureLevel(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_MemoryPressureLevel,
            __d,
            __m,
        )
    }
}

impl __atomic_base_GcState_0 {
    #[inline]
    pub unsafe fn exchange(
        this: *mut Self,
        __d: ArrayBufferExtension_GcState,
        __m: memory_order,
    ) -> ArrayBufferExtension_GcState {
        __cxx_atomic_exchange_GcState(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_GcState, __d, __m)
    }
}

impl __atomic_base_u32_0 {
    #[inline]
    pub unsafe fn compare_exchange_weak_memory_order(
        this: *mut Self,
        __e: *mut u32,
        __d: u32,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak_u32(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_u32,
            __e,
            __d,
            __s,
            __f,
        )
    }
}

impl __atomic_base_e7bb {
    #[inline]
    pub unsafe fn compare_exchange_weak_memory_order(
        this: *mut Self,
        __e: *mut TaggedPayload_1ede,
        __d: TaggedPayload_1ede,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak_1ffd(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_7a3c,
            __e,
            __d,
            __s,
            __f,
        )
    }
}

impl __atomic_base_42d4 {
    #[inline]
    pub unsafe fn compare_exchange_weak_memory_order(
        this: *mut Self,
        __e: *mut TaggedPayload_c6e9,
        __d: TaggedPayload_c6e9,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak_f94f(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_fae3,
            __e,
            __d,
            __s,
            __f,
        )
    }
}

impl __atomic_base_0b20 {
    #[inline]
    pub unsafe fn compare_exchange_weak_memory_order(
        this: *mut Self,
        __e: *mut TaggedPayload_TrustedPointerTaggingScheme,
        __d: TaggedPayload_TrustedPointerTaggingScheme,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak_6856(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_1c13,
            __e,
            __d,
            __s,
            __f,
        )
    }
}

impl __atomic_base_u32_0 {
    #[inline]
    pub unsafe fn compare_exchange_strong_memory_order(
        this: *mut Self,
        __e: *mut u32,
        __d: u32,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong_u32(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_u32,
            __e,
            __d,
            __s,
            __f,
        )
    }
}

impl __Cr___atomic_base_Status_0_1fa55 {
    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        __e: *mut Cancelable_Status,
        __d: Cancelable_Status,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong_Status(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_Status_5da60,
            __e,
            __d,
            __s,
            __f,
        )
    }
}

impl __atomic_base_f64_0 {
    #[inline]
    pub unsafe fn compare_exchange_weak(this: *mut Self, __e: *mut f64, __d: f64, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_weak_f64(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_f64,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_i32_0 {
    #[inline]
    pub unsafe fn compare_exchange_weak(this: *mut Self, __e: *mut i32, __d: i32, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_weak_i32(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_i32,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_isize_0 {
    #[inline]
    pub unsafe fn compare_exchange_weak(this: *mut Self, __e: *mut isize, __d: isize, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_weak_isize(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_isize,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_u8_0 {
    #[inline]
    pub unsafe fn compare_exchange_weak(this: *mut Self, __e: *mut u8, __d: u8, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_weak_u8(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_u8,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_u32_0 {
    #[inline]
    pub unsafe fn compare_exchange_weak(this: *mut Self, __e: *mut u32, __d: u32, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_weak_u32(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_u32,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_usize_0 {
    #[inline]
    pub unsafe fn compare_exchange_weak(this: *mut Self, __e: *mut usize, __d: usize, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_weak_usize(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_usize,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_EnumSet_Flag_u16_0 {
    #[inline]
    pub unsafe fn compare_exchange_weak(
        this: *mut Self,
        __e: *mut EnumSet_Flag_u16,
        __d: EnumSet_Flag_u16,
        __m: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak_EnumSet_Flag_u16(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_EnumSet_Flag_u16,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_e7bb {
    #[inline]
    pub unsafe fn compare_exchange_weak(
        this: *mut Self,
        __e: *mut TaggedPayload_1ede,
        __d: TaggedPayload_1ede,
        __m: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak_1ffd(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_7a3c,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_42d4 {
    #[inline]
    pub unsafe fn compare_exchange_weak(
        this: *mut Self,
        __e: *mut TaggedPayload_c6e9,
        __d: TaggedPayload_c6e9,
        __m: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak_f94f(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_fae3,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_0b20 {
    #[inline]
    pub unsafe fn compare_exchange_weak(
        this: *mut Self,
        __e: *mut TaggedPayload_TrustedPointerTaggingScheme,
        __d: TaggedPayload_TrustedPointerTaggingScheme,
        __m: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak_6856(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_1c13,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_Unit_ptr_0 {
    #[inline]
    pub unsafe fn compare_exchange_weak(
        this: *mut Self,
        __e: *mut *mut ValidateFunctionsStreamingJobData_Unit,
        __d: *mut ValidateFunctionsStreamingJobData_Unit,
        __m: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak_Unit_ptr(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_Unit_ptr,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_WasmDetectedFeatures_0 {
    #[inline]
    pub unsafe fn compare_exchange_weak(
        this: *mut Self,
        __e: *mut WasmDetectedFeatures,
        __d: WasmDetectedFeatures,
        __m: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak_WasmDetectedFeatures(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_WasmDetectedFeatures,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_bool_0 {
    #[inline]
    pub unsafe fn compare_exchange_strong(this: *mut Self, __e: *mut bool, __d: bool, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_strong_bool(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_bool,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_i32_0 {
    #[inline]
    pub unsafe fn compare_exchange_strong(this: *mut Self, __e: *mut i32, __d: i32, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_strong_i32(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_i32,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_usize_0 {
    #[inline]
    pub unsafe fn compare_exchange_strong(this: *mut Self, __e: *mut usize, __d: usize, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_strong_usize(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_usize,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_u16_0 {
    #[inline]
    pub unsafe fn compare_exchange_strong(this: *mut Self, __e: *mut u16, __d: u16, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_strong_u16(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_u16,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_V8StartupState_0 {
    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        __e: *mut V8StartupState,
        __d: V8StartupState,
        __m: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong_V8StartupState(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_V8StartupState,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_Hash_0 {
    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        __e: *mut Name_Hash,
        __d: Name_Hash,
        __m: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong_Hash(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_Hash,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __Cr___atomic_base_FreelistHead_0_a99c2 {
    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        __e: *mut SegmentedTable_f810_FreelistHead,
        __d: SegmentedTable_f810_FreelistHead,
        __m: memory_order,
    ) -> bool {
        __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_7bbd4(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_FreelistHead_a9651,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __Cr___atomic_base_FreelistHead_0_a5c3a {
    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        __e: *mut SegmentedTable_63dc_FreelistHead,
        __d: SegmentedTable_63dc_FreelistHead,
        __m: memory_order,
    ) -> bool {
        __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_72554(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __Cr___atomic_base_FreelistHead_0_f9213 {
    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        __e: *mut SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
        __d: SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
        __m: memory_order,
    ) -> bool {
        __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_f8af6(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_FreelistHead_f6780,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __Cr___atomic_base_FreelistHead_0_e805e {
    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        __e: *mut SegmentedTable_6649_FreelistHead,
        __d: SegmentedTable_6649_FreelistHead,
        __m: memory_order,
    ) -> bool {
        __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_61a54(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __Cr___atomic_base_FreelistHead_0_031f4 {
    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        __e: *mut SegmentedTable_b8f1_FreelistHead,
        __d: SegmentedTable_b8f1_FreelistHead,
        __m: memory_order,
    ) -> bool {
        __Cr___cxx_atomic_compare_exchange_strong_FreelistHead___cxx_atomic_base_impl_FreelistHead_ptr_Freelis_18ed3(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_FreelistHead_3358f,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_42d4 {
    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        __e: *mut TaggedPayload_c6e9,
        __d: TaggedPayload_c6e9,
        __m: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong_215e(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_fae3,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_bool_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a_: __cxx_atomic_impl_bool::new(false) } }
}

impl __atomic_base_const_MachineSignature_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __a_: __cxx_atomic_impl_const_MachineSignature_ptr::new(std::ptr::null::<MachineSignature>()) }
    }
}

impl __atomic_base_const_CanonicalType_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __a_: __cxx_atomic_impl_const_CanonicalType_ptr::new(std::ptr::null::<TypeCanonicalizer_CanonicalType>()),
        }
    }
}

impl __atomic_base_NumberRangeFormatterImpl_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __a_: __cxx_atomic_impl_NumberRangeFormatterImpl_ptr::new(std::ptr::null_mut::<NumberRangeFormatterImpl>()),
        }
    }
}

impl __atomic_base_i32_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a_: __cxx_atomic_impl_i32::new(0) } }
}

impl __atomic_base_u8_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a_: __cxx_atomic_impl_u8::new(0) } }
}

impl __atomic_base_u32_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a_: __cxx_atomic_impl_u32::new(0) } }
}

impl __atomic_base_EnumSet_Flag_u16_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a_: __cxx_atomic_impl_EnumSet_Flag_u16::new(EnumSet_Flag_u16::new()) } }
}

impl __atomic_base_TimeTicks_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a_: __cxx_atomic_impl_TimeTicks::new(TimeTicks::new()) } }
}

impl __atomic_base_BlockVector_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __a_: __cxx_atomic_impl_BlockVector_ptr::new(std::ptr::null_mut::<StringForwardingTable_BlockVector>()) }
    }
}

impl __atomic_base_Segment_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __a_: __cxx_atomic_impl_Segment_ptr::new(
                std::ptr::null_mut::<TypeCanonicalizer_CanonicalTypeVector_Segment>(),
            ),
        }
    }
}

impl __atomic_base_Unit_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __a_: __cxx_atomic_impl_Unit_ptr::new(std::ptr::null_mut::<ValidateFunctionsStreamingJobData_Unit>()) }
    }
}

impl __atomic_base_WasmDetectedFeatures_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __a_: __cxx_atomic_impl_WasmDetectedFeatures::new(WasmDetectedFeatures::new()) }
    }
}

impl __atomic_base_WellKnownImport_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a_: __cxx_atomic_impl_WellKnownImport::new(0) } }
}

impl __atomic_base_void_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a_: __cxx_atomic_impl_void_ptr::new(std::ptr::null_mut::<rt::c_void>()) } }
}

impl __atomic_base_f64_0 {
    #[inline]
    pub unsafe fn new(__d: f64) -> Self { Self { __a_: __cxx_atomic_impl_f64::new(__d) } }
}

impl __atomic_base_atomic_i32_ptr_0 {
    #[inline]
    pub unsafe fn new(__d: *mut atomic_i32) -> Self { Self { __a_: __cxx_atomic_impl_atomic_i32_ptr::new(__d) } }
}

impl __atomic_base_vector_MemoryRange_ptr_0 {
    #[inline]
    pub unsafe fn new(__d: *mut vector_MemoryRange) -> Self {
        Self { __a_: __cxx_atomic_impl_vector_MemoryRange_ptr::new(__d) }
    }
}

impl __atomic_base_u8_ptr_0 {
    #[inline]
    pub unsafe fn new(__d: *mut u8) -> Self { Self { __a_: __cxx_atomic_impl_u8_ptr::new(__d) } }
}

impl __atomic_base_u8_0 {
    #[inline]
    pub unsafe fn new_u8(__d: u8) -> Self { Self { __a_: __cxx_atomic_impl_u8::new(__d) } }
}

impl __atomic_base_u16_0 {
    #[inline]
    pub unsafe fn new(__d: u16) -> Self { Self { __a_: __cxx_atomic_impl_u16::new(__d) } }
}

impl __atomic_base_Priority_0 {
    #[inline]
    pub unsafe fn new(__d: Isolate_Priority) -> Self { Self { __a_: __cxx_atomic_impl_Priority::new(__d) } }
}

impl __atomic_base_MemoryPressureLevel_0 {
    #[inline]
    pub unsafe fn new(__d: MemoryPressureLevel) -> Self {
        Self { __a_: __cxx_atomic_impl_MemoryPressureLevel::new(__d) }
    }
}

impl __atomic_base_ThreadId_0 {
    #[inline]
    pub unsafe fn new(__d: ThreadId) -> Self { Self { __a_: __cxx_atomic_impl_ThreadId::new(__d) } }
}

impl __atomic_base_CoverageMode_0 {
    #[inline]
    pub unsafe fn new(__d: CoverageMode) -> Self { Self { __a_: __cxx_atomic_impl_CoverageMode::new(__d) } }
}

impl __atomic_base_GcState_0 {
    #[inline]
    pub unsafe fn new(__d: ArrayBufferExtension_GcState) -> Self { Self { __a_: __cxx_atomic_impl_GcState::new(__d) } }
}

impl __Cr___atomic_base_Status_0_6cac2 {
    #[inline]
    pub unsafe fn new(__d: ArrayBufferSweeper_SweepingState_Status) -> Self {
        Self { __a_: __Cr___cxx_atomic_impl_Status_c463b::new(__d) }
    }
}

impl __atomic_base_BaseSpace_ptr_0 {
    #[inline]
    pub unsafe fn new(__d: *mut BaseSpace) -> Self { Self { __a_: __cxx_atomic_impl_BaseSpace_ptr::new(__d) } }
}

impl __Cr___atomic_base_Status_0_1fa55 {
    #[inline]
    pub unsafe fn new(__d: Cancelable_Status) -> Self { Self { __a_: __Cr___cxx_atomic_impl_Status_fdfb0::new(__d) } }
}

impl __atomic_base_HeapState_0 {
    #[inline]
    pub unsafe fn new(__d: Heap_HeapState) -> Self { Self { __a_: __cxx_atomic_impl_HeapState::new(__d) } }
}

impl __atomic_base_Isolate_ptr_0 {
    #[inline]
    pub unsafe fn new(__d: *mut Isolate) -> Self { Self { __a_: __cxx_atomic_impl_Isolate_ptr::new(__d) } }
}

impl __atomic_base_EntryStackItem_ptr_0 {
    #[inline]
    pub unsafe fn new(__d: *mut Isolate_EntryStackItem) -> Self {
        Self { __a_: __cxx_atomic_impl_EntryStackItem_ptr::new(__d) }
    }
}

impl __Cr___atomic_base_State_0_be5e6 {
    #[inline]
    pub unsafe fn new(__d: LazyCompileDispatcher_Job_State) -> Self {
        Self { __a_: __Cr___cxx_atomic_impl_State_15fd5::new(__d) }
    }
}

impl __atomic_base_ConcurrentSweepingState_0 {
    #[inline]
    pub unsafe fn new(__d: MutablePage_ConcurrentSweepingState) -> Self {
        Self { __a_: __cxx_atomic_impl_ConcurrentSweepingState::new(__d) }
    }
}

impl __Cr___atomic_base_FreelistHead_0_a99c2 {
    #[inline]
    pub unsafe fn new(__d: SegmentedTable_f810_FreelistHead) -> Self {
        Self { __a_: __Cr___cxx_atomic_impl_FreelistHead_56f30::new(__d) }
    }
}

impl __Cr___atomic_base_FreelistHead_0_a5c3a {
    #[inline]
    pub unsafe fn new(__d: SegmentedTable_63dc_FreelistHead) -> Self {
        Self { __a_: __Cr___cxx_atomic_impl_FreelistHead_29645::new(__d) }
    }
}

impl __Cr___atomic_base_FreelistHead_0_f9213 {
    #[inline]
    pub unsafe fn new(__d: SegmentedTable_JSDispatchEntry_536870912_FreelistHead) -> Self {
        Self { __a_: __Cr___cxx_atomic_impl_FreelistHead_f80d0::new(__d) }
    }
}

impl __Cr___atomic_base_FreelistHead_0_e805e {
    #[inline]
    pub unsafe fn new(__d: SegmentedTable_6649_FreelistHead) -> Self {
        Self { __a_: __Cr___cxx_atomic_impl_FreelistHead_f56fc::new(__d) }
    }
}

impl __Cr___atomic_base_FreelistHead_0_031f4 {
    #[inline]
    pub unsafe fn new(__d: SegmentedTable_b8f1_FreelistHead) -> Self {
        Self { __a_: __Cr___cxx_atomic_impl_FreelistHead_77c8a::new(__d) }
    }
}

impl __Cr___atomic_base_Flags_0_f7ff6 {
    #[inline]
    pub unsafe fn new(__d: SharedFunctionInfo_Flags) -> Self {
        Self { __a_: __Cr___cxx_atomic_impl_Flags_2cf3f::new(__d) }
    }
}

impl __atomic_base_Data_ptr_0 {
    #[inline]
    pub unsafe fn new(__d: *mut StringTable_Data) -> Self { Self { __a_: __cxx_atomic_impl_Data_ptr::new(__d) } }
}

impl __atomic_base_WasmCode_ptr_0 {
    #[inline]
    pub unsafe fn new(__d: *mut WasmCode) -> Self { Self { __a_: __cxx_atomic_impl_WasmCode_ptr::new(__d) } }
}

impl __atomic_base_WasmDetectedFeatures_0 {
    #[inline]
    pub unsafe fn new_WasmDetectedFeatures(__d: WasmDetectedFeatures) -> Self {
        Self { __a_: __cxx_atomic_impl_WasmDetectedFeatures::new(__d) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_i16_1 {
    pub base: __atomic_base_i16_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_i8_1 {
    pub base: __atomic_base_i8_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_u16_1 {
    pub base: __atomic_base_u16_0,
}

impl __atomic_base_i32_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_i32_0::new() } }
}

impl __atomic_base_u8_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_u8_0::new() } }
}

impl __atomic_base_u32_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_u32_0::new() } }
}

impl __atomic_base_u8_1 {
    #[inline]
    pub unsafe fn new_u8(__d: u8) -> Self { Self { base: __atomic_base_u8_0::new_u8(__d) } }
}

impl __atomic_base_u16_1 {
    #[inline]
    pub unsafe fn new(__d: u16) -> Self { Self { base: __atomic_base_u16_0::new(__d) } }
}

impl __atomic_base_isize_1 {
    #[inline]
    pub unsafe fn fetch_add(this: *mut Self, __op: isize, __m: memory_order) -> isize {
        __cxx_atomic_fetch_add_isize(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_isize, __op, __m)
    }
}

impl __atomic_base_u32_1 {
    #[inline]
    pub unsafe fn fetch_add(this: *mut Self, __op: u32, __m: memory_order) -> u32 {
        __cxx_atomic_fetch_add_u32(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_u32, __op, __m)
    }
}

impl __atomic_base_isize_1 {
    #[inline]
    pub unsafe fn fetch_sub(this: *mut Self, __op: isize, __m: memory_order) -> isize {
        __cxx_atomic_fetch_sub_isize(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_isize, __op, __m)
    }
}

impl __atomic_base_u32_1 {
    #[inline]
    pub unsafe fn fetch_sub(this: *mut Self, __op: u32, __m: memory_order) -> u32 {
        __cxx_atomic_fetch_sub_u32(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_u32, __op, __m)
    }
}

impl __atomic_base_isize_1 {
    #[inline]
    pub unsafe fn fetch_and(this: *mut Self, __op: isize, __m: memory_order) -> isize {
        __cxx_atomic_fetch_and_isize(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_isize, __op, __m)
    }
}

impl __atomic_base_u8_1 {
    #[inline]
    pub unsafe fn fetch_and(this: *mut Self, __op: u8, __m: memory_order) -> u8 {
        __cxx_atomic_fetch_and_u8(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_u8, __op, __m)
    }
}

impl __atomic_base_u32_1 {
    #[inline]
    pub unsafe fn fetch_and(this: *mut Self, __op: u32, __m: memory_order) -> u32 {
        __cxx_atomic_fetch_and_u32(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_u32, __op, __m)
    }
}

impl __atomic_base_isize_1 {
    #[inline]
    pub unsafe fn fetch_or(this: *mut Self, __op: isize, __m: memory_order) -> isize {
        __cxx_atomic_fetch_or_isize(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_isize, __op, __m)
    }
}

impl __atomic_base_u8_1 {
    #[inline]
    pub unsafe fn fetch_or(this: *mut Self, __op: u8, __m: memory_order) -> u8 {
        __cxx_atomic_fetch_or_u8(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_u8, __op, __m)
    }
}

impl __atomic_base_u32_1 {
    #[inline]
    pub unsafe fn fetch_or(this: *mut Self, __op: u32, __m: memory_order) -> u32 {
        __cxx_atomic_fetch_or_u32(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_u32, __op, __m)
    }
}

impl __atomic_base_isize_1 {
    #[inline]
    pub unsafe fn fetch_xor(this: *mut Self, __op: isize, __m: memory_order) -> isize {
        __cxx_atomic_fetch_xor_isize(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_isize, __op, __m)
    }
}

impl __atomic_base_i32_1 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> i32 { Self::fetch_add(this, 1, memory_order_seq_cst) }
}

impl __atomic_base_u32_1 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> u32 { Self::fetch_add(this, 1, memory_order_seq_cst) }
}

impl __atomic_base_usize_1 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> usize { Self::fetch_add(this, 1, memory_order_seq_cst) }

    #[inline]
    pub unsafe fn op_post_dec(this: *mut Self, p1: i32) -> usize { Self::fetch_sub(this, 1, memory_order_seq_cst) }
}

impl __atomic_base_i32_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> i32 { Self::fetch_add(this, 1, memory_order_seq_cst).wrapping_add(1) }
}

impl __atomic_base_u32_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> u32 { Self::fetch_add(this, 1, memory_order_seq_cst).wrapping_add(1) }
}

impl __atomic_base_usize_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> usize { Self::fetch_add(this, 1, memory_order_seq_cst).wrapping_add(1) }
}

impl __atomic_base_i32_1 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> i32 { Self::fetch_sub(this, 1, memory_order_seq_cst).wrapping_sub(1) }
}

impl __atomic_base_usize_1 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> usize { Self::fetch_sub(this, 1, memory_order_seq_cst).wrapping_sub(1) }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __op: usize) -> usize {
        Self::fetch_add(this, __op, memory_order_seq_cst).wrapping_add(__op)
    }

    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, __op: usize) -> usize {
        Self::fetch_sub(this, __op, memory_order_seq_cst).wrapping_sub(__op)
    }
}

impl __atomic_base_u8_1 {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, __op: u8) -> u8 {
        Self::fetch_and(this, __op, memory_order_seq_cst) & __op
    }

    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, __op: u8) -> u8 {
        Self::fetch_or(this, __op, memory_order_seq_cst) | __op
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_i16 {
    pub base: __atomic_base_i16_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_i8 {
    pub base: __atomic_base_i8_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_u16 {
    pub base: __atomic_base_u16_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_Priority {
    pub base: __atomic_base_Priority_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_MemoryPressureLevel {
    pub base: __atomic_base_MemoryPressureLevel_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_EnumSet_Flag_u16 {
    pub base: __atomic_base_EnumSet_Flag_u16_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_ThreadId {
    pub base: __atomic_base_ThreadId_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_TimeTicks {
    pub base: __atomic_base_TimeTicks_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_CoverageMode {
    pub base: __atomic_base_CoverageMode_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_V8StartupState {
    pub base: __atomic_base_V8StartupState_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_GcState {
    pub base: __atomic_base_GcState_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_Status_cb553 {
    pub base: __Cr___atomic_base_Status_0_6cac2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_Status_6fb18 {
    pub base: __Cr___atomic_base_Status_0_1fa55,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_State_9614d {
    pub base: __Cr___atomic_base_State_0_606e5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_Flags_4cf41 {
    pub base: __Cr___atomic_base_Flags_0_a245a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_BitsEx {
    pub base: __atomic_base_BitsEx_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_Flags_3ab3e {
    pub base: __Cr___atomic_base_Flags_0_bec3c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_HeapState {
    pub base: __atomic_base_HeapState_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_Bits_3ea7b {
    pub base: __Cr___atomic_base_Bits_0_0f223,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_Bits_2f9d3 {
    pub base: __Cr___atomic_base_Bits_0_6f306,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_State_15c61 {
    pub base: __Cr___atomic_base_State_0_be5e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_Bits1 {
    pub base: __atomic_base_Bits1_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_Bits3 {
    pub base: __atomic_base_Bits3_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_ConcurrentSweepingState {
    pub base: __atomic_base_ConcurrentSweepingState_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_Hash {
    pub base: __atomic_base_Hash_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_Flags_ce1b4 {
    pub base: __Cr___atomic_base_Flags_0_34f59,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_FreelistHead_6f2f9 {
    pub base: __Cr___atomic_base_FreelistHead_0_a99c2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_FreelistHead_0e9c1 {
    pub base: __Cr___atomic_base_FreelistHead_0_a5c3a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_FreelistHead_5eed6 {
    pub base: __Cr___atomic_base_FreelistHead_0_f9213,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_FreelistHead_8cadf {
    pub base: __Cr___atomic_base_FreelistHead_0_e805e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_FreelistHead_69598 {
    pub base: __Cr___atomic_base_FreelistHead_0_031f4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_Flags_fcb00 {
    pub base: __Cr___atomic_base_Flags_0_f7ff6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_e0bc {
    pub base: __atomic_base_e7bb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_26d2 {
    pub base: __atomic_base_42d4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_c8a1 {
    pub base: __atomic_base_0b20,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_WasmDetectedFeatures {
    pub base: __atomic_base_WasmDetectedFeatures_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_WellKnownImport {
    pub base: __atomic_base_WellKnownImport_0,
}

impl atomic_bool {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_bool_0::new() } }
}

impl atomic_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_i32_1::new() } }
}

impl atomic_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_u8_1::new() } }
}

impl atomic_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_u32_1::new() } }
}

impl atomic_EnumSet_Flag_u16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_EnumSet_Flag_u16_0::new() } }
}

impl atomic_TimeTicks {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_TimeTicks_0::new() } }
}

impl atomic_WasmDetectedFeatures {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_WasmDetectedFeatures_0::new() } }
}

impl atomic_WellKnownImport {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_WellKnownImport_0::new() } }
}

impl atomic_u8 {
    #[inline]
    pub unsafe fn new_u8(__d: u8) -> Self { Self { base: __atomic_base_u8_1::new_u8(__d) } }
}

impl atomic_u16 {
    #[inline]
    pub unsafe fn new(__d: u16) -> Self { Self { base: __atomic_base_u16_1::new(__d) } }
}

impl atomic_Priority {
    #[inline]
    pub unsafe fn new(__d: Isolate_Priority) -> Self { Self { base: __atomic_base_Priority_0::new(__d) } }
}

impl atomic_MemoryPressureLevel {
    #[inline]
    pub unsafe fn new(__d: MemoryPressureLevel) -> Self { Self { base: __atomic_base_MemoryPressureLevel_0::new(__d) } }
}

impl atomic_ThreadId {
    #[inline]
    pub unsafe fn new(__d: ThreadId) -> Self { Self { base: __atomic_base_ThreadId_0::new(__d) } }
}

impl atomic_CoverageMode {
    #[inline]
    pub unsafe fn new(__d: CoverageMode) -> Self { Self { base: __atomic_base_CoverageMode_0::new(__d) } }
}

impl atomic_GcState {
    #[inline]
    pub unsafe fn new(__d: ArrayBufferExtension_GcState) -> Self { Self { base: __atomic_base_GcState_0::new(__d) } }
}

impl __Cr_atomic_Status_cb553 {
    #[inline]
    pub unsafe fn new(__d: ArrayBufferSweeper_SweepingState_Status) -> Self {
        Self { base: __Cr___atomic_base_Status_0_6cac2::new(__d) }
    }
}

impl __Cr_atomic_Status_6fb18 {
    #[inline]
    pub unsafe fn new(__d: Cancelable_Status) -> Self { Self { base: __Cr___atomic_base_Status_0_1fa55::new(__d) } }
}

impl atomic_HeapState {
    #[inline]
    pub unsafe fn new(__d: Heap_HeapState) -> Self { Self { base: __atomic_base_HeapState_0::new(__d) } }
}

impl __Cr_atomic_State_15c61 {
    #[inline]
    pub unsafe fn new(__d: LazyCompileDispatcher_Job_State) -> Self {
        Self { base: __Cr___atomic_base_State_0_be5e6::new(__d) }
    }
}

impl atomic_ConcurrentSweepingState {
    #[inline]
    pub unsafe fn new(__d: MutablePage_ConcurrentSweepingState) -> Self {
        Self { base: __atomic_base_ConcurrentSweepingState_0::new(__d) }
    }
}

impl __Cr_atomic_FreelistHead_6f2f9 {
    #[inline]
    pub unsafe fn new(__d: SegmentedTable_f810_FreelistHead) -> Self {
        Self { base: __Cr___atomic_base_FreelistHead_0_a99c2::new(__d) }
    }
}

impl __Cr_atomic_FreelistHead_0e9c1 {
    #[inline]
    pub unsafe fn new(__d: SegmentedTable_63dc_FreelistHead) -> Self {
        Self { base: __Cr___atomic_base_FreelistHead_0_a5c3a::new(__d) }
    }
}

impl __Cr_atomic_FreelistHead_5eed6 {
    #[inline]
    pub unsafe fn new(__d: SegmentedTable_JSDispatchEntry_536870912_FreelistHead) -> Self {
        Self { base: __Cr___atomic_base_FreelistHead_0_f9213::new(__d) }
    }
}

impl __Cr_atomic_FreelistHead_8cadf {
    #[inline]
    pub unsafe fn new(__d: SegmentedTable_6649_FreelistHead) -> Self {
        Self { base: __Cr___atomic_base_FreelistHead_0_e805e::new(__d) }
    }
}

impl __Cr_atomic_FreelistHead_69598 {
    #[inline]
    pub unsafe fn new(__d: SegmentedTable_b8f1_FreelistHead) -> Self {
        Self { base: __Cr___atomic_base_FreelistHead_0_031f4::new(__d) }
    }
}

impl __Cr_atomic_Flags_fcb00 {
    #[inline]
    pub unsafe fn new(__d: SharedFunctionInfo_Flags) -> Self {
        Self { base: __Cr___atomic_base_Flags_0_f7ff6::new(__d) }
    }
}

impl atomic_WasmDetectedFeatures {
    #[inline]
    pub unsafe fn new_WasmDetectedFeatures(__d: WasmDetectedFeatures) -> Self {
        Self { base: __atomic_base_WasmDetectedFeatures_0::new_WasmDetectedFeatures(__d) }
    }
}

impl atomic_isize {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: isize) -> isize {
        __atomic_base_isize_0::store(this as *mut __atomic_base_isize_0, __d, memory_order_seq_cst);
        __d
    }
}

impl atomic_u32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: u32) -> u32 {
        __atomic_base_u32_0::store(this as *mut __atomic_base_u32_0, __d, memory_order_seq_cst);
        __d
    }
}

impl atomic_usize {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: usize) -> usize {
        __atomic_base_usize_0::store(this as *mut __atomic_base_usize_0, __d, memory_order_seq_cst);
        __d
    }
}

impl atomic_Priority {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: Isolate_Priority) -> Isolate_Priority {
        __atomic_base_Priority_0::store(this as *mut __atomic_base_Priority_0, __d, memory_order_seq_cst);
        __d
    }
}

impl atomic_ThreadId {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: ThreadId) -> ThreadId {
        __atomic_base_ThreadId_0::store(this as *mut __atomic_base_ThreadId_0, __d, memory_order_seq_cst);
        __d
    }
}

impl __Cr_atomic_State_15c61 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: LazyCompileDispatcher_Job_State) -> LazyCompileDispatcher_Job_State {
        __Cr___atomic_base_State_0_be5e6::store(
            this as *mut __Cr___atomic_base_State_0_be5e6,
            __d,
            memory_order_seq_cst,
        );
        __d
    }
}

impl atomic_ConcurrentSweepingState {
    #[inline]
    pub unsafe fn op_assign(
        this: *mut Self,
        __d: MutablePage_ConcurrentSweepingState,
    ) -> MutablePage_ConcurrentSweepingState {
        __atomic_base_ConcurrentSweepingState_0::store(
            this as *mut __atomic_base_ConcurrentSweepingState_0,
            __d,
            memory_order_seq_cst,
        );
        __d
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_const_u8_ptr {
    pub base: __atomic_base_const_u8_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_const_MachineSignature_ptr {
    pub base: __atomic_base_const_MachineSignature_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_const_CanonicalType_ptr {
    pub base: __atomic_base_const_CanonicalType_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_NumberRangeFormatterImpl_ptr {
    pub base: __atomic_base_NumberRangeFormatterImpl_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_atomic_i32_ptr {
    pub base: __atomic_base_atomic_i32_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_vector_MemoryRange_ptr {
    pub base: __atomic_base_vector_MemoryRange_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_u8_ptr {
    pub base: __atomic_base_u8_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_BaseSpace_ptr {
    pub base: __atomic_base_BaseSpace_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_Isolate_ptr {
    pub base: __atomic_base_Isolate_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_EntryStackItem_ptr {
    pub base: __atomic_base_EntryStackItem_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_BlockVector_ptr {
    pub base: __atomic_base_BlockVector_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_Data_ptr {
    pub base: __atomic_base_Data_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_Segment_ptr {
    pub base: __atomic_base_Segment_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_Unit_ptr {
    pub base: __atomic_base_Unit_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_WasmCode_ptr {
    pub base: __atomic_base_WasmCode_ptr_0,
}

impl atomic_const_MachineSignature_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_const_MachineSignature_ptr_0::new() } }
}

impl atomic_const_CanonicalType_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_const_CanonicalType_ptr_0::new() } }
}

impl atomic_NumberRangeFormatterImpl_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_NumberRangeFormatterImpl_ptr_0::new() } }
}

impl atomic_BlockVector_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_BlockVector_ptr_0::new() } }
}

impl atomic_Segment_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_Segment_ptr_0::new() } }
}

impl atomic_Unit_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_Unit_ptr_0::new() } }
}

impl atomic_void_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_void_ptr_0::new() } }
}

impl atomic_atomic_i32_ptr {
    #[inline]
    pub unsafe fn new(__d: *mut atomic_i32) -> Self { Self { base: __atomic_base_atomic_i32_ptr_0::new(__d) } }
}

impl atomic_vector_MemoryRange_ptr {
    #[inline]
    pub unsafe fn new(__d: *mut vector_MemoryRange) -> Self {
        Self { base: __atomic_base_vector_MemoryRange_ptr_0::new(__d) }
    }
}

impl atomic_u8_ptr {
    #[inline]
    pub unsafe fn new(__d: *mut u8) -> Self { Self { base: __atomic_base_u8_ptr_0::new(__d) } }
}

impl atomic_BaseSpace_ptr {
    #[inline]
    pub unsafe fn new(__d: *mut BaseSpace) -> Self { Self { base: __atomic_base_BaseSpace_ptr_0::new(__d) } }
}

impl atomic_Isolate_ptr {
    #[inline]
    pub unsafe fn new(__d: *mut Isolate) -> Self { Self { base: __atomic_base_Isolate_ptr_0::new(__d) } }
}

impl atomic_EntryStackItem_ptr {
    #[inline]
    pub unsafe fn new(__d: *mut Isolate_EntryStackItem) -> Self {
        Self { base: __atomic_base_EntryStackItem_ptr_0::new(__d) }
    }
}

impl atomic_Data_ptr {
    #[inline]
    pub unsafe fn new(__d: *mut StringTable_Data) -> Self { Self { base: __atomic_base_Data_ptr_0::new(__d) } }
}

impl atomic_WasmCode_ptr {
    #[inline]
    pub unsafe fn new(__d: *mut WasmCode) -> Self { Self { base: __atomic_base_WasmCode_ptr_0::new(__d) } }
}

impl atomic_const_MachineSignature_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: *const MachineSignature) -> *const MachineSignature {
        __atomic_base_const_MachineSignature_ptr_0::store(
            this as *mut __atomic_base_const_MachineSignature_ptr_0,
            __d,
            memory_order_seq_cst,
        );
        __d
    }
}

impl atomic_BaseSpace_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: *mut BaseSpace) -> *mut BaseSpace {
        __atomic_base_BaseSpace_ptr_0::store(this as *mut __atomic_base_BaseSpace_ptr_0, __d, memory_order_seq_cst);
        __d
    }
}

impl atomic_EntryStackItem_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: *mut Isolate_EntryStackItem) -> *mut Isolate_EntryStackItem {
        __atomic_base_EntryStackItem_ptr_0::store(
            this as *mut __atomic_base_EntryStackItem_ptr_0,
            __d,
            memory_order_seq_cst,
        );
        __d
    }
}

impl atomic_void_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: *mut rt::c_void) -> *mut rt::c_void {
        __atomic_base_void_ptr_0::store(this as *mut __atomic_base_void_ptr_0, __d, memory_order_seq_cst);
        __d
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_f64 {
    pub base: __atomic_base_f64_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_f32 {
    pub base: __atomic_base_f32_0,
}

impl atomic_f64 {
    #[inline]
    pub unsafe fn new(__d: f64) -> Self { Self { base: __atomic_base_f64_0::new(__d) } }
}

pub unsafe fn atomic_store_isize(__o: *mut atomic_isize, __d: isize) {
    __atomic_base_isize_0::store(&raw mut (*__o).base.base, __d, memory_order_seq_cst);
}

pub unsafe fn atomic_load_isize(__o: *const atomic_isize) -> isize {
    __atomic_base_isize_0::load(&raw const (*__o).base.base, memory_order_seq_cst)
}

pub unsafe fn atomic_load_explicit_usize(__o: *const atomic_usize, __m: memory_order) -> usize {
    __atomic_base_usize_0::load(&raw const (*__o).base.base, __m)
}

pub unsafe fn atomic_exchange_isize(__o: *mut atomic_isize, __d: isize) -> isize {
    __atomic_base_isize_0::exchange(&raw mut (*__o).base.base, __d, memory_order_seq_cst)
}

pub unsafe fn atomic_compare_exchange_strong_usize(__o: *mut atomic_usize, __e: *mut usize, __d: usize) -> bool {
    __atomic_base_usize_0::compare_exchange_strong(&raw mut (*__o).base.base, __e, __d, memory_order_seq_cst)
}

pub unsafe fn atomic_fetch_add_isize(__o: *mut atomic_isize, __op: isize) -> isize {
    __atomic_base_isize_1::fetch_add(__o as *mut __atomic_base_isize_1, __op, memory_order_seq_cst)
}

pub unsafe fn atomic_fetch_sub_isize(__o: *mut atomic_isize, __op: isize) -> isize {
    __atomic_base_isize_1::fetch_sub(__o as *mut __atomic_base_isize_1, __op, memory_order_seq_cst)
}

pub unsafe fn atomic_fetch_and_isize_0(__o: *mut atomic_isize, __op: isize) -> isize {
    __atomic_base_isize_1::fetch_and(__o as *mut __atomic_base_isize_1, __op, memory_order_seq_cst)
}

pub unsafe fn atomic_fetch_or_isize_0(__o: *mut atomic_isize, __op: isize) -> isize {
    __atomic_base_isize_1::fetch_or(__o as *mut __atomic_base_isize_1, __op, memory_order_seq_cst)
}

pub unsafe fn atomic_fetch_xor_isize_0(__o: *mut atomic_isize, __op: isize) -> isize {
    __atomic_base_isize_1::fetch_xor(__o as *mut __atomic_base_isize_1, __op, memory_order_seq_cst)
}
