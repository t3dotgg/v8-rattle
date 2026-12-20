// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/in_out_result.h

use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::reverse_iterator::{
    reverse_iterator, reverse_iterator___wrap_iter_string_ptr, reverse_iterator_pair_usize_i32_ptr,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_const_string_view_ptr, __wrap_iter_pair_usize_i32_ptr};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{pair, pair_span_const_u8_span_const_u8};
use crate::lib::__vector::vector::{vector_BigO, vector_JsType, vector_i32, vector_i8, vector_string, vector_u16};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::address_region::AddressRegion;
use crate::src::heap::spaces::PageIteratorImpl;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::Builder_Slot;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Expression, Node, Statement, SwitchCase, VariableDeclarator};
#[cfg(feature = "redline")]
use crate::lib::__iterator::reverse_iterator::reverse_iterator_pair_Slot_Statement_ptr_ptr;
#[cfg(feature = "redline")]
use crate::lib::__iterator::wrap_iter::__wrap_iter_pair_Slot_Statement_ptr_ptr;
#[cfg(feature = "shell")]
use crate::lib::__iterator::ostream_iterator::ostream_iterator_string;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
#[cfg(feature = "torque_base")]
use crate::lib::__vector::vector::{vector_ClassFieldExpression, vector_Method_ptr};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{ClassFieldExpression, Declaration};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{ExternMacro, Method};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::Instruction;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{Field, TypeChecker, VisitResult};
#[cfg(feature = "unittests")]
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_DictionaryEntry_string_ptr;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData, SnapshotTableTest_KeyData_Test_TestBody_Data,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, ValType};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_Edge;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter_Info;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::sparse_array::SparseArray_IndexValue;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::V8StackTraceId;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalUnchecked};
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String_;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::AllocationProfile_Node;
#[cfg(feature = "v8")]
use crate::include::v8_script::Module;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::lib::__bit_reference::{__bit_iterator, __bit_iterator_vector_bool_0};
#[cfg(feature = "v8")]
use crate::lib::__iterator::insert_iterator::{insert_iterator, insert_iterator_unordered_set_string};
#[cfg(feature = "v8")]
use crate::lib::__tree::__tree_const_iterator_6c4e;
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::pair_span_const_u8_f2cd;
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{__Cr_vector_NormalPage_ptr_f8e8a, vector_MemoryRange};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector_bool::vector_bool;
#[cfg(feature = "v8")]
use crate::lib::deque::__deque_iterator_fe89;
#[cfg(feature = "v8")]
use crate::lib::regex::sub_match;
#[cfg(feature = "v8")]
use crate::lib::set::set_HeapObjectHeader_ptr;
#[cfg(feature = "v8")]
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
#[cfg(feature = "v8")]
use crate::lib::variant::variant_HistogramUpdate_4b84;
#[cfg(feature = "v8")]
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::vector::base_Vector_d161b;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, FloatWithBits, OpIndex, V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{PhiOp, SwitchOp_Case, VariableData};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTable_Snapshot, SnapshotTable_SnapshotData, turboshaft_SnapshotTableEntry_0c7b9,
    turboshaft_SnapshotTableEntry_13633,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType};
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::StackFrame;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_Nestability;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevGraphBuilder_MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{PropertyKey, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_kna_map::{
    KnaMap_TreeNodeBase, KnaMap_ValueNode_ptr_ValueNode_ptr, maglev_KnaMap_LeafNode_9747f, maglev_KnaMap_LeafNode_cfed5,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects_AvailableExpression, NodeInfo};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::SubgraphBase_Variable;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::{Context, NativeContext};
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_generator::JSGeneratorObject;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::JSMessageObject;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::module::Module_InState_SourceTextModule_5_6;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Boolean;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::InternalizedString;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::TrustedObject;
#[cfg(feature = "v8")]
use crate::src::objects::union::{JSAny, Union_Smi_HeapNumber_Undefined};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::Tree;
#[cfg(feature = "v8")]
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface_Value;
#[cfg(feature = "v8")]
use crate::src::wasm::decoder::{Decoder_FullValidationTag, Decoder_NoValidationTag};
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::WasmDecoder_DecodeLocals_DecodedLocalEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::WasmCompilationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::Value;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::UnpublishedWasmCode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::WasmExport;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmFuncRef;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result<_InIter, _OutIter> {
    pub __in_: _InIter,
    pub __out_: _OutIter,
}

#[cfg(feature = "v8")]
pub type __in_out_result_1449 = __in_out_result<
    *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_FullValidationTag>,
    *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_FullValidationTag>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_2954 = __in_out_result<
    *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_NoValidationTag>,
    *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_NoValidationTag>,
>;

pub type __in_out_result_const_i8_ptr_88eb = __in_out_result<*const i8, back_insert_iterator<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_1e6a =
    __in_out_result<*const DictionaryEntry<basic_string<i8>>, *mut DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_8705 = __in_out_result<*const DictionaryEntry<vector_i32>, *mut DictionaryEntry<vector_i32>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_1ea8 =
    __in_out_result<*const DictionaryEntry<vector_JsType>, *mut DictionaryEntry<vector_JsType>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_aad0 = __in_out_result<*const DictionaryEntry<vector_u16>, *mut DictionaryEntry<vector_u16>>;

pub type __in_out_result_const_i32_ptr_679a = __in_out_result<*const i32, back_insert_iterator<vector_i32>>;

pub type __in_out_result_6d06 = __in_out_result<*const __Cr_array_b7f31<f64, 8>, *mut __Cr_array_b7f31<f64, 8>>;

pub type __in_out_result_4b71 = __in_out_result<*const __Cr_array_b7f31<f32, 16>, *mut __Cr_array_b7f31<f32, 16>>;

pub type __in_out_result_8d0b = __in_out_result<*const __Cr_array_b7f31<f32, 8>, *mut __Cr_array_b7f31<f32, 8>>;

pub type __in_out_result_1f3e = __in_out_result<*const __Cr_array_b7f31<i32, 4>, *mut __Cr_array_b7f31<i32, 4>>;

pub type __in_out_result_fcce = __in_out_result<*const __Cr_array_b7f31<i16, 16>, *mut __Cr_array_b7f31<i16, 16>>;

pub type __in_out_result_0bf5 = __in_out_result<*const __Cr_array_b7f31<i8, 32>, *mut __Cr_array_b7f31<i8, 32>>;

pub type __in_out_result_4582 = __in_out_result<*const __Cr_array_b7f31<u8, 16>, *mut __Cr_array_b7f31<u8, 16>>;

pub type __in_out_result_f68b = __in_out_result<*const __Cr_array_b7f31<u8, 32>, *mut __Cr_array_b7f31<u8, 32>>;

pub type __in_out_result_6c64 = __in_out_result<*const __Cr_array_b7f31<usize, 12>, *mut __Cr_array_b7f31<usize, 12>>;

pub type __in_out_result_34a4 = __in_out_result<*const __Cr_array_b7f31<usize, 4>, *mut __Cr_array_b7f31<usize, 4>>;

pub type __in_out_result_4072 = __in_out_result<*const __Cr_array_b7f31<usize, 8>, *mut __Cr_array_b7f31<usize, 8>>;

pub type __in_out_result_a4a7 = __in_out_result<*const __Cr_array_b7f31<u16, 16>, *mut __Cr_array_b7f31<u16, 16>>;

#[cfg(feature = "v8")]
pub type __in_out_result_6390 = __in_out_result<*const sub_match<*const i8>, *mut sub_match<*const i8>>;

pub type __in_out_result_d2dd = __in_out_result<*const pair<i32, i32>, *mut pair<i32, i32>>;

pub type __in_out_result_6ca4 = __in_out_result<*const pair<u32, u32>, *mut pair<u32, u32>>;

pub type __in_out_result_2b4f = __in_out_result<*const pair<usize, *const i8>, *mut pair<usize, *const i8>>;

#[cfg(feature = "v8")]
pub type __in_out_result_5cf0 = __in_out_result<*const pair<InstanceType, MapRef>, *mut pair<InstanceType, MapRef>>;

pub type __in_out_result_const_string_ptr_string_ptr = __in_out_result<*const basic_string<i8>, *mut basic_string<i8>>;

pub type __in_out_result_const_string_view_ptr_string_ptr =
    __in_out_result<*const basic_string_view<i8, char_traits_i8>, *mut basic_string<i8>>;

pub type __in_out_result_2325 =
    __in_out_result<*const basic_string_view<i8, char_traits_i8>, *mut basic_string_view<i8, char_traits_i8>>;

pub type __in_out_result_const_u8_ptr___wrap_iter_u8_ptr = __in_out_result<*const u8, __wrap_iter<*mut u8>>;

pub type __in_out_result_const_u8_ptr_eb6d = __in_out_result<*const u8, back_insert_iterator<vector_JsType>>;

pub type __in_out_result_const_u16_ptr_24af = __in_out_result<*const u16, back_insert_iterator<vector_u16>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_ac6b = __in_out_result<*const Local<String_>, *mut Local<String_>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_328c =
    __in_out_result<*const StrongAlias<SharedFlagTag, bool>, *mut StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type __in_out_result_cc7f =
    __in_out_result<*const DirectHandleUnchecked<JSMessageObject>, *mut DirectHandleUnchecked<JSMessageObject>>;

#[cfg(feature = "v8")]
pub type __in_out_result_76ca =
    __in_out_result<*const DirectHandleUnchecked<SourceTextModule>, *mut DirectHandleUnchecked<SourceTextModule>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_6c39 = __in_out_result<*const Handle<JSArray>, *mut Handle<JSArray>>;

#[cfg(feature = "v8")]
pub type __in_out_result_dfde = __in_out_result<*const LocalUnchecked<Message>, *mut LocalUnchecked<Message>>;

#[cfg(feature = "v8")]
pub type __in_out_result_9387 = __in_out_result<*const LocalUnchecked<Module>, *mut LocalUnchecked<Module>>;

#[cfg(feature = "v8")]
pub type __in_out_result_2899 =
    __in_out_result<*const internal_Tagged_c3d49<Context>, *mut internal_Tagged_c3d49<Context>>;

#[cfg(feature = "v8")]
pub type __in_out_result_b0c8 = __in_out_result<
    *const internal_Tagged_c3d49<crate::src::objects::string::String_>,
    *mut internal_Tagged_c3d49<crate::src::objects::string::String_>,
>;

#[cfg(feature = "unittests")]
pub type __in_out_result_29a2 = __in_out_result<*const FloatType<32>, *mut FloatType<32>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_ab2f = __in_out_result<*const FloatType<64>, *mut FloatType<64>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_ad2c = __in_out_result<*const WordType<32>, *mut WordType<32>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_296c = __in_out_result<*const WordType<64>, *mut WordType<64>>;

#[cfg(feature = "torque_base")]
pub type __in_out_result_6296 = __in_out_result<*mut *const ExternMacro, __wrap_iter<*mut *const ExternMacro>>;

#[cfg(feature = "v8")]
pub type __in_out_result_85a9 = __in_out_result<
    *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type __in_out_result_bd83 =
    __in_out_result<*mut DictionaryEntry<basic_string<i8>>, *mut DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_0489 = __in_out_result<*mut DictionaryEntry<vector_i32>, *mut DictionaryEntry<vector_i32>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_5892 =
    __in_out_result<*mut DictionaryEntry<vector_JsType>, *mut DictionaryEntry<vector_JsType>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_bada = __in_out_result<*mut DictionaryEntry<vector_u16>, *mut DictionaryEntry<vector_u16>>;

#[cfg(feature = "unittests")]
pub type __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9 =
    __in_out_result<*mut SparseArray_IndexValue<i32>, *mut SparseArray_IndexValue<i32>>;

#[cfg(feature = "unittests")]
pub type __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa =
    __in_out_result<*mut SparseArray_IndexValue<*mut NFA_Thread>, *mut SparseArray_IndexValue<*mut NFA_Thread>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_ecd0 = __in_out_result<*mut *mut WalkState<bool>, *mut *mut WalkState<bool>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_da32 = __in_out_result<*mut *mut WalkState<i32>, *mut *mut WalkState<i32>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_bf7f = __in_out_result<*mut *mut WalkState<Frag>, *mut *mut WalkState<Frag>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_63dd =
    __in_out_result<*mut *mut WalkState<*mut Prefilter_Info>, *mut *mut WalkState<*mut Prefilter_Info>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_a857 = __in_out_result<*mut *mut WalkState<*mut Regexp>, *mut *mut WalkState<*mut Regexp>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_9b43 = __in_out_result<__bit_iterator<vector_bool, true>, __bit_iterator_vector_bool_0>;

#[cfg(feature = "v8")]
pub type __in_out_result_c19d =
    __in_out_result<__tree_const_iterator_6c4e, insert_iterator<set_HeapObjectHeader_ptr, __tree_const_iterator_6c4e>>;

#[cfg(feature = "benchmarks")]
pub type __in_out_result___wrap_iter_Run_ptr_Run_ptr =
    __in_out_result<__wrap_iter<*mut BenchmarkReporter_Run>, *mut BenchmarkReporter_Run>;

pub type __in_out_result_2c1a = __in_out_result<__wrap_iter<*mut i8>, back_insert_iterator<basic_string<i8>>>;

pub type __in_out_result___wrap_iter_const_i8_ptr_i8_ptr = __in_out_result<__wrap_iter<*const i8>, *mut i8>;

pub type __in_out_result_b639 = __in_out_result<__wrap_iter<*const i8>, __wrap_iter<*mut i8>>;

pub type __in_out_result_f4e4 = __in_out_result<__wrap_iter<*const i8>, back_insert_iterator<basic_string<i8>>>;

pub type __Cr___in_out_result_563d_9563d = __in_out_result<__wrap_iter<*const i8>, back_insert_iterator<vector_i8>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_47f3 = __in_out_result<__wrap_iter<*const CopyableAny>, *mut CopyableAny>;

#[cfg(feature = "unittests")]
pub type __in_out_result_52a0 =
    __in_out_result<__wrap_iter_const_DictionaryEntry_string_ptr, *mut DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_f9dd =
    __in_out_result<__wrap_iter<*const DictionaryEntry<vector_i32>>, *mut DictionaryEntry<vector_i32>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_2c3e =
    __in_out_result<__wrap_iter<*const DictionaryEntry<vector_JsType>>, *mut DictionaryEntry<vector_JsType>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_a911 =
    __in_out_result<__wrap_iter<*const DictionaryEntry<vector_u16>>, *mut DictionaryEntry<vector_u16>>;

pub type __in_out_result_e89a = __in_out_result<__wrap_iter<*const i32>, *mut i32>;

pub type __in_out_result_720e = __in_out_result<__wrap_iter<*const i32>, __wrap_iter<*mut i32>>;

pub type __in_out_result_f852 = __in_out_result<__wrap_iter<*const i32>, back_insert_iterator<vector_i32>>;

pub type __in_out_result_b103 = __in_out_result<__wrap_iter<*const i16>, *mut i16>;

pub type __in_out_result_47f6 =
    __in_out_result<__wrap_iter<*const pair_span_const_u8_span_const_u8>, *mut pair_span_const_u8_span_const_u8>;

pub type __in_out_result_8004 = __in_out_result<__wrap_iter<*const basic_string<i8>>, *mut basic_string<i8>>;

pub type __in_out_result_eda2 = __in_out_result<__wrap_iter_const_string_view_ptr, *mut basic_string<i8>>;

pub type __in_out_result_4368 = __in_out_result<__wrap_iter<*const u8>, __wrap_iter<*mut u8>>;

pub type __in_out_result_1ec2 = __in_out_result<__wrap_iter<*const u8>, back_insert_iterator<vector_JsType>>;

pub type __in_out_result___wrap_iter_const_u8_ptr_u8_ptr = __in_out_result<__wrap_iter<*const u8>, *mut u8>;

pub type __in_out_result_8e74 = __in_out_result<__wrap_iter<*const u32>, back_insert_iterator<vector_BigO>>;

pub type __in_out_result_ac58 = __in_out_result<__wrap_iter<*const u16>, __wrap_iter<*mut u16>>;

pub type __in_out_result_3bab = __in_out_result<__wrap_iter<*const u16>, *mut u16>;

#[cfg(feature = "unittests")]
pub type __in_out_result_5f26 = __in_out_result<__wrap_iter<*const NonTrivial_i32>, *mut NonTrivial_i32>;

#[cfg(feature = "v8")]
pub type __in_out_result_4952 =
    __in_out_result<__wrap_iter<*const DiscriminatedUnion_f0d8>, *mut DiscriminatedUnion_f0d8>;

#[cfg(feature = "v8")]
pub type __in_out_result_f9e1 = __in_out_result<__wrap_iter<*const OpIndex>, *mut OpIndex>;

#[cfg(feature = "torque_base")]
pub type __in_out_result_ae76 =
    __in_out_result<__wrap_iter<*mut *const ExternMacro>, __wrap_iter<*mut *const ExternMacro>>;

#[cfg(feature = "torque_base")]
pub type __in_out_result_39a3 = __in_out_result<__wrap_iter<*const Field>, *mut Field>;

#[cfg(feature = "v8")]
pub type __in_out_result_1cf1 = __in_out_result<__wrap_iter<*const Value>, *mut Value>;

#[cfg(feature = "v8")]
pub type __in_out_result_c0f1 =
    __in_out_result<__wrap_iter<*const ConstantExpressionInterface_Value>, *mut ConstantExpressionInterface_Value>;

#[cfg(feature = "v8")]
pub type __in_out_result_48d7 = __in_out_result<__wrap_iter<*const ValueType>, *mut ValueType>;

#[cfg(feature = "unittests")]
pub type __in_out_result_48cd = __in_out_result<__wrap_iter<*const FieldType>, *mut FieldType>;

#[cfg(feature = "unittests")]
pub type __in_out_result_33ea = __in_out_result<__wrap_iter<*const ValType>, *mut ValType>;

#[cfg(feature = "v8")]
pub type __in_out_result_a516 = __in_out_result<__wrap_iter<*mut *mut BasePage>, *mut *mut BasePage>;

#[cfg(feature = "unittests")]
pub type __in_out_result___wrap_iter_Edge_ptr_Edge_ptr =
    __in_out_result<__wrap_iter<*mut RegexpDFA_Edge>, *mut RegexpDFA_Edge>;

pub type __in_out_result___wrap_iter_i32_ptr_i32_ptr = __in_out_result<__wrap_iter<*mut i32>, *mut i32>;

pub type __in_out_result_5c8e = __in_out_result<__wrap_iter<*mut u8>, *mut u8>;

#[cfg(feature = "redline")]
pub type __in_out_result_e960 = __in_out_result<__wrap_iter<*mut *mut Expression>, *mut *mut Expression>;

#[cfg(feature = "redline")]
pub type __in_out_result_f8e2 = __in_out_result<__wrap_iter<*mut *mut Node>, *mut *mut Node>;

#[cfg(feature = "redline")]
pub type __in_out_result_3233 = __in_out_result<__wrap_iter<*mut *mut Statement>, *mut *mut Statement>;

#[cfg(feature = "redline")]
pub type __in_out_result_80e8 = __in_out_result<__wrap_iter<*const *mut Statement>, *mut *mut Statement>;

#[cfg(feature = "redline")]
pub type __in_out_result_34ed = __in_out_result<__wrap_iter<*mut *mut SwitchCase>, *mut *mut SwitchCase>;

#[cfg(feature = "redline")]
pub type __in_out_result_0e41 =
    __in_out_result<__wrap_iter<*mut *mut VariableDeclarator>, *mut *mut VariableDeclarator>;

#[cfg(feature = "testing")]
pub type __in_out_result_dfa4 =
    __in_out_result<__wrap_iter<*mut basic_string<i8>>, insert_iterator_unordered_set_string>;

#[cfg(feature = "testing")]
pub type __in_out_result_a81d = __in_out_result<__wrap_iter<*mut basic_string<i8>>, insert_iterator<vector_string>>;

#[cfg(feature = "shell")]
pub type __in_out_result_e94b = __in_out_result<__wrap_iter<*mut basic_string<i8>>, ostream_iterator_string>;

pub type __in_out_result_95f1 = __in_out_result<__wrap_iter<*mut basic_string<i8>>, *mut basic_string<i8>>;

#[cfg(feature = "v8")]
pub type __in_out_result_96be =
    __in_out_result<__wrap_iter<*mut variant_HistogramUpdate_4b84>, *mut variant_HistogramUpdate_4b84>;

#[cfg(feature = "testing")]
pub type __in_out_result_8069 = __in_out_result<__wrap_iter<*mut *mut TestInfo>, __wrap_iter<*mut *mut TestInfo>>;

pub type __in_out_result_a6b9 = __in_out_result<__wrap_iter<*mut u8>, __wrap_iter<*mut u8>>;

pub type __in_out_result_b3f3 = __in_out_result<__wrap_iter<*mut u32>, __wrap_iter<*mut u32>>;

pub type __in_out_result_475a = __in_out_result<__wrap_iter<*mut u32>, back_insert_iterator<vector_BigO>>;

pub type __in_out_result___wrap_iter_u32_ptr_u32_ptr = __in_out_result<__wrap_iter<*mut u32>, *mut u32>;

#[cfg(feature = "cctest")]
pub type __in_out_result_95b0 =
    __in_out_result<__wrap_iter<*mut *mut AllocationProfile_Node>, *mut *mut AllocationProfile_Node>;

#[cfg(feature = "v8")]
pub type __in_out_result_84d3 =
    __in_out_result<__wrap_iter<*mut MemoryRange>, back_insert_iterator<vector_MemoryRange>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_710b = __in_out_result<__wrap_iter<*mut NonTrivial_i32>, *mut NonTrivial_i32>;

pub type __in_out_result_4111 = __in_out_result<__wrap_iter<*mut AddressRegion>, *mut AddressRegion>;

#[cfg(feature = "unittests")]
pub type __in_out_result_1f23 = __in_out_result<__wrap_iter<*mut Handle<FixedArray>>, *mut Handle<FixedArray>>;

#[cfg(feature = "v8")]
pub type __in_out_result_9906 = __in_out_result<__wrap_iter<*mut Tagged_HeapObject>, *mut Tagged_HeapObject>;

#[cfg(feature = "v8")]
pub type __in_out_result_c35e = __in_out_result<__wrap_iter<*mut CaseInfo>, __wrap_iter<*mut CaseInfo>>;

#[cfg(feature = "torque_base")]
pub type __in_out_result_344f =
    __in_out_result<__wrap_iter<*mut ClassFieldExpression>, back_insert_iterator<vector_ClassFieldExpression>>;

#[cfg(feature = "torque_base")]
pub type __in_out_result_5d65 = __in_out_result<__wrap_iter<*mut *mut Declaration>, *mut *mut Declaration>;

#[cfg(feature = "torque_base")]
pub type __in_out_result_3c2d = __in_out_result<__wrap_iter<*mut Instruction>, *mut Instruction>;

#[cfg(feature = "torque_base")]
pub type __in_out_result_b5da =
    __in_out_result<__wrap_iter<*const *mut Method>, back_insert_iterator<vector_Method_ptr>>;

#[cfg(feature = "torque_base")]
pub type __in_out_result_1878 = __in_out_result<__wrap_iter<*mut TypeChecker>, *mut TypeChecker>;

#[cfg(feature = "torque_base")]
pub type __in_out_result_0b41 = __in_out_result<__wrap_iter<*mut VisitResult>, *mut VisitResult>;

#[cfg(feature = "v8")]
pub type __in_out_result_f256 = __in_out_result<__wrap_iter<*mut WasmCompilationUnit>, *mut WasmCompilationUnit>;

#[cfg(feature = "v8")]
pub type __in_out_result_5596 = __in_out_result<__wrap_iter<*mut WasmExport>, __wrap_iter<*mut WasmExport>>;

pub type __in_out_result_d2f4 =
    __in_out_result<move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>, *mut __Cr_unique_ptr_Task_abff1>;

#[cfg(feature = "v8")]
pub type __in_out_result_9e08 = __in_out_result<
    move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    *mut MemoryPool_PooledVirtualMemory,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_0927 = __in_out_result<move_iterator<__wrap_iter<*mut PooledPage>>, *mut PooledPage>;

#[cfg(feature = "v8")]
pub type __in_out_result_4490 =
    __in_out_result<move_iterator<__wrap_iter<*mut DeserializationUnit>>, *mut DeserializationUnit>;

#[cfg(feature = "v8")]
pub type __in_out_result_0aba =
    __in_out_result<move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>, *mut UnpublishedWasmCode>;

#[cfg(feature = "v8")]
pub type __in_out_result_16f0 =
    __in_out_result<*mut *mut pair<*const PendingAssessment, i32>, *mut *mut pair<*const PendingAssessment, i32>>;

#[cfg(feature = "v8")]
pub type __in_out_result_5388 = __in_out_result<*mut pair<*const PhiOp, OpIndex>, *mut pair<*const PhiOp, OpIndex>>;

pub type __in_out_result_96a3 = __in_out_result<*mut pair<i32, usize>, *mut pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type __in_out_result_2730 = __in_out_result<
    *mut pair<i32, *mut crate::src::maglev::maglev_ir::Node>,
    *mut pair<i32, *mut crate::src::maglev::maglev_ir::Node>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_d8d4 =
    __in_out_result<*mut *mut pair<i32, V8StackTraceId>, *mut *mut pair<i32, V8StackTraceId>>;

#[cfg(feature = "redline")]
pub type __in_out_result_6831 =
    __in_out_result<*mut pair<Builder_Slot, *mut Statement>, __wrap_iter_pair_Slot_Statement_ptr_ptr>;

#[cfg(feature = "redline")]
pub type __in_out_result_2ffd =
    __in_out_result<*mut pair<Builder_Slot, *mut Statement>, *mut pair<Builder_Slot, *mut Statement>>;

pub type __in_out_result_059a =
    __in_out_result<*mut pair_span_const_u8_span_const_u8, __wrap_iter<*mut pair_span_const_u8_span_const_u8>>;

#[cfg(feature = "v8")]
pub type __in_out_result_0abd =
    __in_out_result<*mut pair_span_const_u8_f2cd, __wrap_iter<*mut pair_span_const_u8_f2cd>>;

pub type __in_out_result_d22a = __in_out_result<*mut pair<usize, i32>, __wrap_iter_pair_usize_i32_ptr>;

pub type __in_out_result_2420 = __in_out_result<*mut pair<usize, i32>, *mut pair<usize, i32>>;

pub type __in_out_result_947e = __in_out_result<*mut *mut pair<usize, usize>, *mut *mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __in_out_result_e21d = __in_out_result<*mut pair<InstanceType, MapRef>, *mut pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type __in_out_result_c02b = __in_out_result<
    *mut pair<*mut ValueNode, crate::src::maglev::maglev_ir::Field>,
    *mut pair<*mut ValueNode, crate::src::maglev::maglev_ir::Field>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_80c2 = __in_out_result<
    *mut *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    *mut *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_8d70 = __in_out_result<
    *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __deque_iterator_fe89,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_6aa4 = __in_out_result<
    *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
>;

#[cfg(feature = "torque_base")]
pub type __in_out_result_ed49 =
    __in_out_result<reverse_iterator<*mut *const ExternMacro>, reverse_iterator<__wrap_iter<*mut *const ExternMacro>>>;

pub type __in_out_result_9bb8 = __in_out_result<reverse_iterator___wrap_iter_string_ptr, *mut basic_string<i8>>;

#[cfg(feature = "redline")]
pub type __in_out_result_deae = __in_out_result<
    reverse_iterator_pair_Slot_Statement_ptr_ptr,
    reverse_iterator<__wrap_iter_pair_Slot_Statement_ptr_ptr>,
>;

pub type __in_out_result_02b8 = __in_out_result<
    reverse_iterator<*mut pair_span_const_u8_span_const_u8>,
    reverse_iterator<__wrap_iter<*mut pair_span_const_u8_span_const_u8>>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_08ad = __in_out_result<
    reverse_iterator<*mut pair_span_const_u8_f2cd>,
    reverse_iterator<__wrap_iter<*mut pair_span_const_u8_f2cd>>,
>;

pub type __in_out_result_8c18 =
    __in_out_result<reverse_iterator_pair_usize_i32_ptr, reverse_iterator<__wrap_iter_pair_usize_i32_ptr>>;

#[cfg(feature = "testing")]
pub type __in_out_result_8f90 =
    __in_out_result<reverse_iterator<*mut *mut TestInfo>, reverse_iterator<__wrap_iter<*mut *mut TestInfo>>>;

pub type __in_out_result_91fa = __in_out_result<reverse_iterator<*mut u32>, reverse_iterator<__wrap_iter<*mut u32>>>;

#[cfg(feature = "v8")]
pub type __in_out_result_bf79 =
    __in_out_result<reverse_iterator<*mut CaseInfo>, reverse_iterator<__wrap_iter<*mut CaseInfo>>>;

#[cfg(feature = "v8")]
pub type __in_out_result_9038 =
    __in_out_result<reverse_iterator<*mut SwitchOp_Case>, reverse_iterator<*mut SwitchOp_Case>>;

#[cfg(feature = "v8")]
pub type __in_out_result_5f1b = __in_out_result<reverse_iterator<*mut *mut Tree>, reverse_iterator<*mut *mut Tree>>;

#[cfg(feature = "v8")]
pub type __in_out_result_84bb =
    __in_out_result<reverse_iterator<*mut WasmExport>, reverse_iterator<__wrap_iter<*mut WasmExport>>>;

#[cfg(feature = "v8")]
pub type __in_out_result_bb94 = __in_out_result<*mut shared_ptr<StackFrame>, *mut shared_ptr<StackFrame>>;

pub type __in_out_result_string_ptr_ptr_string_ptr_ptr =
    __in_out_result<*mut *mut basic_string<i8>, *mut *mut basic_string<i8>>;

#[cfg(feature = "testing")]
pub type __in_out_result_string_ptr_0f4e = __in_out_result<*mut basic_string<i8>, insert_iterator_unordered_set_string>;

#[cfg(feature = "testing")]
pub type __in_out_result_string_ptr_19fd = __in_out_result<*mut basic_string<i8>, insert_iterator<vector_string>>;

#[cfg(feature = "shell")]
pub type __in_out_result_string_ptr_a778 = __in_out_result<*mut basic_string<i8>, ostream_iterator_string>;

pub type __in_out_result_string_ptr_string_ptr = __in_out_result<*mut basic_string<i8>, *mut basic_string<i8>>;

pub type __in_out_result_string_view_ptr_string_view_ptr =
    __in_out_result<*mut basic_string_view<i8, char_traits_i8>, *mut basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "testing")]
