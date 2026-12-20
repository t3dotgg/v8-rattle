//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_iter.h

use crate::lib::__hash_table::{__hash_const_iterator___hash_node_string_void_ptr_ptr, __hash_iterator};
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::pointer_traits::__to_address;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{pair, pair_span_const_u8_span_const_u8};
use crate::lib::__vector::vector::{vector_JsType, vector_i32, vector_u16};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_273e7, __Cr_tuple_39ed7};
use crate::lib::unordered_map::__hash_map_iterator;
use crate::lib::unordered_set::unordered_set_string;
use crate::opaque::SharedFlagTag;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::Builder_Slot;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "shell")]
use crate::lib::__hash_table::__hash_node_53bb;
#[cfg(feature = "shell")]
use crate::src::d8::d8::Counter;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{ExternMacro, GenericCallable};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData, SnapshotTableTest_KeyData_Test_TestBody_Data,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_2842, __tuple_impl_d752};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::ArrayBuffer;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::V8StackTraceId;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::lib::__iterator::insert_iterator::insert_iterator;
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::pair_span_const_u8_f2cd;
#[cfg(feature = "v8")]
use crate::lib::variant::{__Cr_variant_38731, __union_0_0_ElementOfImplCorpusType_i32};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    NoKeyData, SnapshotTable_SnapshotData, turboshaft_SnapshotTableEntry_13633,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::StackFrame;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_Nestability;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevGraphBuilder_MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{Node, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::SubgraphBase_Variable;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStore;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::{Context, NativeContext};
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::UnpublishedWasmCode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::WasmExport;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;

// TODO: Change the name of __unwrap_iter_impl to something more appropriate
// The job of __unwrap_iter is to remove iterator wrappers (like reverse_iterator or __wrap_iter),
// to reduce the number of template instantiations and to enable pointer-based optimizations e.g. in std::copy.
//
// Some algorithms (e.g. std::copy, but not std::sort) need to convert an
// "unwrapped" result back into the original iterator type. Doing that is the job of __rewrap_iter.

/// Default case - we can't unwrap anything
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_e5975<_Iter> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Iter>,
}

#[cfg(feature = "shell")]
pub type __unwrap_iter_impl_d95f =
    __Cr___unwrap_iter_impl_e5975<__hash_map_iterator<__hash_iterator<*mut __hash_node_53bb>>>;

#[cfg(feature = "testing")]
pub type __unwrap_iter_impl_e239 = __Cr___unwrap_iter_impl_e5975<
    insert_iterator<unordered_set_string, __hash_const_iterator___hash_node_string_void_ptr_ptr>,
>;

pub type __unwrap_iter_impl_66d0 =
    __Cr___unwrap_iter_impl_e5975<move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_466d =
    __Cr___unwrap_iter_impl_e5975<move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_e2ec = __Cr___unwrap_iter_impl_e5975<move_iterator<__wrap_iter<*mut PooledPage>>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_fe8d = __Cr___unwrap_iter_impl_e5975<move_iterator<__wrap_iter<*mut DeserializationUnit>>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_298c = __Cr___unwrap_iter_impl_e5975<move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>>;

#[cfg(feature = "torque_base")]
pub type __unwrap_iter_impl_747a =
    __Cr___unwrap_iter_impl_e5975<reverse_iterator<__wrap_iter<*mut *const ExternMacro>>>;

pub type __unwrap_iter_impl_b679 =
    __Cr___unwrap_iter_impl_e5975<reverse_iterator<__wrap_iter<*mut pair_span_const_u8_span_const_u8>>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_2b42 =
    __Cr___unwrap_iter_impl_e5975<reverse_iterator<__wrap_iter<*mut pair_span_const_u8_f2cd>>>;

pub type __unwrap_iter_impl_8f30 = __Cr___unwrap_iter_impl_e5975<reverse_iterator<__wrap_iter<*mut string>>>;

#[cfg(feature = "testing")]
pub type __unwrap_iter_impl_277b = __Cr___unwrap_iter_impl_e5975<reverse_iterator<__wrap_iter<*mut *mut TestInfo>>>;

pub type __unwrap_iter_impl_2647 = __Cr___unwrap_iter_impl_e5975<reverse_iterator<__wrap_iter<*mut u32>>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_7834 = __Cr___unwrap_iter_impl_e5975<reverse_iterator<__wrap_iter<*mut CaseInfo>>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_ce7c = __Cr___unwrap_iter_impl_e5975<reverse_iterator<__wrap_iter<*mut WasmExport>>>;

