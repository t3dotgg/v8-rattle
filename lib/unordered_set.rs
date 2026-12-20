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

use crate::include::v8_platform::TracingController_TraceStateObserver;
use crate::lib::__functional::hash::{__Cr_hash_1c9ed, __Cr_hash_27b25};
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::{
    __Cr___hash_table_761e3, __hash_const_iterator, __hash_const_iterator___hash_node_i32_void_ptr_ptr,
    __hash_const_iterator___hash_node_usize_void_ptr_ptr, __hash_node, __hash_node_destructor, __hash_table_4119,
    __hash_table_const_i8_ptr_b7fa, __hash_table_i32_hash_i32_f592, __hash_table_i32_ptr_d7c2,
    __hash_table_isize_hash_isize_63fe, __hash_table_string_e946, __hash_table_u32_hash_u32_9f31,
    __hash_table_usize_hash_usize_091a, __hash_table_void_ptr_8737,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_b539b;
use crate::lib::__utility::pair::pair;
use crate::lib::string::{hash_string, string};
use crate::src::base::hashing::hash;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Identifier, Statement};
#[cfg(feature = "redline")]
use crate::lib::__hash_table::{__hash_table_Statement_ptr_1078, __hash_table_ecbd, __hash_table_fb29};
#[cfg(feature = "redline")]
use crate::lib::__vector::vector::__Cr_vector_Statement_ptr_35b77;
#[cfg(feature = "shell")]
use crate::lib::__functional::operations::equal_to_shared_ptr_Worker;
#[cfg(feature = "shell")]
use crate::lib::__hash_table::{__hash_table_6f07, __hash_table_d8ad};
#[cfg(feature = "shell")]
use crate::lib::__memory::allocator::allocator_shared_ptr_Worker;
#[cfg(feature = "shell")]
use crate::lib::__memory::shared_ptr::hash_shared_ptr_Worker;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{DynamicImportData, Worker};
#[cfg(feature = "torque_base")]
use crate::lib::__hash_table::{
    __hash_table_6a05, __hash_table_Block_ptr_6073, __hash_table_UnionType_132e, __hash_table_const_Macro_ptr_58cf,
    __hash_table_d3ae,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::Macro;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{BuiltinPointerType, ClassType, UnionType};
#[cfg(feature = "unittests")]
use crate::lib::__hash_table::{
    __hash_table_1023, __hash_table_1a75, __hash_table_92d1, __hash_table_OpIndex_a08c, __hash_table_ccf1,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockJobHandle;
#[cfg(feature = "v8")]
use crate::lib::__functional::operations::{
    equal_to_Tagged_NativeContext, equal_to_Tagged_SourceTextModule, equal_to_shared_ptr_EvaluateCallback,
    equal_to_shared_ptr_WasmWrapperHandle,
};
#[cfg(feature = "v8")]
use crate::lib::__hash_table::{
    __Cr___hash_table_51e7d, __hash_table_0965, __hash_table_1a95, __hash_table_2f5b, __hash_table_3152,
    __hash_table_364f, __hash_table_5439, __hash_table_5b9a, __hash_table_7358, __hash_table_9c60, __hash_table_9cb6,
    __hash_table_CanonicalGroup_c1c1, __hash_table_CodeEntry_ptr_0766, __hash_table_Handle_Module_e919,
    __hash_table_Handle_String__5826, __hash_table_Handle_String__624d, __hash_table_Isolate_ptr_f61a,
    __hash_table_NativeModule_ptr_3da6, __hash_table_Node_ptr_1960, __hash_table_Node_ptr_5837,
    __hash_table_Node_ptr_ad7a, __hash_table_OpIndex_66dc, __hash_table_String16_63bc, __hash_table_Tagged_Object_07b9,
    __hash_table_WasmCode_ptr_03fe, __hash_table_WeakPtr_ptr_2fcb, __hash_table_a359, __hash_table_a9f8,
    __hash_table_b25b, __hash_table_b6d8, __hash_table_c84c, __hash_table_const_Zone_ptr_c1a8, __hash_table_ea49,
    __hash_table_ff8a,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::{
    allocator_Tagged_NativeContext, allocator_shared_ptr_EvaluateCallback, allocator_shared_ptr_WasmWrapperHandle,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::shared_ptr::{hash_shared_ptr_EvaluateCallback, hash_shared_ptr_WasmWrapperHandle};
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::pair_d290;
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::{
    CompilationDependencies_CompilationDependencyEqual, CompilationDependencies_CompilationDependencyHash,
    CompilationDependency,
};
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis_reducer::{NodeHashCache_NodeEquals, NodeHashCache_NodeHashCode};
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::Operation;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{Handle, Handle_equal_to, Handle_hash};
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::{MemoryChunk, hash_const_MemoryChunk_ptr};
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::EvaluateCallback;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::{String16, hash_String16};
#[cfg(feature = "v8")]
use crate::src::logging::log::EnumerateCompiledFunctions_Lambda_2173;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::module::{Module, ModuleHandleEqual, ModuleHandleHash, Module_Hash};
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object_Hasher, Object_KeyEqualSafe};
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{SourceTextModule, StringHandleEqual, StringHandleHash};
#[cfg(feature = "v8")]
use crate::src::objects::string::String_;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntry_Equals, CodeEntry_Hasher};
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalGroup, TypeCanonicalizer_CanonicalSingletonGroup};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::CanonicalTypeIndex;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneAllocator_Tagged_SourceTextModule};
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::DomainDispatcher_WeakPtr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set<_Value, _Hash, _Pred, _Alloc, T> {
    pub __table_: T,
    pub _of: std::marker::PhantomData<(_Value, _Hash, _Pred, _Alloc)>,
}