pub type __in_out_result_TestInfo_ptr_ptr_37c9 = __in_out_result<*mut *mut TestInfo, __wrap_iter<*mut *mut TestInfo>>;

pub type __in_out_result_u32_ptr___wrap_iter_u32_ptr = __in_out_result<*mut u32, __wrap_iter<*mut u32>>;

pub type __in_out_result_u32_ptr_bcd9 = __in_out_result<*mut u32, back_insert_iterator<vector_BigO>>;

#[cfg(feature = "testing")]
pub type __in_out_result_5461 =
    __in_out_result<*mut Global<crate::include::v8_context::Context>, *mut Global<crate::include::v8_context::Context>>;

#[cfg(feature = "v8")]
pub type __in_out_result_MemoryRange_ptr_b1f4 =
    __in_out_result<*mut MemoryRange, back_insert_iterator<vector_MemoryRange>>;

#[cfg(feature = "v8")]
pub type __in_out_result_2e7b = __in_out_result<*mut base_Vector_d161b<u8>, *mut base_Vector_d161b<u8>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_dff9 =
    __in_out_result<*mut DirectHandleUnchecked<HeapNumber>, *mut DirectHandleUnchecked<HeapNumber>>;

#[cfg(feature = "v8")]
pub type __in_out_result_8b26 =
    __in_out_result<*mut DirectHandleUnchecked<JSGeneratorObject>, *mut DirectHandleUnchecked<JSGeneratorObject>>;