impl<_Iter: Copy> __Cr___unwrap_iter_impl_e5975<_Iter> {
    #[inline]
    pub unsafe fn __rewrap(p1: _Iter, __iter: _Iter) -> _Iter { __iter }

    #[inline]
    pub unsafe fn __unwrap(__i: _Iter) -> _Iter { __i }
}

// TODO(hardening): make sure that the following unwrapping doesn't unexpectedly turn hardened iterators into raw
// pointers.

/// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_55043<_Iter> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Iter>,
}

pub type __unwrap_iter_impl_const_array_f64_8_ptr_1 = __Cr___unwrap_iter_impl_55043<*const __Cr_array_b7f31<f64, 8>>;

pub type __unwrap_iter_impl_const_array_f32_16_ptr_1 = __Cr___unwrap_iter_impl_55043<*const __Cr_array_b7f31<f32, 16>>;

pub type __unwrap_iter_impl_const_array_f32_8_ptr_1 = __Cr___unwrap_iter_impl_55043<*const __Cr_array_b7f31<f32, 8>>;

pub type __unwrap_iter_impl_const_array_i32_4_ptr_1 = __Cr___unwrap_iter_impl_55043<*const __Cr_array_b7f31<i32, 4>>;

pub type __unwrap_iter_impl_const_array_i16_16_ptr_1 = __Cr___unwrap_iter_impl_55043<*const __Cr_array_b7f31<i16, 16>>;

pub type __unwrap_iter_impl_const_array_i8_32_ptr_1 = __Cr___unwrap_iter_impl_55043<*const __Cr_array_b7f31<i8, 32>>;

pub type __unwrap_iter_impl_const_array_u8_16_ptr_1 = __Cr___unwrap_iter_impl_55043<*const __Cr_array_b7f31<u8, 16>>;

pub type __unwrap_iter_impl_const_array_u8_32_ptr_1 = __Cr___unwrap_iter_impl_55043<*const __Cr_array_b7f31<u8, 32>>;

pub type __unwrap_iter_impl_const_array_usize_12_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*const __Cr_array_b7f31<usize, 12>>;

pub type __unwrap_iter_impl_const_array_usize_4_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*const __Cr_array_b7f31<usize, 4>>;

pub type __unwrap_iter_impl_const_array_usize_8_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*const __Cr_array_b7f31<usize, 8>>;

pub type __unwrap_iter_impl_const_array_u16_16_ptr_1 = __Cr___unwrap_iter_impl_55043<*const __Cr_array_b7f31<u16, 16>>;

pub type __unwrap_iter_impl_const_pair_i32_i32_ptr_1 = __Cr___unwrap_iter_impl_55043<*const pair<i32, i32>>;

#[cfg(feature = "redline")]
pub type __unwrap_iter_impl_bd05 = __Cr___unwrap_iter_impl_55043<*const pair<string, JsonValue>>;

pub type __unwrap_iter_impl_const_pair_string_string_ptr_1 = __Cr___unwrap_iter_impl_55043<*const pair<string, string>>;

pub type __unwrap_iter_impl_const_pair_u32_u32_ptr_1 = __Cr___unwrap_iter_impl_55043<*const pair<u32, u32>>;

pub type __unwrap_iter_impl_ae46 = __Cr___unwrap_iter_impl_55043<*const pair<usize, *const i8>>;

pub type __unwrap_iter_impl_const_string_view_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*const basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_edd2 = __Cr___unwrap_iter_impl_55043<
    *const __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_const_SharedFlag_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*const StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_const_Tagged_Context_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*const internal_Tagged_c3d49<Context, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_3ef4 =
    __Cr___unwrap_iter_impl_55043<*mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_cdd6 = __Cr___unwrap_iter_impl_55043<__wrap_iter<*const DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_7104 = __Cr___unwrap_iter_impl_55043<__wrap_iter<*const DictionaryEntry<vector_i32>>>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_18a7 = __Cr___unwrap_iter_impl_55043<__wrap_iter<*const DictionaryEntry<vector_JsType>>>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_ea68 = __Cr___unwrap_iter_impl_55043<__wrap_iter<*const DictionaryEntry<vector_u16>>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_fccb =
    __Cr___unwrap_iter_impl_55043<__wrap_iter<*mut shared_ptr<BackingStore, *mut BackingStore>>>;