pub type unordered_set_const_i8_ptr = unordered_set<
    *const i8,
    __Cr_hash_1c9ed<*const i8>,
    __Cr_equal_to_7c429<*const i8>,
    allocator<*const i8>,
    __hash_table_const_i8_ptr_b7fa,
>;

#[cfg(feature = "redline")]
pub type unordered_set_const_Identifier_ptr = unordered_set<
    *const Identifier,
    __Cr_hash_1c9ed<*const Identifier>,
    __Cr_equal_to_7c429<*const Identifier>,
    allocator<*const Identifier>,
    __hash_table_fb29,
>;

#[cfg(feature = "unittests")]
pub type unordered_set_const_HeapEntry_ptr = unordered_set<
    *const HeapEntry,
    __Cr_hash_1c9ed<*const HeapEntry>,
    __Cr_equal_to_7c429<*const HeapEntry>,
    allocator<*const HeapEntry>,
    __hash_table_92d1,
>;

#[cfg(feature = "v8")]
pub type unordered_set_c981 = unordered_set<
    *const MemoryChunk,
    hash_const_MemoryChunk_ptr,
    __Cr_equal_to_7c429<*const MemoryChunk>,
    allocator<*const MemoryChunk>,
    __hash_table_a9f8,
>;

#[cfg(feature = "v8")]
pub type unordered_set_const_Zone_ptr = unordered_set<
    *const Zone,
    __Cr_hash_1c9ed<*const Zone>,
    __Cr_equal_to_7c429<*const Zone>,
    allocator<*const Zone>,
    __hash_table_const_Zone_ptr_c1a8,
>;

#[cfg(feature = "v8")]
pub type unordered_set_d5ea = unordered_set<
    *const CompilationDependency,
    CompilationDependencies_CompilationDependencyHash,
    CompilationDependencies_CompilationDependencyEqual,
    ZoneAllocator<*const CompilationDependency>,
    __hash_table_ff8a,
>;

#[cfg(feature = "v8")]
pub type unordered_set_2766 = unordered_set<
    *const Operation,
    hash<*const Operation>,
    __Cr_equal_to_7c429<*const Operation>,
    ZoneAllocator<*const Operation>,
    __hash_table_5b9a,
>;

#[cfg(feature = "v8")]
pub type unordered_set_const_BasicBlock_ptr = unordered_set<
    *const BasicBlock,
    __Cr_hash_1c9ed<*const BasicBlock>,
    __Cr_equal_to_7c429<*const BasicBlock>,
    allocator<*const BasicBlock>,
    __hash_table_ea49,
>;

#[cfg(feature = "v8")]
pub type unordered_set_const_DeoptFrame_ptr = unordered_set<
    *const DeoptFrame,
    __Cr_hash_1c9ed<*const DeoptFrame>,
    __Cr_equal_to_7c429<*const DeoptFrame>,
    allocator<*const DeoptFrame>,
    __hash_table_3152,
>;

#[cfg(feature = "v8")]
pub type unordered_set_const_VirtualObject_ptr = unordered_set<
    *const VirtualObject,
    __Cr_hash_1c9ed<*const VirtualObject>,
    __Cr_equal_to_7c429<*const VirtualObject>,
    allocator<*const VirtualObject>,
    __hash_table_b6d8,
>;

#[cfg(feature = "torque_base")]
pub type unordered_set_const_ClassType_ptr = unordered_set<
    *const ClassType,
    __Cr_hash_1c9ed<*const ClassType>,
    __Cr_equal_to_7c429<*const ClassType>,
    allocator<*const ClassType>,
    __hash_table_6a05,
>;

#[cfg(feature = "torque_base")]
pub type unordered_set_const_Macro_ptr = unordered_set<
    *const Macro,
    __Cr_hash_1c9ed<*const Macro>,
    __Cr_equal_to_7c429<*const Macro>,
    allocator<*const Macro>,
    __hash_table_const_Macro_ptr_58cf,
>;

pub type unordered_set_i32_ptr = unordered_set<
    *mut i32,
    __Cr_hash_1c9ed<*mut i32>,
    __Cr_equal_to_7c429<*mut i32>,
    allocator<*mut i32>,
    __hash_table_i32_ptr_d7c2,
>;

pub type unordered_set_i32 =
    unordered_set<i32, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>, allocator<i32>, __hash_table_i32_hash_i32_f592>;