#[cfg(feature = "v8")]
pub type __in_out_result_ce0b = __in_out_result<*mut DirectHandleUnchecked<Map>, *mut DirectHandleUnchecked<Map>>;

#[cfg(feature = "v8")]
pub type __in_out_result_e1c7 = __in_out_result<*mut DirectHandleUnchecked<Object>, *mut DirectHandleUnchecked<Object>>;

#[cfg(feature = "v8")]
pub type __in_out_result_60ae = __in_out_result<
    *mut DirectHandleUnchecked<crate::src::objects::string::String_>,
    *mut DirectHandleUnchecked<crate::src::objects::string::String_>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_a617 = __in_out_result<*mut DirectHandleUnchecked<JSAny>, *mut DirectHandleUnchecked<JSAny>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_a2c0 = __in_out_result<*mut Handle<FixedArray>, *mut Handle<FixedArray>>;

#[cfg(feature = "v8")]
pub type __in_out_result_Handle_Map_ptr_Handle_Map_ptr = __in_out_result<*mut Handle<Map>, *mut Handle<Map>>;

#[cfg(feature = "v8")]
pub type __in_out_result_fc06 = __in_out_result<
    *mut *mut Handle<Module_InState_SourceTextModule_5_6>,
    *mut *mut Handle<Module_InState_SourceTextModule_5_6>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_53e1 = __in_out_result<*mut Handle<Object>, *mut Handle<Object>>;