#[cfg(feature = "shell")]
pub type __unwrap_iter_impl_e07f = __Cr___unwrap_iter_impl_55043<__wrap_iter<*mut Global<ArrayBuffer>>>;

#[cfg(feature = "testing")]
pub type __unwrap_iter_impl___wrap_iter_Global_Context_ptr_1 =
    __Cr___unwrap_iter_impl_55043<__wrap_iter<*mut Global<crate::include::v8_context::Context>>>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_1ba9 = __Cr___unwrap_iter_impl_55043<__wrap_iter<*mut Handle<FixedArray>>>;

pub type __unwrap_iter_impl_array_f64_8_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut __Cr_array_b7f31<f64, 8>>;

pub type __unwrap_iter_impl_array_f32_16_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut __Cr_array_b7f31<f32, 16>>;

pub type __unwrap_iter_impl_array_f32_8_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut __Cr_array_b7f31<f32, 8>>;

pub type __unwrap_iter_impl_array_i32_4_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut __Cr_array_b7f31<i32, 4>>;

pub type __unwrap_iter_impl_array_i16_16_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut __Cr_array_b7f31<i16, 16>>;

pub type __unwrap_iter_impl_array_i8_32_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut __Cr_array_b7f31<i8, 32>>;

pub type __unwrap_iter_impl_array_u8_16_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut __Cr_array_b7f31<u8, 16>>;

pub type __unwrap_iter_impl_array_u8_32_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut __Cr_array_b7f31<u8, 32>>;

pub type __unwrap_iter_impl_array_usize_12_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut __Cr_array_b7f31<usize, 12>>;

pub type __unwrap_iter_impl_array_usize_4_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut __Cr_array_b7f31<usize, 4>>;

pub type __unwrap_iter_impl_array_usize_8_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut __Cr_array_b7f31<usize, 8>>;

pub type __unwrap_iter_impl_array_u16_16_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut __Cr_array_b7f31<u16, 16>>;

pub type __unwrap_iter_impl_6f47 = __Cr___unwrap_iter_impl_55043<*mut pair<*const i8, *const i8>>;

pub type __unwrap_iter_impl_pair_const_i8_ptr_i32_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut pair<*const i8, i32>>;

pub type __unwrap_iter_impl_c81e = __Cr___unwrap_iter_impl_55043<*mut pair<u32, i32>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_0776 = __Cr___unwrap_iter_impl_55043<*mut *mut pair<*const PendingAssessment, i32>>;

pub type __unwrap_iter_impl_pair_f64_usize_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut pair<f64, usize>>;

pub type __unwrap_iter_impl_pair_i32_i32_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut pair<i32, i32>>;

pub type __unwrap_iter_impl_pair_i32_usize_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_pair_i32_Node_ptr_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut pair<i32, *mut Node>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_15d1 = __Cr___unwrap_iter_impl_55043<*mut *mut pair<i32, V8StackTraceId>>;

#[cfg(feature = "redline")]
pub type __unwrap_iter_impl_pair_Slot_Statement_ptr_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*mut pair<Builder_Slot, *mut Statement>>;

#[cfg(feature = "redline")]
pub type __unwrap_iter_impl_pair_string_JsonValue_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut pair<string, JsonValue>>;

pub type __unwrap_iter_impl_pair_string_string_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut pair<string, string>>;

pub type __unwrap_iter_impl_pair_string_usize_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut pair<string, usize>>;

#[cfg(feature = "shell")]
pub type __unwrap_iter_impl_pair_string_Counter_ptr_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*mut pair<string, *mut Counter>>;

pub type __unwrap_iter_impl_pair_vector_i32_vector_i32_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*mut pair<vector_i32, vector_i32>>;

pub type __unwrap_iter_impl_pair_u32_f64_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut pair<u32, f64>>;

pub type __unwrap_iter_impl_pair_u32_u32_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut pair<u32, u32>>;

pub type __unwrap_iter_impl_pair_usize_const_i8_ptr_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut pair<usize, *const i8>>;

pub type __unwrap_iter_impl_pair_usize_i32_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut pair<usize, i32>>;

pub type __unwrap_iter_impl_pair_usize_usize_ptr_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut *mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_pair_InstanceType_MapRef_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*mut pair<InstanceType, MapRef>>;