pub type unordered_set_isize = unordered_set<
    isize,
    __Cr_hash_27b25<isize>,
    __Cr_equal_to_7c429<isize>,
    allocator<isize>,
    __hash_table_isize_hash_isize_63fe,
>;

#[cfg(feature = "redline")]
pub type unordered_set_Statement_ptr = unordered_set<
    *mut Statement,
    __Cr_hash_1c9ed<*mut Statement>,
    __Cr_equal_to_7c429<*mut Statement>,
    allocator<*mut Statement>,
    __hash_table_Statement_ptr_1078,
>;

#[cfg(feature = "v8")]
pub type unordered_set_b965 = unordered_set<
    pair_d290,
    EnumerateCompiledFunctions_Lambda_2173,
    __Cr_equal_to_7c429<pair_d290>,
    allocator<pair_d290>,
    __hash_table_5439,
>;

#[cfg(feature = "shell")]
pub type unordered_set_shared_ptr_Worker = unordered_set<
    shared_ptr<Worker, *mut Worker>,
    hash_shared_ptr_Worker,
    equal_to_shared_ptr_Worker,
    allocator_shared_ptr_Worker,
    __hash_table_6f07,
>;

#[cfg(feature = "v8")]
pub type unordered_set_shared_ptr_WasmWrapperHandle = unordered_set<
    shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    hash_shared_ptr_WasmWrapperHandle,
    equal_to_shared_ptr_WasmWrapperHandle,
    allocator_shared_ptr_WasmWrapperHandle,
    __hash_table_7358,
>;

#[cfg(feature = "v8")]
pub type unordered_set_shared_ptr_EvaluateCallback = unordered_set<
    shared_ptr<EvaluateCallback, *mut EvaluateCallback>,
    hash_shared_ptr_EvaluateCallback,
    equal_to_shared_ptr_EvaluateCallback,
    allocator_shared_ptr_EvaluateCallback,
    __hash_table_9c60,
>;

pub type unordered_set_string =
    unordered_set<string, hash_string, __Cr_equal_to_7c429<string>, allocator<string>, __hash_table_string_e946>;

impl rt::Destroy for unordered_set_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_string) { unordered_set_string::__Cr_dtor_00d49(this) }
}

#[cfg(feature = "redline")]
pub type unordered_set_vector_Statement_ptr_ptr = unordered_set<
    *mut __Cr_vector_Statement_ptr_35b77,
    __Cr_hash_1c9ed<*mut __Cr_vector_Statement_ptr_35b77>,
    __Cr_equal_to_7c429<*mut __Cr_vector_Statement_ptr_35b77>,
    allocator<*mut __Cr_vector_Statement_ptr_35b77>,
    __hash_table_ecbd,
>;

pub type unordered_set_u32 =
    unordered_set<u32, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>, allocator<u32>, __hash_table_u32_hash_u32_9f31>;

pub type unordered_set_usize = unordered_set<
    usize,
    __Cr_hash_27b25<usize>,
    __Cr_equal_to_7c429<usize>,
    allocator<usize>,
    __hash_table_usize_hash_usize_091a,
>;

impl rt::Destroy for unordered_set_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_usize) { unordered_set_usize::__Cr_dtor_eee2f(this) }
}

#[cfg(feature = "shell")]
pub type unordered_set_DynamicImportData_ptr = unordered_set<
    *mut DynamicImportData,
    __Cr_hash_1c9ed<*mut DynamicImportData>,
    __Cr_equal_to_7c429<*mut DynamicImportData>,
    allocator<*mut DynamicImportData>,
    __hash_table_d8ad,
>;

pub type unordered_set_TraceStateObserver_ptr = unordered_set<
    *mut TracingController_TraceStateObserver,
    __Cr_hash_1c9ed<*mut TracingController_TraceStateObserver>,
    __Cr_equal_to_7c429<*mut TracingController_TraceStateObserver>,
    allocator<*mut TracingController_TraceStateObserver>,
    __hash_table_4119,
>;

#[cfg(feature = "v8")]
pub type unordered_set_AllocationObserver_ptr = unordered_set<
    *mut AllocationObserver,
    __Cr_hash_1c9ed<*mut AllocationObserver>,
    __Cr_equal_to_7c429<*mut AllocationObserver>,
    allocator<*mut AllocationObserver>,
    __hash_table_c84c,
>;

#[cfg(feature = "v8")]
pub type unordered_set_CodeEntry_ptr_Hasher_Equals = unordered_set<
    *mut CodeEntry,
    CodeEntry_Hasher,
    CodeEntry_Equals,
    allocator<*mut CodeEntry>,
    __hash_table_CodeEntry_ptr_0766,
>;

#[cfg(feature = "v8")]
pub type unordered_set_Handle_HeapObject_hash_equal_to = unordered_set<
    Handle<HeapObject>,
    Handle_hash<HeapObject>,
    Handle_equal_to<HeapObject>,
    allocator<Handle<HeapObject>>,
    __hash_table_b25b,
>;