#[cfg(feature = "v8")]
pub type __in_out_result_b88b = __in_out_result<*mut *mut Handle<TrustedObject>, *mut *mut Handle<TrustedObject>>;

#[cfg(feature = "v8")]
pub type __in_out_result_PageIterator_d919 = __in_out_result<
    PageIteratorImpl<NormalPage, *mut NormalPage>,
    back_insert_iterator<__Cr_vector_NormalPage_ptr_f8e8a>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_e258 =
    __in_out_result<*mut internal_Tagged_c3d49<Context>, *mut internal_Tagged_c3d49<Context>>;

#[cfg(feature = "v8")]
pub type __in_out_result_Tagged_Map_ptr_Tagged_Map_ptr =
    __in_out_result<*mut internal_Tagged_c3d49<Map>, *mut internal_Tagged_c3d49<Map>>;

#[cfg(feature = "v8")]
pub type __in_out_result_c403 =
    __in_out_result<*mut internal_Tagged_c3d49<NativeContext>, *mut internal_Tagged_c3d49<NativeContext>>;

#[cfg(feature = "v8")]
pub type __in_out_result_1fa1 = __in_out_result<
    *mut internal_Tagged_c3d49<crate::src::objects::string::String_>,
    *mut internal_Tagged_c3d49<crate::src::objects::string::String_>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_CaseInfo_ptr_2337 = __in_out_result<*mut CaseInfo, __wrap_iter<*mut CaseInfo>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_62bd = __in_out_result<
    *mut *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
    *mut *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_2e9b =
    __in_out_result<*mut *mut SnapshotTable_SnapshotData<bool>, *mut *mut SnapshotTable_SnapshotData<bool>>;