#[cfg(feature = "torque_base")]
pub type __unwrap_iter_impl_17c2 = __Cr___unwrap_iter_impl_55043<*mut pair<*mut GenericCallable, string>>;

#[cfg(feature = "testing")]
pub type __unwrap_iter_impl_pair_WasmValue_WasmValue_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*mut pair<WasmValue, WasmValue>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_1b02 =
    __Cr___unwrap_iter_impl_55043<*mut *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_5f66 =
    __Cr___unwrap_iter_impl_55043<*mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "redline")]
pub type __unwrap_iter_impl_ProgramPtr_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut shared_ptr<Program, *const Program>>;

#[cfg(feature = "shell")]
pub type __unwrap_iter_impl_shared_ptr_BackingStore_ptr_1 = __Cr___unwrap_iter_impl_55043<
    *mut shared_ptr<crate::include::v8_array_buffer::BackingStore, *mut crate::include::v8_array_buffer::BackingStore>,
>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_shared_ptr_StackFrame_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*mut shared_ptr<StackFrame, *mut StackFrame>>;

pub type __unwrap_iter_impl_string_view_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*mut basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_c449 =
    __Cr___unwrap_iter_impl_55043<*mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_tuple_tuple_CopyableAny_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>;

pub type __unwrap_iter_impl_2c2c = __Cr___unwrap_iter_impl_55043<*mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_6b40 =
    __Cr___unwrap_iter_impl_55043<*mut __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_db64 = __Cr___unwrap_iter_impl_55043<
    *mut __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_Matcher_Node_ptr_ptr_1 = __Cr___unwrap_iter_impl_55043<
    *mut Matcher<*mut crate::src::compiler::node::Node, *mut crate::src::compiler::node::Node>,
>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_SharedFlag_ptr_1 = __Cr___unwrap_iter_impl_55043<*mut StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_Tagged_Context_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*mut internal_Tagged_c3d49<Context, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_Tagged_NativeContext_ptr_1 =
    __Cr___unwrap_iter_impl_55043<*mut internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>>;

#[cfg(feature = "unittests")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_75536 = __Cr___unwrap_iter_impl_55043<
    *mut *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_50ad9 =
    __Cr___unwrap_iter_impl_55043<*mut *mut SnapshotTable_SnapshotData<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_ec3e0 =
    __Cr___unwrap_iter_impl_55043<*mut *mut SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_07b3b = __Cr___unwrap_iter_impl_55043<
    *mut *mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_b8e1a =
    __Cr___unwrap_iter_impl_55043<*mut *mut SnapshotTable_SnapshotData<i32, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_dbea7 =
    __Cr___unwrap_iter_impl_55043<*mut *mut SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_1eaed =
    __Cr___unwrap_iter_impl_55043<*mut *mut SnapshotTable_SnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_1d481 =
    __Cr___unwrap_iter_impl_55043<*mut *mut SnapshotTable_SnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_e761b = __Cr___unwrap_iter_impl_55043<
    *mut *mut SnapshotTable_SnapshotData<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_5a67d = __Cr___unwrap_iter_impl_55043<
    *mut *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_bc1c9 =
    __Cr___unwrap_iter_impl_55043<*mut *mut SnapshotTable_SnapshotData<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_7db84 =
    __Cr___unwrap_iter_impl_55043<*mut *mut SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_78915 =
    __Cr___unwrap_iter_impl_55043<*mut *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_db897 =
    __Cr___unwrap_iter_impl_55043<*mut *mut SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_158b = __Cr___unwrap_iter_impl_55043<
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        bool,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    >,
>;

#[cfg(feature = "unittests")]
pub type __unwrap_iter_impl_0d97 = __Cr___unwrap_iter_impl_55043<
    *mut *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_00ee =
    __Cr___unwrap_iter_impl_55043<*mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_b4b9 =
    __Cr___unwrap_iter_impl_55043<*mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_66ab = __Cr___unwrap_iter_impl_55043<
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_7526 = __Cr___unwrap_iter_impl_55043<
    *mut *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_1a3d =
    __Cr___unwrap_iter_impl_55043<*mut *mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_Variable_ptr_ptr_1 = __Cr___unwrap_iter_impl_55043<
    *mut *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

#[cfg(feature = "v8")]
pub type __unwrap_iter_impl_const_Variable_ptr_ptr_1 = __Cr___unwrap_iter_impl_55043<
    *const *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