#[cfg(feature = "v8")]
pub type unordered_set_Handle_Module_a8af = unordered_set<
    Handle<Module>,
    ModuleHandleHash,
    ModuleHandleEqual,
    ZoneAllocator<Handle<Module>>,
    __hash_table_Handle_Module_e919,
>;

#[cfg(feature = "v8")]
pub type unordered_set_Handle_String__b2e5 = unordered_set<
    Handle<String_>,
    Handle_hash<String_>,
    Handle_equal_to<String_>,
    ZoneAllocator<Handle<String_>>,
    __hash_table_Handle_String__5826,
>;

#[cfg(feature = "v8")]
pub type unordered_set_Handle_String__a37c = unordered_set<
    Handle<String_>,
    StringHandleHash,
    StringHandleEqual,
    ZoneAllocator<Handle<String_>>,
    __hash_table_Handle_String__624d,
>;

#[cfg(feature = "v8")]
pub type unordered_set_Isolate_ptr = unordered_set<
    *mut Isolate,
    __Cr_hash_1c9ed<*mut Isolate>,
    __Cr_equal_to_7c429<*mut Isolate>,
    allocator<*mut Isolate>,
    __hash_table_Isolate_ptr_f61a,
>;

#[cfg(feature = "v8")]
pub type unordered_set_Tagged_HeapObject_Hasher = unordered_set<
    Tagged_HeapObject,
    Object_Hasher,
    __Cr_equal_to_7c429<Tagged_HeapObject>,
    allocator<Tagged_HeapObject>,
    __hash_table_1a95,
>;

#[cfg(feature = "v8")]
pub type unordered_set_21b2 = unordered_set<
    Tagged_HeapObject,
    Object_Hasher,
    Object_KeyEqualSafe,
    allocator<Tagged_HeapObject>,
    __hash_table_0965,
>;

#[cfg(feature = "v8")]
pub type unordered_set_Tagged_NativeContext_Hasher = unordered_set<
    internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
    Object_Hasher,
    equal_to_Tagged_NativeContext,
    allocator_Tagged_NativeContext,
    __hash_table_2f5b,
>;

#[cfg(feature = "v8")]
pub type unordered_set_Tagged_Object_Hasher = unordered_set<
    Tagged_Object,
    Object_Hasher,
    __Cr_equal_to_7c429<Tagged_Object>,
    allocator<Tagged_Object>,
    __hash_table_Tagged_Object_07b9,
>;

#[cfg(feature = "v8")]
pub type unordered_set_2a12 = unordered_set<
    internal_Tagged_c3d49<SourceTextModule, Tagged_HeapObject>,
    Module_Hash,
    equal_to_Tagged_SourceTextModule,
    ZoneAllocator_Tagged_SourceTextModule,
    __hash_table_9cb6,
>;

#[cfg(feature = "v8")]
pub type unordered_set_Node_ptr = unordered_set<
    *mut Node,
    __Cr_hash_1c9ed<*mut Node>,
    __Cr_equal_to_7c429<*mut Node>,
    allocator<*mut Node>,
    __hash_table_Node_ptr_1960,
>;

#[cfg(feature = "v8")]
pub type unordered_set_Node_ptr_a740 = unordered_set<
    *mut Node,
    hash<*mut Node>,
    __Cr_equal_to_7c429<*mut Node>,
    ZoneAllocator<*mut Node>,
    __hash_table_Node_ptr_5837,
>;

#[cfg(feature = "v8")]
pub type unordered_set_Node_ptr_50e2 = unordered_set<
    *mut Node,
    NodeHashCache_NodeHashCode,
    NodeHashCache_NodeEquals,
    ZoneAllocator<*mut Node>,
    __hash_table_Node_ptr_ad7a,
>;

#[cfg(feature = "unittests")]
pub type unordered_set_OpIndex_hash_OpIndex =
    unordered_set<OpIndex, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>, allocator<OpIndex>, __hash_table_OpIndex_a08c>;

#[cfg(feature = "v8")]
pub type unordered_set_OpIndex_1ff8 = unordered_set<
    OpIndex,
    hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator<OpIndex>,
    __hash_table_OpIndex_66dc,
>;

#[cfg(feature = "v8")]
pub type unordered_set_5dff = unordered_set<
    *mut InlinedAllocation,
    hash<*mut InlinedAllocation>,
    __Cr_equal_to_7c429<*mut InlinedAllocation>,
    ZoneAllocator<*mut InlinedAllocation>,
    __hash_table_364f,
>;

#[cfg(feature = "torque_base")]
pub type unordered_set_Block_ptr = unordered_set<
    *mut Block,
    __Cr_hash_1c9ed<*mut Block>,
    __Cr_equal_to_7c429<*mut Block>,
    allocator<*mut Block>,
    __hash_table_Block_ptr_6073,
>;

#[cfg(feature = "torque_base")]
pub type unordered_set_2d68 = unordered_set<
    BuiltinPointerType,
    hash<BuiltinPointerType>,
    __Cr_equal_to_7c429<BuiltinPointerType>,
    allocator<BuiltinPointerType>,
    __hash_table_d3ae,