#[cfg(feature = "v8")]
pub type __in_out_result_94b5 = __in_out_result<
    *mut *mut SnapshotTable_SnapshotData<*const ValueNode>,
    *mut *mut SnapshotTable_SnapshotData<*const ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type __in_out_result_60e2 = __in_out_result<
    *mut *mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
    *mut *mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "unittests")]
pub type __in_out_result_d6c7 =
    __in_out_result<*mut *mut SnapshotTable_SnapshotData<i32>, *mut *mut SnapshotTable_SnapshotData<i32>>;

#[cfg(feature = "v8")]
pub type __in_out_result_c155 = __in_out_result<
    *mut *mut SnapshotTable_SnapshotData<MapMaskAndOr>,
    *mut *mut SnapshotTable_SnapshotData<MapMaskAndOr>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_e962 = __in_out_result<
    *mut *mut SnapshotTable_SnapshotData<OpIndex, KeyData>,
    *mut *mut SnapshotTable_SnapshotData<OpIndex, KeyData>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_68b3 = __in_out_result<
    *mut *mut SnapshotTable_SnapshotData<OpIndex, VariableData>,
    *mut *mut SnapshotTable_SnapshotData<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_f59a = __in_out_result<
    *mut *mut SnapshotTable_SnapshotData<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
    *mut *mut SnapshotTable_SnapshotData<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_0ea0 = __in_out_result<
    *mut *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_a235 =
    __in_out_result<*mut *mut SnapshotTable_SnapshotData<Type>, *mut *mut SnapshotTable_SnapshotData<Type>>;