impl<T: Copy> __Cr___unwrap_iter_impl_55043<*mut T> {
    #[inline]
    pub unsafe fn __Cr___rewrap_T_T_a524d(__orig_iter: *mut T, __unwrapped_iter: *mut T) -> *mut T {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __orig_iter))
    }
}

impl<T: Copy> __Cr___unwrap_iter_impl_55043<*const T> {
    #[inline]
    pub unsafe fn __Cr___rewrap_T_T_a0cef(__orig_iter: *const T, __unwrapped_iter: *const T) -> *const T {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __orig_iter))
    }
}

impl<T: Copy> __Cr___unwrap_iter_impl_55043<__wrap_iter<*mut T>> {
    #[inline]
    pub unsafe fn __Cr___rewrap_T_T_7cb19(
        __orig_iter: __wrap_iter<*mut T>,
        __unwrapped_iter: *mut T,
    ) -> __wrap_iter<*mut T> {
        __orig_iter.__Cr_op_add_isize_const_972f5(rt::ptr_diff(__unwrapped_iter, __to_address::<*mut T>(__orig_iter)))
    }
}

impl<T: Copy> __Cr___unwrap_iter_impl_55043<__wrap_iter<*const T>> {
    #[inline]
    pub unsafe fn __Cr___rewrap_T_T_32259(
        __orig_iter: __wrap_iter<*const T>,
        __unwrapped_iter: *const T,
    ) -> __wrap_iter<*const T> {
        __orig_iter.__Cr_op_add_isize_const_3e81d(rt::ptr_diff(__unwrapped_iter, __to_address::<*const T>(__orig_iter)))
    }
}

impl<T: Copy> __Cr___unwrap_iter_impl_55043<__wrap_iter<T>> {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter<T>) -> T { __to_address::<T>(__i) }
}

#[inline]
pub unsafe fn __Cr___unwrap_iter_T_62_5a597<_Iter: Copy>(__i: _Iter) -> _Iter {
    // Allow input_iterators to be passed to __unwrap_iter (but not __rewrap_iter)

    __i
}

#[inline]
pub unsafe fn __Cr___unwrap_iter_T_62_4b333<_Iter: Copy>(__i: _Iter) -> _Iter {
    // Allow input_iterators to be passed to __unwrap_iter (but not __rewrap_iter)

    __Cr___unwrap_iter_impl_e5975::<_Iter>::__unwrap(__i)
}

#[inline]
pub unsafe fn __Cr___unwrap_iter_T_62_94129<T: Copy>(__i: __wrap_iter<T>) -> T {
    // Allow input_iterators to be passed to __unwrap_iter (but not __rewrap_iter)

    __Cr___unwrap_iter_impl_55043::<__wrap_iter<T>>::__unwrap(__i)
}

#[inline]
pub unsafe fn __Cr___rewrap_iter_T_T_75_3dc93<T: Copy>(__orig_iter: *mut T, __iter: *mut T) -> *mut T {
    __Cr___unwrap_iter_impl_55043::<*mut T>::__Cr___rewrap_T_T_a524d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __Cr___rewrap_iter_T_T_75_fbe6d<T: Copy>(__orig_iter: *const T, __iter: *const T) -> *const T {
    __Cr___unwrap_iter_impl_55043::<*const T>::__Cr___rewrap_T_T_a0cef(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __Cr___rewrap_iter_T_T_75_2e6a1<_OrigIter: Copy>(__orig_iter: _OrigIter, __iter: _OrigIter) -> _OrigIter {
    __Cr___unwrap_iter_impl_e5975::<_OrigIter>::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __Cr___rewrap_iter_T_T_75_b84a3<T: Copy>(
    __orig_iter: __wrap_iter<*mut T>,
    __iter: *mut T,
) -> __wrap_iter<*mut T> {
    __Cr___unwrap_iter_impl_55043::<__wrap_iter<*mut T>>::__Cr___rewrap_T_T_7cb19(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __Cr___rewrap_iter_T_T_75_4682f<T: Copy>(
    __orig_iter: __wrap_iter<*const T>,
    __iter: *const T,
) -> __wrap_iter<*const T> {
    __Cr___unwrap_iter_impl_55043::<__wrap_iter<*const T>>::__Cr___rewrap_T_T_32259(__orig_iter, __iter)
}