>;

#[cfg(feature = "torque_base")]
pub type unordered_set_UnionType_hash_UnionType = unordered_set<
    UnionType,
    hash<UnionType>,
    __Cr_equal_to_7c429<UnionType>,
    allocator<UnionType>,
    __hash_table_UnionType_132e,
>;

#[cfg(feature = "unittests")]
pub type __Cr_unordered_set_MockJobHandle_ptr_7b2e9 = unordered_set<
    *mut MockPlatform_MockJobHandle,
    __Cr_hash_1c9ed<*mut MockPlatform_MockJobHandle>,
    __Cr_equal_to_7c429<*mut MockPlatform_MockJobHandle>,
    allocator<*mut MockPlatform_MockJobHandle>,
    __hash_table_1a75,
>;

#[cfg(feature = "unittests")]
pub type __Cr_unordered_set_MockJobHandle_ptr_0e0cc = unordered_set<
    *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
    __Cr_hash_1c9ed<*mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle>,
    __Cr_equal_to_7c429<*mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle>,
    allocator<*mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle>,
    __hash_table_ccf1,
>;

#[cfg(feature = "unittests")]
pub type unordered_set_2a82 = unordered_set<
    CanonicalTypeIndex,
    hash<CanonicalTypeIndex>,
    __Cr_equal_to_7c429<CanonicalTypeIndex>,
    allocator<CanonicalTypeIndex>,
    __hash_table_1023,
>;

#[cfg(feature = "v8")]
pub type unordered_set_NativeModule_ptr = unordered_set<
    *mut NativeModule,
    __Cr_hash_1c9ed<*mut NativeModule>,
    __Cr_equal_to_7c429<*mut NativeModule>,
    allocator<*mut NativeModule>,
    __hash_table_NativeModule_ptr_3da6,
>;

#[cfg(feature = "v8")]
pub type unordered_set_CanonicalGroup_470c = unordered_set<
    TypeCanonicalizer_CanonicalGroup,
    hash<TypeCanonicalizer_CanonicalGroup>,
    __Cr_equal_to_7c429<TypeCanonicalizer_CanonicalGroup>,
    allocator<TypeCanonicalizer_CanonicalGroup>,
    __hash_table_CanonicalGroup_c1c1,
>;

#[cfg(feature = "v8")]
pub type unordered_set_29da = unordered_set<
    TypeCanonicalizer_CanonicalSingletonGroup,
    hash<TypeCanonicalizer_CanonicalSingletonGroup>,
    __Cr_equal_to_7c429<TypeCanonicalizer_CanonicalSingletonGroup>,
    allocator<TypeCanonicalizer_CanonicalSingletonGroup>,
    __hash_table_a359,
>;

#[cfg(feature = "v8")]
pub type unordered_set_WasmCode_ptr = unordered_set<
    *mut WasmCode,
    __Cr_hash_1c9ed<*mut WasmCode>,
    __Cr_equal_to_7c429<*mut WasmCode>,
    allocator<*mut WasmCode>,
    __hash_table_WasmCode_ptr_03fe,
>;

#[cfg(feature = "v8")]
pub type unordered_set_WeakPtr_ptr = unordered_set<
    *mut DomainDispatcher_WeakPtr,
    __Cr_hash_1c9ed<*mut DomainDispatcher_WeakPtr>,
    __Cr_equal_to_7c429<*mut DomainDispatcher_WeakPtr>,
    allocator<*mut DomainDispatcher_WeakPtr>,
    __hash_table_WeakPtr_ptr_2fcb,
>;

#[cfg(feature = "v8")]
pub type unordered_set_String16 = unordered_set<
    String16,
    hash_String16,
    __Cr_equal_to_7c429<String16>,
    allocator<String16>,
    __hash_table_String16_63bc,
>;

pub type unordered_set_void_ptr = unordered_set<
    *mut rt::c_void,
    __Cr_hash_1c9ed<*mut rt::c_void>,
    __Cr_equal_to_7c429<*mut rt::c_void>,
    allocator<*mut rt::c_void>,
    __hash_table_void_ptr_8737,
>;