#[cfg(feature = "v8")]
pub type __in_out_result_8d5c = __in_out_result<
    *mut *mut SnapshotTable_SnapshotData<*mut ValueNode>,
    *mut *mut SnapshotTable_SnapshotData<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __Cr___in_out_result_Snapshot_ptr_Snapshot_ptr_5ca1d = __in_out_result<
    *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_f5a7 = __in_out_result<
    *mut *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type __Cr___in_out_result_Snapshot_ptr_Snapshot_ptr_b38d9 =
    __in_out_result<*mut SnapshotTable_Snapshot<ValueType>, *mut SnapshotTable_Snapshot<ValueType>>;

#[cfg(feature = "v8")]
pub type __in_out_result_535d =
    __in_out_result<*mut *mut SnapshotTable_SnapshotData<ValueType>, *mut *mut SnapshotTable_SnapshotData<ValueType>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_a59f = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        bool,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    >,
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        bool,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_b64d = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<bool>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<bool>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_2efa = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type __in_out_result_f862 = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "unittests")]
pub type __in_out_result_d3f4 = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<i32>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<i32>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_a4b9 = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_026b = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_3ffb = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_2a09 = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_a148 = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_e9af = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<Type>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<Type>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_6eed = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_7d22 = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_9723 = __in_out_result<
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<ValueType>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<ValueType>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_V_BigInt_ptr_V_BigInt_ptr = __in_out_result<*mut V<BigInt>, *mut V<BigInt>>;

#[cfg(feature = "v8")]
pub type __in_out_result_V_Boolean_ptr_V_Boolean_ptr = __in_out_result<*mut V<Boolean>, *mut V<Boolean>>;

#[cfg(feature = "v8")]
pub type __in_out_result_V_HeapObject_ptr_2457 = __in_out_result<*mut V<HeapObject>, *mut V<HeapObject>>;

#[cfg(feature = "v8")]
pub type __in_out_result_6698 = __in_out_result<*mut V<InternalizedString>, *mut V<InternalizedString>>;

#[cfg(feature = "v8")]
pub type __in_out_result_V_Map_ptr_V_Map_ptr = __in_out_result<*mut V<Map>, *mut V<Map>>;

#[cfg(feature = "v8")]
pub type __in_out_result_V_Object_ptr_OpIndex_ptr = __in_out_result<*mut V<Object>, *mut OpIndex>;

#[cfg(feature = "v8")]
pub type __in_out_result_V_Object_ptr_V_Object_ptr = __in_out_result<*mut V<Object>, *mut V<Object>>;

#[cfg(feature = "v8")]
pub type __in_out_result_V_Smi_ptr_V_Smi_ptr = __in_out_result<*mut V<Smi>, *mut V<Smi>>;

#[cfg(feature = "v8")]
pub type __in_out_result_V_String__ptr_V_String__ptr =
    __in_out_result<*mut V<crate::src::objects::string::String_>, *mut V<crate::src::objects::string::String_>>;