impl<_Value: Copy, _Hash: Copy, _Pred: Copy>
    unordered_set<_Value, _Hash, _Pred, allocator<_Value>, __Cr___hash_table_761e3<_Value, _Hash, _Pred, _Value>>
{
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __table_: __Cr___hash_table_761e3::<_Value, _Hash, _Pred, _Value>::__Cr_new_b0c7b(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_eee2f(this: *mut Self) {
        __Cr___hash_table_761e3::<_Value, _Hash, _Pred, _Value>::__Cr_dtor_008e3(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __Cr___hash_table_761e3::<_Value, _Hash, _Pred, _Value>::size_const(&raw const (*this).__table_) == 0
    }

    #[inline]
    pub unsafe fn __Cr_size_const_25261(this: *const Self) -> usize {
        __Cr___hash_table_761e3::<_Value, _Hash, _Pred, _Value>::size_const(&raw const (*this).__table_)
    }

    #[inline]
    pub unsafe fn __Cr_begin_aca29(this: *mut Self) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>> {
        __hash_const_iterator::<*mut __hash_node<_Value, _Value>>::__Cr_new_T_f085d(__Cr___hash_table_761e3::<
            _Value,
            _Hash,
            _Pred,
            _Value,
        >::begin(
            &raw mut (*this).__table_
        ))
    }

    #[inline]
    pub unsafe fn __Cr_end_58833(this: *mut Self) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>> {
        __hash_const_iterator::<*mut __hash_node<_Value, _Value>>::__Cr_new_T_f085d(__Cr___hash_table_761e3::<
            _Value,
            _Hash,
            _Pred,
            _Value,
        >::end(
            &raw mut (*this).__table_
        ))
    }

    #[inline]
    pub unsafe fn __Cr_begin_const_3158d(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>> {
        __Cr___hash_table_761e3::<_Value, _Hash, _Pred, _Value>::begin_const(&raw const (*this).__table_)
    }

    #[inline]
    pub unsafe fn __Cr_end_const_f7e45(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>> {
        __Cr___hash_table_761e3::<_Value, _Hash, _Pred, _Value>::end_const(&raw const (*this).__table_)
    }
}

impl<_Value: Copy>
    unordered_set<
        _Value,
        hash<_Value>,
        __Cr_equal_to_7c429<_Value>,
        allocator<_Value>,
        __Cr___hash_table_761e3<_Value, hash<_Value>, __Cr_equal_to_7c429<_Value>, _Value>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        __Cr___hash_table_761e3::<_Value, hash<_Value>, __Cr_equal_to_7c429<_Value>, _Value>::__Cr_ctor_T_a06bd(
            &raw mut (*this).__table_,
            &raw mut (*__u).__table_,
        );
    }
}

#[cfg(feature = "v8")]
impl<_Value: Copy, _Hash: Copy, _Pred: Copy>
    unordered_set<_Value, _Hash, _Pred, ZoneAllocator<_Value>, __Cr___hash_table_51e7d<_Value, _Hash, _Pred, _Value>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_6ff7b(this: *mut Self) {
        __Cr___hash_table_51e7d::<_Value, _Hash, _Pred, _Value>::__Cr_dtor_e6f3b(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn __Cr_begin_cd7a7(this: *mut Self) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>> {
        __hash_const_iterator::<*mut __hash_node<_Value, _Value>>::__Cr_new_T_f085d(__Cr___hash_table_51e7d::<
            _Value,
            _Hash,
            _Pred,
            _Value,
        >::begin(
            &raw mut (*this).__table_
        ))
    }

    #[inline]
    pub unsafe fn __Cr_end_03469(this: *mut Self) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>> {
        __hash_const_iterator::<*mut __hash_node<_Value, _Value>>::__Cr_new_T_f085d(__Cr___hash_table_51e7d::<
            _Value,
            _Hash,
            _Pred,
            _Value,
        >::end(
            &raw mut (*this).__table_
        ))
    }

    #[inline]
    pub unsafe fn __Cr_clear_a9a21(this: *mut Self) {
        __Cr___hash_table_51e7d::<_Value, _Hash, _Pred, _Value>::clear(&raw mut (*this).__table_);
    }

    pub unsafe fn ctor_usize_T_T_T(
        this: *mut Self,
        __n: usize,
        __hf: *const _Hash,
        __eql: *const _Pred,
        __a: *const ZoneAllocator<_Value>,
    ) {
        (*this).__table_ = __Cr___hash_table_51e7d::<_Value, _Hash, _Pred, _Value>::new(__hf, __eql, __a);
        __Cr___hash_table_51e7d::<_Value, _Hash, _Pred, _Value>::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl<_Value: Copy>
    unordered_set<
        _Value,
        __Cr_hash_1c9ed<_Value>,
        __Cr_equal_to_7c429<_Value>,
        allocator<_Value>,
        __Cr___hash_table_761e3<_Value, __Cr_hash_1c9ed<_Value>, __Cr_equal_to_7c429<_Value>, _Value>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_0f29f(this: *mut Self) {
        __Cr___hash_table_761e3::<_Value, __Cr_hash_1c9ed<_Value>, __Cr_equal_to_7c429<_Value>, _Value>::__Cr_dtor_cc257(&raw mut (*this).__table_);
    }
}

impl<T: Copy>
    unordered_set<
        shared_ptr<T, *mut T>,
        crate::lib::__memory::shared_ptr::hash<shared_ptr<T, *mut T>>,
        __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
        allocator<shared_ptr<T, *mut T>>,
        __Cr___hash_table_761e3<
            shared_ptr<T, *mut T>,
            crate::lib::__memory::shared_ptr::hash<shared_ptr<T, *mut T>>,
            __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
            shared_ptr<T, *mut T>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_da333(this: *mut Self) {
        __Cr___hash_table_761e3::<
            shared_ptr<T, *mut T>,
            crate::lib::__memory::shared_ptr::hash<shared_ptr<T, *mut T>>,
            __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
            shared_ptr<T, *mut T>,
        >::__Cr_dtor_d4217(&raw mut (*this).__table_);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_e7eb7(
        this: *mut Self,
        __x: *const shared_ptr<T, *mut T>,
    ) -> pair<__hash_const_iterator<*mut __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>, bool>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
            __hash_node_destructor<allocator<__hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>>,
            __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
        >: rt::Destroy,
    {
        pair::<__hash_const_iterator<*mut __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>, bool>::__Cr_new_T_185_0b785(__Cr___hash_table_761e3::<shared_ptr<T, *mut T>, crate::lib::__memory::shared_ptr::hash<shared_ptr<T, *mut T>>, __Cr_equal_to_7c429<shared_ptr<T, *mut T>>, shared_ptr<T, *mut T>>::__Cr___emplace_unique_T_790_7d07f(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn __Cr_dtor_00d49(this: *mut Self) {
        __hash_table_string_e946::__Cr_dtor_4b3ed(&raw mut (*this).__table_);
    }
}

impl unordered_set_i32 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace<_Args0: Copy>(
        this: *mut Self,
        __args: *mut i32,
    ) -> pair<__hash_const_iterator___hash_node_i32_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_i32_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_i32_hash_i32_f592::__emplace_unique_i32_ref_790::<_Args0>(&raw mut (*this).__table_, __args),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_3b24b(
        this: *mut Self,
        __x: *const i32,
    ) -> pair<__hash_const_iterator___hash_node_i32_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_i32_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_i32_hash_i32_f592::__Cr___emplace_unique_T_790_1cc85(&raw mut (*this).__table_, __x),
        )
    }
}

impl<T: Copy>
    unordered_set<
        *const T,
        __Cr_hash_1c9ed<*const T>,
        __Cr_equal_to_7c429<*const T>,
        allocator<*const T>,
        __Cr___hash_table_761e3<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_insert_T_c8969(
        this: *mut Self,
        __x: *mut *const T,
    ) -> pair<__hash_const_iterator<*mut __hash_node<*const T, *const T>>, bool>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<*const T, *const T>,
            __hash_node_destructor<allocator<__hash_node<*const T, *const T>>>,
            __hash_node<*const T, *const T>,
        >: rt::Destroy,
    {
        pair::<__hash_const_iterator<*mut __hash_node<*const T, *const T>>, bool>::__Cr_new_T_185_0b785(__Cr___hash_table_761e3::<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>::__Cr___emplace_unique_T_790_f4be9(&raw mut (*this).__table_, __x))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_84699(
        this: *mut Self,
        __x: *const *const T,
    ) -> pair<__hash_const_iterator<*mut __hash_node<*const T, *const T>>, bool>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<*const T, *const T>,
            __hash_node_destructor<allocator<__hash_node<*const T, *const T>>>,
            __hash_node<*const T, *const T>,
        >: rt::Destroy,
    {
        pair::<__hash_const_iterator<*mut __hash_node<*const T, *const T>>, bool>::__Cr_new_T_185_0b785(__Cr___hash_table_761e3::<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>::__Cr___emplace_unique_T_790_515e5(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn __Cr_find_T_dff57(
        this: *mut Self,
        __k: *const *const T,
    ) -> __hash_const_iterator<*mut __hash_node<*const T, *const T>> {
        __hash_const_iterator::<*mut __hash_node<*const T, *const T>>::__Cr_new_T_f085d(__Cr___hash_table_761e3::<
            *const T,
            __Cr_hash_1c9ed<*const T>,
            __Cr_equal_to_7c429<*const T>,
            *const T,
        >::__Cr_find_T_1792_a21e1(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn find_const(
        this: *const Self,
        __k: *const *const T,
    ) -> __hash_const_iterator<*mut __hash_node<*const T, *const T>> {
        __Cr___hash_table_761e3::<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>::__Cr_find_T_const_1813_c3747(&raw const (*this).__table_, __k)
    }
}

impl<T: Copy>
    unordered_set<
        *mut T,
        __Cr_hash_1c9ed<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        allocator<*mut T>,
        __Cr___hash_table_761e3<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_f7975(
        this: *mut Self,
        __x: *mut *mut T,
    ) -> pair<__hash_const_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<*mut T, *mut T>,
            __hash_node_destructor<allocator<__hash_node<*mut T, *mut T>>>,
            __hash_node<*mut T, *mut T>,
        >: rt::Destroy,
    {
        pair::<__hash_const_iterator<*mut __hash_node<*mut T, *mut T>>, bool>::__Cr_new_T_185_0b785(__Cr___hash_table_761e3::<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>::__Cr___emplace_unique_T_790_9e87b(&raw mut (*this).__table_, __x))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_f4005(
        this: *mut Self,
        __x: *const *mut T,
    ) -> pair<__hash_const_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<*mut T, *mut T>,
            __hash_node_destructor<allocator<__hash_node<*mut T, *mut T>>>,
            __hash_node<*mut T, *mut T>,
        >: rt::Destroy,
    {
        pair::<__hash_const_iterator<*mut __hash_node<*mut T, *mut T>>, bool>::__Cr_new_T_185_0b785(__Cr___hash_table_761e3::<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>::__Cr___emplace_unique_T_790_df467(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_df66b(this: *mut Self, __k: *const *mut T) -> usize
    where
        __Cr_unique_ptr_b539b<
            __hash_node<*mut T, *mut T>,
            __hash_node_destructor<allocator<__hash_node<*mut T, *mut T>>>,
            __hash_node<*mut T, *mut T>,
        >: rt::Destroy,
    {
        __Cr___hash_table_761e3::<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>::__Cr___erase_unique_T_1941_90163(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn __Cr_find_T_1e7fb(
        this: *mut Self,
        __k: *const *mut T,
    ) -> __hash_const_iterator<*mut __hash_node<*mut T, *mut T>> {
        __hash_const_iterator::<*mut __hash_node<*mut T, *mut T>>::__Cr_new_T_f085d(__Cr___hash_table_761e3::<
            *mut T,
            __Cr_hash_1c9ed<*mut T>,
            __Cr_equal_to_7c429<*mut T>,
            *mut T,
        >::__Cr_find_T_1792_f5345(
            &raw mut (*this).__table_, __k
        ))
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut T) -> usize {
        __Cr___hash_table_761e3::<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>::__count_unique(
            &raw const (*this).__table_,
            __k,
        )
    }
}

impl unordered_set_usize {
    #[inline]
    pub unsafe fn __Cr_insert_usize_ref_a9a43(
        this: *mut Self,
        __x: *const usize,
    ) -> pair<__hash_const_iterator___hash_node_usize_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_usize_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_usize_hash_usize_091a::__emplace_unique_usize_ref_usize_ref_790(
                &raw mut (*this).__table_,
                __x,
            ),
        )
    }

    #[inline]
    pub unsafe fn count_usize_ref(this: *const Self, __k: *const usize) -> usize {
        __hash_table_usize_hash_usize_091a::__count_unique_usize(&raw const (*this).__table_, __k)
    }

    pub unsafe fn ctor___wrap_iter_usize_ptr(
        this: *mut Self,
        __first: __wrap_iter<*mut usize>,
        __last: __wrap_iter<*mut usize>,
    ) {
        (*this).__table_ = __hash_table_usize_hash_usize_091a::__Cr_new_b0c7b();
        Self::insert___wrap_iter_usize_ptr(this, __first, __last);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_usize_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*mut usize>,
        __last: __wrap_iter<*mut usize>,
    ) {
        while !__Cr_op_eq_T_T_bc68b::<usize>(__first, __last) {
            __hash_table_usize_hash_usize_091a::__emplace_unique_usize_ref_790::<*mut usize>(
                &raw mut (*this).__table_,
                __first.op_deref(),
            );
            __wrap_iter::<*mut usize>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    unordered_set<
        *mut T,
        hash<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        ZoneAllocator<*mut T>,
        __Cr___hash_table_51e7d<*mut T, hash<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >
{
    #[inline]
    pub unsafe fn __Cr_insert_T_6c4bf(
        this: *mut Self,
        __x: *const *mut T,
    ) -> pair<__hash_const_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<*mut T, *mut T>,
            __hash_node_destructor<ZoneAllocator<__hash_node<*mut T, *mut T>>>,
            __hash_node<*mut T, *mut T>,
        >: rt::Destroy,
    {
        pair::<__hash_const_iterator<*mut __hash_node<*mut T, *mut T>>, bool>::__Cr_new_T_185_0b785(__Cr___hash_table_51e7d::<*mut T, hash<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>::__Cr___emplace_unique_T_790_14a1d(&raw mut (*this).__table_, __x))
    }
}

impl<_Value: Copy, _Hash: Copy>
    unordered_set<
        _Value,
        _Hash,
        __Cr_equal_to_7c429<_Value>,
        allocator<_Value>,
        __Cr___hash_table_761e3<_Value, _Hash, __Cr_equal_to_7c429<_Value>, _Value>,
    >
{
    #[inline]
    pub unsafe fn __Cr_erase_T_f9d75(
        this: *mut Self,
        __p: __hash_const_iterator<*mut __hash_node<_Value, _Value>>,
    ) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<_Value, _Value>,
            __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>,
            __hash_node<_Value, _Value>,
        >: rt::Destroy,
    {
        __hash_const_iterator::<*mut __hash_node<_Value, _Value>>::__Cr_new_T_f085d(__Cr___hash_table_761e3::<
            _Value,
            _Hash,
            __Cr_equal_to_7c429<_Value>,
            _Value,
        >::__Cr_erase_T_4d0b1(
            &raw mut (*this).__table_, __p
        ))
    }

    #[inline]
    pub unsafe fn __Cr_clear_625cf(this: *mut Self) {
        __Cr___hash_table_761e3::<_Value, _Hash, __Cr_equal_to_7c429<_Value>, _Value>::__Cr_clear_2d6c5(
            &raw mut (*this).__table_,
        );
    }
}