#[cfg(feature = "v8")]
pub type __Cr___in_out_result_563d_0563d =
    __in_out_result<*mut V<Union_Smi_HeapNumber_Undefined>, *mut V<Union_Smi_HeapNumber_Undefined>>;

#[cfg(feature = "v8")]
pub type __in_out_result_d7aa = __in_out_result<*mut V<WasmFuncRef>, *mut V<WasmFuncRef>>;

#[cfg(feature = "v8")]
pub type __in_out_result_V_Any_ptr_V_Any_ptr = __in_out_result<*mut V<Any>, *mut V<Any>>;

#[cfg(feature = "v8")]
pub type __in_out_result_V_Float64_ptr_V_Float64_ptr =
    __in_out_result<*mut V<FloatWithBits<64>>, *mut V<FloatWithBits<64>>>;

#[cfg(feature = "v8")]
pub type __in_out_result_V_Word32_ptr_V_Word32_ptr =
    __in_out_result<*mut V<WordWithBits<32>>, *mut V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __in_out_result_V_Word64_ptr_V_Word64_ptr =
    __in_out_result<*mut V<WordWithBits<64>>, *mut V<WordWithBits<64>>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_LeafNode_ptr_ptr_e8e4 =
    __in_out_result<*mut *mut maglev_KnaMap_LeafNode_cfed5<i32, i32>, *mut *mut maglev_KnaMap_LeafNode_cfed5<i32, i32>>;

#[cfg(feature = "unittests")]
pub type __in_out_result_4e23 =
    __in_out_result<*mut *mut KnaMap_TreeNodeBase<i32, i32>, *mut *mut KnaMap_TreeNodeBase<i32, i32>>;

#[cfg(feature = "v8")]
pub type __in_out_result_LeafNode_ptr_ptr_cc15 = __in_out_result<
    *mut *mut maglev_KnaMap_LeafNode_9747f<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<tuple_ValueNode_ptr_i32, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_d874 = __in_out_result<
    *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_LeafNode_ptr_ptr_65d8 = __in_out_result<
    *mut *mut maglev_KnaMap_LeafNode_9747f<u32, KnownNodeAspects_AvailableExpression>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<u32, KnownNodeAspects_AvailableExpression>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_5930 = __in_out_result<
    *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>,
    *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_LeafNode_ptr_ptr_5660 = __in_out_result<
    *mut *mut maglev_KnaMap_LeafNode_9747f<PropertyKey, KnaMap_ValueNode_ptr_ValueNode_ptr>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<PropertyKey, KnaMap_ValueNode_ptr_ValueNode_ptr>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_d06c = __in_out_result<
    *mut *mut KnaMap_TreeNodeBase<PropertyKey, KnaMap_ValueNode_ptr_ValueNode_ptr>,
    *mut *mut KnaMap_TreeNodeBase<PropertyKey, KnaMap_ValueNode_ptr_ValueNode_ptr>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_LeafNode_ptr_ptr_dac5 = __in_out_result<
    *mut *mut maglev_KnaMap_LeafNode_9747f<*mut ValueNode, NodeInfo>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<*mut ValueNode, NodeInfo>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_5443 = __in_out_result<
    *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>,
    *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_LeafNode_ptr_ptr_c1c5 = __in_out_result<
    *mut *mut maglev_KnaMap_LeafNode_9747f<*mut ValueNode, *mut ValueNode>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<*mut ValueNode, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_a253 = __in_out_result<
    *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
    *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __in_out_result_8d39 = __in_out_result<
    *const *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    *mut *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

#[cfg(feature = "torque_base")]
pub type __in_out_result_07df = __in_out_result<*const *mut Binding<LocalLabel>, *mut *mut Binding<LocalLabel>>;

#[cfg(feature = "v8")]
pub type __in_out_result_WasmExport_ptr_33b2 = __in_out_result<*mut WasmExport, __wrap_iter<*mut WasmExport>>;
