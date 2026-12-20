// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h, third_party/libc++/src/include/__iterator/advance.h, third_party/libc++/src/include/__iterator/back_insert_iterator.h, third_party/libc++/src/include/__iterator/data.h, third_party/libc++/src/include/__iterator/distance.h, third_party/libc++/src/include/__iterator/erase_if_container.h, third_party/libc++/src/include/__iterator/insert_iterator.h, third_party/libc++/src/include/__iterator/istreambuf_iterator.h, third_party/libc++/src/include/__iterator/iter_move.h, third_party/libc++/src/include/__iterator/iter_swap.h, third_party/libc++/src/include/__iterator/iterator_traits.h, third_party/libc++/src/include/__iterator/move_iterator.h, third_party/libc++/src/include/__iterator/next.h, third_party/libc++/src/include/__iterator/ostreambuf_iterator.h, third_party/libc++/src/include/__iterator/prev.h, third_party/libc++/src/include/__iterator/reverse_access.h, third_party/libc++/src/include/__iterator/reverse_iterator.h, third_party/libc++/src/include/__iterator/size.h, third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::copies::lib::istream::basic_istream;
use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::fast::scope;
use crate::include::v8_local_handle;
use crate::lib::{hash_table, map, tree};
use crate::lib::algorithm::__in_out_result;
use crate::lib::array::{Array0, Array0_2, Array0_3, array};
use crate::lib::bit_reference::{Call, __bit_iterator};
use crate::lib::compare::strong_ordering;
use crate::lib::deque::DequeIteratorString_2;
use crate::lib::hash_table::{HashNodeI8CharTraits, __hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::basic_ios;
use crate::lib::list::__list_iterator;
use crate::lib::map::{Arrow, MapI32I32PairAllocator, __map_const_iterator, __map_iterator};
use crate::lib::memory::{UniquePtrTask, allocator, shared_ptr};
use crate::lib::optional::optional_2;
use crate::lib::ostream::basic_ostream;
use crate::lib::set::SetI32Allocator;
use crate::lib::span::span;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::{BasicStringShortI8, CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeIteratorI32I32ValueType, TreeNodeI32I32, __tree_const_iterator, __tree_node_2, ne_tree_const_iterator,
};
use crate::lib::tuple::{tuple, tuple_2};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{PairU32ConstU8, pair};
use crate::lib::vector::{
    VectorI32Allocator, VectorI8Allocator, VectorStringAllocator, VectorU16Allocator, VectorU32Allocator,
    VectorWasmType, vector,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::small_vector;
use crate::src::base::iterator::{Dec, DerefPtrIterator, iterator_range};
use crate::src::base::small_vector::{PushBack, SmallVector};
use crate::src::base::unique_array::Eq;
use crate::src::codegen::handler_table::{AddAssign, LookupReturnIterator};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::sandbox::segmented_table;
use crate::src::sandbox::segmented_table::{SegmentedTableSegment, WriteIterator};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Ne;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::BuilderSlot;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "testing")]
use crate::lib::filesystem::path;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, MatcherString};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoInstantiationInfo;
#[cfg(feature = "tests")]
use crate::lib::format::__output_buffer;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::SourcePosition;
#[cfg(feature = "unittests")]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "unittests")]
use crate::lib::absl::functional::any_invocable::AnyInvocable;
#[cfg(feature = "unittests")]
use crate::lib::absl::functional::internal::any_invocable::{CoreImplStringView, Impl_2};
#[cfg(feature = "unittests")]
use crate::lib::optional::OptionalMoveBaseASTNode;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleBoolValueType, TupleMachineRepresentationTuple, TupleSharedFlagStrongAliasValueType};
#[cfg(feature = "unittests")]
use crate::lib::vector::VectorStringMatcherAllocator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::small_vector_unittest::NonTrivial;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::MachineStoreOperatorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::iterator::{begin_string_view, begin_u8, end_string_view, end_u8, size_i32};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{EphemeronKey, EphemeronValue};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::BytecodeGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_7;
#[cfg(feature = "unittests")]
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalid, FunctionBodyDecoderTestAtomicInvalidPacked,
    FunctionBodyDecoderTestAtomicRMWInvalid, FunctionBodyDecoderTestOnBothMemoryTypes, FunctionBodyDecoderTestTable64,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::cppgc::visitor::EphemeronPair;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::V8StackTraceId;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::{JSEntryStub, MemoryRange};
#[cfg(feature = "v8")]
use crate::lib::concepts::SWAP;
#[cfg(feature = "v8")]
use crate::lib::deque::DequeIteratorDefaultForegroundTaskRunnerNestabilityPairRef;
#[cfg(feature = "v8")]
use crate::lib::memory::UniquePtrDictionaryValue;
#[cfg(feature = "v8")]
use crate::lib::ranges::{eq_iterator, transform_view_iterator};
#[cfg(feature = "v8")]
use crate::lib::tree::TreeConstIteratorStr;
#[cfg(feature = "v8")]
use crate::lib::vector::VectorMemoryRange;
#[cfg(feature = "v8")]
use crate::src::ast::ast::Expression;
#[cfg(feature = "v8")]
use crate::src::ast::variables::Variable;
#[cfg(feature = "v8")]
use crate::src::base::threaded_list;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::SmallVectorZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::vector::{ConstVector, Vector};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::reglist_base::{RegListBase, RegListBaseReverseIterator};
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::Register;
#[cfg(feature = "v8")]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
use crate::src::compiler::node;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::LocationOperand;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::{ArchInstResource, ScheduleGraphNode};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::LoopInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::ElementAccess;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::{graph, wasm_load_elimination_reducer};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::OperationIterator;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::KeyData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableLogEntry, SnapshotTableSnapshotData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::copies::lib::iterator;
#[cfg(feature = "v8")]
use crate::src::copies::lib::iterator::{
    data_string_view, rbegin_register_repeat_iterator_iterator_range, rend_register_repeat_iterator_iterator_range,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::vector::VectorBoolAllocator;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl::Flag;
#[cfg(feature = "v8")]
use crate::src::handles::global_handles::{GlobalHandlesNode, PendingPhantomCallback};
#[cfg(feature = "v8")]
use crate::src::heap::base::worklist::WorklistLocal;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunnerNestability;
#[cfg(feature = "v8")]
use crate::src::maglev::hamt::IteratorStackEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_assembler::RepeatIterator;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{Input, Node, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_kna_map::KnaMap_2;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::SubgraphBaseVariable;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::DeclarationParsingResultDeclaration;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner_character_streams::ChunkedStreamChunk;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime::FunctionId;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::tasks::cancelable_task::TryAbortResult;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::AddressType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
use crate::src::wasm::well_known_imports::WellKnownImport;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::SmallZoneVector;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::btree::{btree_iterator, btree_node};

#[inline]
pub unsafe fn begin_const<_Tp: Copy, const NP: usize>(__array: *const [_Tp; NP]) -> *const _Tp { __array as *const _Tp }

#[inline]
pub unsafe fn begin<_Tp: Copy, const NP: usize>(__array: *mut [_Tp; NP]) -> *mut _Tp { __array as *mut _Tp }

#[inline]
pub unsafe fn end_const<_Tp: Copy, const NP: usize>(__array: *const [_Tp; NP]) -> *const _Tp {
    (__array as *const _Tp).add(NP)
}

#[inline]
pub unsafe fn end<_Tp: Copy, const NP: usize>(__array: *mut [_Tp; NP]) -> *mut _Tp { (__array as *mut _Tp).add(NP) }

#[inline]
pub unsafe fn begin_ref_u8<T: Copy>(__c: span<u8, T>) -> __wrap_iter<T> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_ref<_Cp: Copy, T: Copy>(__c: *mut _Cp) -> T
where
    _Cp: small_vector::Begin<*mut _Cp, T>,
{
    // --------
    <_Cp as small_vector::Begin<*mut _Cp, T>>::begin(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn begin_ref_vector<T: Copy>(__c: ConstVector<T>) -> *const T {
    // --------
    __c.begin()
}

pub trait Begin_2<T>: Sized {
    unsafe fn begin(__c: Self) -> *const T;
}

#[inline]
pub unsafe fn begin_ref_iterator_range<T: Copy>(__c: *mut iterator_range<T>) -> T {
    // --------
    iterator_range::<T>::begin_2(__c)
}

#[cfg(feature = "v8")]
impl<T: Copy> Begin_2<T> for ConstVector<T> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> *const T { begin_ref_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl Begin_2<bool> for iterator_range<*const bool> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> *const bool { iterator::begin(__c) }
}

#[inline]
pub unsafe fn begin_2<_Cp: Copy, T: Copy>(__c: *const _Cp) -> T
where
    _Cp: small_vector::Begin<*const _Cp, T>,
{
    // --------
    <_Cp as small_vector::Begin<*const _Cp, T>>::begin(__c)
}

pub trait Begin<T, _Cp>: Sized {
    unsafe fn begin(__c: Self) -> T;
}

#[inline]
pub unsafe fn begin_initializer_list<T: Copy>(__c: initializer_list<T>) -> *const T {
    // --------
    __c.begin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn begin_vector<T: Copy>(__c: ConstVector<T>) -> *const T {
    // --------
    __c.begin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn begin_vector_2<T: Copy>(__c: Vector<T>) -> *mut T {
    // --------
    __c.begin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn begin_small_zone_vector<T: Copy, const N: usize>(__c: *const SmallZoneVector<T, N>) -> *const T {
    // --------
    SmallVectorZoneAllocator::<T, N>::begin_const(__c as *const SmallVectorZoneAllocator<T, N>)
}

impl<T: Copy, _Cp: Copy> Begin<T, _Cp> for *const _Cp
where
    _Cp: small_vector::Begin<Self, T>,
{
    #[inline(always)]
    unsafe fn begin(__c: Self) -> T { begin_2::<_Cp, T>(__c) }
}

#[cfg(feature = "unittests")]
impl Begin<__wrap_iter<*const u8>, Array0<u8, 1>> for Array0<u8, 1> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> __wrap_iter<*const u8> { begin_u8(__c) }
}

impl<T: Copy> Begin<*const T, initializer_list<T>> for initializer_list<T> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> *const T { begin_initializer_list::<T>(__c) }
}

#[cfg(feature = "unittests")]
impl Begin<__wrap_iter<*const i8>, basic_string_view<i8, CharTraitsI8>> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> __wrap_iter<*const i8> { begin_string_view(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Begin<*const T, ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> *const T { begin_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Begin<*mut T, Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> *mut T { begin_vector_2::<T>(__c) }
}

#[inline]
pub unsafe fn end_ref<_Cp: Copy, T: Copy>(__c: *mut _Cp) -> T
where
    _Cp: small_vector::End<*mut _Cp, T>,
{
    // --------
    <_Cp as small_vector::End<*mut _Cp, T>>::end(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_ref_vector<T: Copy>(__c: ConstVector<T>) -> *const T {
    // --------
    __c.end()
}

pub trait End_2<T>: Sized {
    unsafe fn end(__c: Self) -> *const T;
}

#[inline]
pub unsafe fn end_ref_iterator_range<T: Copy>(__c: *mut iterator_range<T>) -> T {
    // --------
    iterator_range::<T>::end_2(__c)
}

#[cfg(feature = "v8")]
impl<T: Copy> End_2<T> for ConstVector<T> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> *const T { end_ref_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl End_2<bool> for iterator_range<*const bool> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> *const bool { iterator::end(__c) }
}

#[inline]
pub unsafe fn end_2<_Cp: Copy, T: Copy>(__c: *const _Cp) -> T
where
    _Cp: small_vector::End<*const _Cp, T>,
{
    // --------
    <_Cp as small_vector::End<*const _Cp, T>>::end(__c)
}

pub trait End<T, _Cp>: Sized {
    unsafe fn end(__c: Self) -> T;
}

#[inline]
pub unsafe fn end_initializer_list<T: Copy>(__c: initializer_list<T>) -> *const T {
    // --------
    __c.end()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_vector<T: Copy>(__c: ConstVector<T>) -> *const T {
    // --------
    __c.end()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_vector_2<T: Copy>(__c: Vector<T>) -> *mut T {
    // --------
    __c.end()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_small_zone_vector<T: Copy, const N: usize>(__c: *const SmallZoneVector<T, N>) -> *const T {
    // --------
    SmallVectorZoneAllocator::<T, N>::end_const(__c as *const SmallVectorZoneAllocator<T, N>)
}

impl<T: Copy, _Cp: Copy> End<T, _Cp> for *const _Cp
where
    _Cp: small_vector::End<Self, T>,
{
    #[inline(always)]
    unsafe fn end(__c: Self) -> T { end_2::<_Cp, T>(__c) }
}

#[cfg(feature = "unittests")]
impl End<__wrap_iter<*const u8>, Array0<u8, 1>> for Array0<u8, 1> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> __wrap_iter<*const u8> { end_u8(__c) }
}

impl<T: Copy> End<*const T, initializer_list<T>> for initializer_list<T> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> *const T { end_initializer_list::<T>(__c) }
}

#[cfg(feature = "unittests")]
impl End<__wrap_iter<*const i8>, basic_string_view<i8, CharTraitsI8>> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> __wrap_iter<*const i8> { end_string_view(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> End<*const T, ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> *const T { end_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> End<*mut T, Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> *mut T { end_vector_2::<T>(__c) }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn cbegin<T: Copy>(__c: ConstVector<T>) -> *const T { begin_vector::<T>(__c) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn cend<T: Copy>(__c: ConstVector<T>) -> *const T { end_vector::<T>(__c) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __advance<_InputIter: Copy>(__i: *mut _InputIter, mut __n: isize, p3: input_iterator_tag)
where
    _InputIter: threaded_list::Inc,
{
    while __n > 0 {
        <_InputIter as threaded_list::Inc>::inc(__i);
        __n -= 1;
    }
}

#[inline]
pub unsafe fn __advance_bidirectional_iterator_tag<_BiDirIter: Copy>(
    __i: *mut _BiDirIter,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) where
    _BiDirIter: segmented_table::Inc + Dec,
{
    if __n >= 0 {
        while __n > 0 {
            <_BiDirIter as segmented_table::Inc>::inc(__i);
            __n -= 1;
        }
    } else {
        while __n < 0 {
            <_BiDirIter as Dec>::dec(__i);
            __n += 1;
        }
    }
}

pub trait Advance_2<T, const N: isize>: Sized {
    unsafe fn __advance(__i: Self, __n: isize, p3: T);
}

impl<_BiDirIter: Copy> Advance_2<bidirectional_iterator_tag, 0> for *mut _BiDirIter
where
    _BiDirIter: segmented_table::Inc + Dec,
{
    #[inline(always)]
    unsafe fn __advance(__i: Self, __n: isize, p3: bidirectional_iterator_tag) {
        __advance_bidirectional_iterator_tag::<_BiDirIter>(__i, __n, p3)
    }
}

#[inline]
pub unsafe fn __advance_random_access_iterator_tag<_RandIter: Copy, const N: isize>(
    __i: *mut _RandIter,
    __n: isize,
    p3: random_access_iterator_tag,
) where
    _RandIter: AddAssign<N>,
{
    <_RandIter as AddAssign<N>>::add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_random_access_iterator_tag_ptr<T: Copy>(
    __i: *mut *mut T,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_random_access_iterator_tag_2<T: Copy>(
    __i: *mut *const T,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

impl<_RandIter: Copy, const N: isize> Advance_2<random_access_iterator_tag, N> for *mut _RandIter
where
    _RandIter: AddAssign<N>,
{
    #[inline(always)]
    unsafe fn __advance(__i: Self, __n: isize, p3: random_access_iterator_tag) {
        __advance_random_access_iterator_tag::<_RandIter, N>(__i, __n, p3)
    }
}

#[inline]
pub unsafe fn advance<_InputIter: Copy, T: Copy, const N: isize>(__i: *mut _InputIter, __orig_n: isize)
where
    *mut _InputIter: Advance_2<T, N>,
{
    let n = __orig_n;
    <*mut _InputIter as Advance_2<T, N>>::__advance(__i, n, rt::zeroed::<T>());
}

pub trait Advance: Sized {
    unsafe fn advance(__i: Self, __orig_n: isize);
}

#[inline]
pub unsafe fn advance_ptr<T: Copy>(__i: *mut *mut T, __orig_n: isize) {
    let n = __orig_n;
    __advance_random_access_iterator_tag_ptr::<T>(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_2<T: Copy>(__i: *mut *const T, __orig_n: isize) {
    let n = __orig_n;
    __advance_random_access_iterator_tag_2::<T>(__i, n, rt::zeroed!(random_access_iterator_tag));
}

impl Advance for *mut LookupReturnIterator {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<LookupReturnIterator, random_access_iterator_tag, 0>(__i, __orig_n)
    }
}

#[cfg(feature = "v8")]
impl Advance for *mut btree_iterator<*mut PairU32ConstU8, *mut btree_node> {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<btree_iterator<*mut PairU32ConstU8, *mut btree_node>, bidirectional_iterator_tag, 0>(__i, __orig_n)
    }
}

#[cfg(feature = "v8")]
impl Advance for *mut DequeIteratorDefaultForegroundTaskRunnerNestabilityPairRef {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<DequeIteratorDefaultForegroundTaskRunnerNestabilityPairRef, random_access_iterator_tag, 32>(
            __i, __orig_n,
        )
    }
}

impl<T: Copy> Advance for *mut __list_iterator<T> {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<__list_iterator<T>, bidirectional_iterator_tag, 0>(__i, __orig_n)
    }
}

#[cfg(feature = "v8")]
impl Advance for *mut __map_const_iterator<TreeConstIteratorStr> {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<__map_const_iterator<TreeConstIteratorStr>, bidirectional_iterator_tag, 0>(__i, __orig_n)
    }
}

impl<T: Copy, U: Copy> Advance for *mut __tree_const_iterator<T, *mut U> {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<__tree_const_iterator<T, *mut U>, bidirectional_iterator_tag, 0>(__i, __orig_n)
    }
}

impl<T: Copy> Advance for *mut __wrap_iter<T>
where
    __wrap_iter<T>: AddAssign<0>,
{
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<__wrap_iter<T>, random_access_iterator_tag, 0>(__i, __orig_n)
    }
}

impl<T: Copy> Advance for *mut move_iterator<__wrap_iter<*mut T>> {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<move_iterator<__wrap_iter<*mut T>>, random_access_iterator_tag, 0>(__i, __orig_n)
    }
}

#[cfg(feature = "torque_base")]
impl Advance for *mut ReverseIteratorString_2 {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<ReverseIteratorString_2, random_access_iterator_tag, 0>(__i, __orig_n)
    }
}

impl<T: Copy, const N: usize> Advance for *mut WriteIterator<T, N> {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) {
        advance::<WriteIterator<T, N>, bidirectional_iterator_tag, 0>(__i, __orig_n)
    }
}

impl<T: Copy> Advance for *mut *mut T {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) { advance_ptr::<T>(__i, __orig_n) }
}

impl<T: Copy> Advance for *mut *const T {
    #[inline(always)]
    unsafe fn advance(__i: Self, __orig_n: isize) { advance_2::<T>(__i, __orig_n) }
}

// [range.iter.op.advance]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __advance {
    pub _empty: u8,
}

impl __advance {
    /// Preconditions: Either `assignable_from<I&, S> || sized_sentinel_for<S, I>` is modeled, or [i, bound_sentinel)
    /// denotes a range.
    #[inline]
    pub unsafe fn call_ptr<T: Copy>(self, __i: *mut *mut T, __bound_sentinel: *mut T) {
        // If `I` and `S` model `assignable_from<I&, S>`, equivalent to `i = std::move(bound_sentinel)`.
        // Otherwise, if `S` and `I` model `sized_sentinel_for<S, I>`, equivalent to `ranges::advance(i, bound_sentinel -
        // i)`.
        *__i = __bound_sentinel;
    }
}

pub const ADVANCE: __advance = __advance { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator<_Container> {
    pub container: *mut _Container,
}

#[cfg(feature = "v8")]
pub type BackInsertIteratorScheduleGraphNode = back_insert_iterator<SmallVector<*mut ScheduleGraphNode, 8>>;

impl<_Container: Copy> back_insert_iterator<_Container> {
    #[inline]
    pub unsafe fn new(__x: *mut _Container) -> Self { Self { container: __x } }

    #[inline]
    pub unsafe fn assign<T: Copy>(this: *mut Self, __value: T) -> *mut Self
    where
        _Container: PushBack<T, 0>,
    {
        <_Container as PushBack<T, 0>>::push_back((*this).container, __value);
        this
    }

    #[inline]
    pub unsafe fn assign_move_move<T: Copy>(this: *mut Self, __value: T) -> *mut Self
    where
        _Container: PushBack<T, 0>,
    {
        <_Container as PushBack<T, 0>>::push_back((*this).container, __value);
        this
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self { *this }
}

impl<T: Copy> back_insert_iterator<vector<T, allocator<T>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_2(this: *mut Self, __value: T) -> *mut Self
    where
        __split_buffer<T>: rt::Destroy,
    {
        vector::<T, allocator<T>>::push_back_3((*this).container, __value);
        this
    }

    #[inline]
    pub unsafe fn assign_3(this: *mut Self, __value: T) -> *mut Self
    where
        __split_buffer<T>: rt::Destroy,
    {
        vector::<T, allocator<T>>::push_back((*this).container, __value);
        this
    }
}

#[cfg(feature = "testing")]
impl<T: Copy> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __value: *mut Matcher<*const T, T>) -> *mut Self
    where
        __split_buffer<Matcher<*const T, T>>: rt::Destroy,
        Matcher<*const T, T>: New<*mut Matcher<*const T, T>, false, (), (), (), false>,
    {
        vector::<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>::push_back_move_matcher_move(
            (*this).container,
            __value,
        );
        this
    }
}

pub trait Assign<T>: Sized {
    unsafe fn assign(this: *mut Self, __value: T) -> *mut Self;
}

#[cfg(feature = "tests")]
impl Assign<i8> for back_insert_iterator<__output_buffer> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: i8) -> *mut Self {
        back_insert_iterator::<__output_buffer>::assign::<i8>(this, __value)
    }
}

impl Assign<i8> for back_insert_iterator<basic_string<i8>> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: i8) -> *mut Self {
        back_insert_iterator::<basic_string<i8>>::assign::<i8>(this, __value)
    }
}

#[cfg(feature = "v8")]
impl Assign<*mut ScheduleGraphNode> for BackInsertIteratorScheduleGraphNode {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: *mut ScheduleGraphNode) -> *mut Self {
        BackInsertIteratorScheduleGraphNode::assign::<*mut ScheduleGraphNode>(this, __value)
    }
}

#[cfg(feature = "unittests")]
impl Assign<i8> for back_insert_iterator<VectorI8Allocator> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: i8) -> *mut Self {
        back_insert_iterator::<VectorI8Allocator>::assign_2(this, __value)
    }
}

#[cfg(feature = "unittests")]
impl Assign<u8> for back_insert_iterator<VectorWasmType> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: u8) -> *mut Self {
        back_insert_iterator::<VectorWasmType>::assign_2(this, __value)
    }
}

#[cfg(feature = "unittests")]
impl Assign<i32> for back_insert_iterator<VectorI32Allocator> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: i32) -> *mut Self {
        back_insert_iterator::<VectorI32Allocator>::assign_3(this, __value)
    }
}

#[cfg(feature = "v8")]
impl Assign<u32> for back_insert_iterator<VectorU32Allocator> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: u32) -> *mut Self {
        back_insert_iterator::<VectorU32Allocator>::assign_3(this, __value)
    }
}

#[cfg(feature = "unittests")]
impl Assign<u16> for back_insert_iterator<VectorU16Allocator> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: u16) -> *mut Self {
        back_insert_iterator::<VectorU16Allocator>::assign_3(this, __value)
    }
}

#[cfg(feature = "v8")]
impl Assign<MemoryRange> for back_insert_iterator<VectorMemoryRange> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: MemoryRange) -> *mut Self {
        back_insert_iterator::<VectorMemoryRange>::assign_3(this, __value)
    }
}

pub trait Assign_2<T>: Sized {
    unsafe fn assign(this: *mut Self, __value: *mut T) -> *mut Self;
}

#[cfg(feature = "unittests")]
impl<T: Copy> Assign_2<Matcher<*const T, T>>
    for back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
where
    __split_buffer<Matcher<*const T, T>>: rt::Destroy,
    Matcher<*const T, T>: New<*mut Matcher<*const T, T>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: *mut Matcher<*const T, T>) -> *mut Self {
        back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::assign_move(
            this, __value,
        )
    }
}

#[cfg(feature = "unittests")]
impl Assign_2<MatcherString> for back_insert_iterator<VectorStringMatcherAllocator> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: *mut MatcherString) -> *mut Self {
        back_insert_iterator::<VectorStringMatcherAllocator>::assign_move_string_matcher_vector(this, __value)
    }
}

#[inline]
pub unsafe fn back_inserter<_Container: Copy>(__x: *mut _Container) -> back_insert_iterator<_Container> {
    back_insert_iterator::<_Container>::new(__x)
}

#[inline]
pub unsafe fn data<_Cont: Copy, T: Copy>(__c: *mut _Cont) -> *mut T
where
    _Cont: v8_local_handle::Data<*mut _Cont, *mut T>,
{
    <_Cont as v8_local_handle::Data<*mut _Cont, *mut T>>::data(__c)
}

#[inline]
pub unsafe fn data_2<_Cont: Copy, T: Copy>(__c: *mut _Cont) -> T
where
    _Cont: v8_local_handle::Data<*const _Cont, T>,
{
    <_Cont as v8_local_handle::Data<*const _Cont, T>>::data(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_small_zone_vector<T: Copy, const N: usize>(__c: *mut SmallZoneVector<T, N>) -> *mut T {
    SmallVectorZoneAllocator::<T, N>::data(__c as *mut SmallVectorZoneAllocator<T, N>)
}

#[inline]
pub unsafe fn data_c_array<T: Copy>(__c: Array0<T, 1>) -> *const T { __c.data_const() }

pub trait Data<T, _Cont>: Sized {
    unsafe fn data(__c: Self) -> T;
}

#[inline]
pub unsafe fn data_c<_Cont: Copy, T: Copy>(__c: *const _Cont) -> T
where
    _Cont: v8_local_handle::Data<*const _Cont, T>,
{
    <_Cont as v8_local_handle::Data<*const _Cont, T>>::data(__c)
}

#[inline]
pub unsafe fn data_c_span<T: Copy>(__c: span<T, *const T>) -> *const T { __c.data() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_c_vector<T: Copy>(__c: ConstVector<T>) -> *const T { __c.data() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_c_vector_2<T: Copy>(__c: Vector<T>) -> *mut T { __c.data() }

impl<T: Copy> Data<*const T, Array0<T, 1>> for Array0<T, 1> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> *const T { data_c_array::<T>(__c) }
}

impl<T: Copy, _Cont: Copy> Data<T, _Cont> for *const _Cont
where
    _Cont: v8_local_handle::Data<Self, T>,
{
    #[inline(always)]
    unsafe fn data(__c: Self) -> T { data_c::<_Cont, T>(__c) }
}

impl<T: Copy> Data<*const T, span<T, *const T>> for span<T, *const T> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> *const T { data_c_span::<T>(__c) }
}

#[cfg(feature = "v8")]
impl Data<*const i8, basic_string_view<i8, CharTraitsI8>> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> *const i8 { data_string_view(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Data<*const T, ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> *const T { data_c_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Data<*mut T, Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> *mut T { data_c_vector_2::<T>(__c) }
}

#[inline]
pub unsafe fn data_array_const<_Tp: Copy, const SZ: usize>(__array: *const [_Tp; SZ]) -> *const _Tp {
    __array as *const _Tp
}

#[inline]
pub unsafe fn data_array<_Tp: Copy, const SZ: usize>(__array: *mut [_Tp; SZ]) -> *mut _Tp { __array as *mut _Tp }

pub trait Distance_2: Sized {
    unsafe fn __distance(__first: Self, __last: Self) -> isize;
}

#[inline]
pub unsafe fn __distance_ptr<T: Copy>(__first: *mut T, __last: *mut T) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance_2<T: Copy>(__first: *const T, __last: *const T) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance_3<_RandIter: Copy, T: Copy>(__first: _RandIter, __last: _RandIter) -> isize
where
    _RandIter: Sub<T>,
{
    <_RandIter as Sub<T>>::sub(__last, __first)
}

#[inline]
pub unsafe fn __distance<T: Copy>(__first: move_iterator<T>, __last: move_iterator<T>) -> isize
where
    *const move_iterator<T>: Sub_2,
{
    <*const move_iterator<T> as Sub_2>::sub(&raw const __last, &raw const __first)
}

#[cfg(feature = "v8")]
impl Distance_2 for LookupReturnIterator {
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize { iterator::__distance(__first, __last) }
}

impl<T: Copy> Distance_2 for *mut T {
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize { __distance_ptr::<T>(__first, __last) }
}

impl<T: Copy> Distance_2 for *const T {
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize { __distance_2::<T>(__first, __last) }
}

#[cfg(feature = "unittests")]
impl Distance_2 for __bit_iterator<VectorBoolAllocator, true> {
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize {
        crate::test_::unittests::copies::lib::iterator::__distance(__first, __last)
    }
}

#[cfg(feature = "redline")]
impl Distance_2 for DequeIteratorString_2 {
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize {
        crate::experimental::redline::copies::lib::iterator::__distance(__first, __last)
    }
}

impl<T: Copy> Distance_2 for move_iterator<T>
where
    *const Self: Sub_2,
{
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize { __distance::<T>(__first, __last) }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __distance_4<_InputIter: Copy>(mut __first: _InputIter, __last: _InputIter) -> isize
where
    *const _InputIter: Ne,
    _InputIter: threaded_list::Inc,
{
    let mut r: isize = 0;
    while <*const _InputIter as Ne>::ne(&raw const __first, &raw const __last) {
        r = r.wrapping_add(1);
        <_InputIter as threaded_list::Inc>::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_5<_InputIter: Copy, T: Copy>(mut __first: _InputIter, __last: _InputIter) -> isize
where
    _InputIter: hash_table::Ne<T> + hash_table::Inc,
{
    let mut r: isize = 0;
    while <_InputIter as hash_table::Ne<T>>::ne(__first, __last) {
        r = r.wrapping_add(1);
        <_InputIter as hash_table::Inc>::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_tree_const_iterator<T: Copy, U: Copy>(
    mut __first: __tree_const_iterator<T, *mut U>,
    __last: __tree_const_iterator<T, *mut U>,
) -> isize {
    let mut r: isize = 0;
    while ne_tree_const_iterator::<T, U>(__first, __last) {
        r = r.wrapping_add(1);
        __tree_const_iterator::<T, *mut U>::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn distance<_InputIter: Copy>(__first: _InputIter, __last: _InputIter) -> isize
where
    _InputIter: Distance_2,
{
    <_InputIter as Distance_2>::__distance(__first, __last)
}

pub trait Distance: Sized {
    unsafe fn distance(__first: Self, __last: Self) -> isize;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn distance_2<_InputIter: Copy>(__first: _InputIter, __last: _InputIter) -> isize
where
    *const _InputIter: Ne,
    _InputIter: threaded_list::Inc,
{
    __distance_4::<_InputIter>(__first, __last)
}

#[inline]
pub unsafe fn distance_3<_InputIter: Copy, T: Copy>(__first: _InputIter, __last: _InputIter) -> isize
where
    _InputIter: hash_table::Ne<T> + hash_table::Inc,
{
    __distance_5::<_InputIter, T>(__first, __last)
}

#[inline]
pub unsafe fn distance_tree_const_iterator<T: Copy, U: Copy>(
    __first: __tree_const_iterator<T, *mut U>,
    __last: __tree_const_iterator<T, *mut U>,
) -> isize {
    __distance_tree_const_iterator::<T, U>(__first, __last)
}

#[inline]
pub unsafe fn distance_4<_InputIter: Copy, T: Copy>(__first: _InputIter, __last: _InputIter) -> isize
where
    _InputIter: Sub<T>,
{
    __distance_3::<_InputIter, T>(__first, __last)
}

#[cfg(feature = "v8")]
impl Distance for LookupReturnIterator {
    #[inline(always)]
    unsafe fn distance(__first: Self, __last: Self) -> isize { distance::<LookupReturnIterator>(__first, __last) }
}

impl<T: Copy> Distance for *mut T {
    #[inline(always)]
    unsafe fn distance(__first: Self, __last: Self) -> isize { distance::<*mut T>(__first, __last) }
}

impl<T: Copy> Distance for *const T {
    #[inline(always)]
    unsafe fn distance(__first: Self, __last: Self) -> isize { distance::<*const T>(__first, __last) }
}

#[cfg(feature = "unittests")]
impl Distance for __bit_iterator<VectorBoolAllocator, true> {
    #[inline(always)]
    unsafe fn distance(__first: Self, __last: Self) -> isize {
        distance::<__bit_iterator<VectorBoolAllocator, true>>(__first, __last)
    }
}

#[cfg(feature = "redline")]
impl Distance for DequeIteratorString_2 {
    #[inline(always)]
    unsafe fn distance(__first: Self, __last: Self) -> isize { distance::<DequeIteratorString_2>(__first, __last) }
}

impl<T: Copy> Distance for move_iterator<T>
where
    *const Self: Sub_2,
{
    #[inline(always)]
    unsafe fn distance(__first: Self, __last: Self) -> isize { distance::<move_iterator<T>>(__first, __last) }
}

impl<T: Copy> Distance for __wrap_iter<T>
where
    Self: Sub<T>,
{
    #[inline(always)]
    unsafe fn distance(__first: Self, __last: Self) -> isize { distance_4::<__wrap_iter<T>, T>(__first, __last) }
}

#[cfg(feature = "torque_base")]
impl Distance for ReverseIteratorString_2 {
    #[inline(always)]
    unsafe fn distance(__first: Self, __last: Self) -> isize {
        distance_4::<ReverseIteratorString_2, __wrap_iter<*mut basic_string<i8>>>(__first, __last)
    }
}

// [range.iter.op.distance]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __distance {
    pub _empty: u8,
}

pub const DISTANCE: __distance = __distance { _empty: 0 };

#[cfg(feature = "unittests")]
pub unsafe fn __libcpp_erase_if_container<const N: usize, const M: usize>(
    __c: *mut MapI32I32PairAllocator,
    __pred: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_7<KnaMap_2<i32, i32, N, M>>,
) -> usize {
    let old_size = MapI32I32PairAllocator::size(__c);
    let last = MapI32I32PairAllocator::end_2(__c);
    let mut iter = MapI32I32PairAllocator::begin_2(__c);
    while map::ne::<i32, i32, TreeNodeI32I32>(iter, last) {
        if KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_7::<KnaMap_2<i32, i32, N, M>>::call(
            __pred,
            __map_iterator::<TreeIteratorI32I32ValueType>::deref(&raw const iter),
        ) {
            iter = MapI32I32PairAllocator::erase_tree_iterator::<TreeNodeI32I32>(__c, iter);
        } else {
            __map_iterator::<TreeIteratorI32I32ValueType>::inc(&raw mut iter);
        }
    }
    old_size.wrapping_sub(MapI32I32PairAllocator::size(__c))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct insert_iterator<_Container, T = __wrap_iter<*mut basic_string<i8, CharTraitsI8, BasicStringShortI8>>> {
    pub container: *mut _Container,
    pub iter: T,
}

pub type InsertIteratorString = insert_iterator<UnorderedSetString, __hash_const_iterator<*mut HashNodeI8CharTraits>>;

impl<_Container: Copy, T: Copy> insert_iterator<_Container, T> {
    #[inline]
    pub unsafe fn new(__x: *mut _Container, __i: T) -> Self { Self { container: __x, iter: __i } }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut Self { this }
}

pub trait Assign_3: Sized {
    unsafe fn assign(this: *mut Self, __value: *mut basic_string<i8>) -> *mut Self;
}

#[cfg(feature = "testing")]
impl Assign_3 for InsertIteratorString {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: *mut basic_string<i8>) -> *mut Self {
        InsertIteratorString::assign_string(this, __value)
    }
}

#[cfg(feature = "testing")]
impl Assign_3 for insert_iterator<VectorStringAllocator> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __value: *mut basic_string<i8>) -> *mut Self {
        <insert_iterator<VectorStringAllocator>>::assign_string(this, __value)
    }
}

#[inline]
pub unsafe fn inserter<_Container: Copy, T: Copy>(__x: *mut _Container, __i: T) -> insert_iterator<_Container, T> {
    insert_iterator::<_Container, T>::new(__x, __i)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct istreambuf_iterator {
    pub __sbuf: *mut basic_streambuf,
}

impl istreambuf_iterator {
    #[inline]
    pub unsafe fn __test_for_eof(this: *const Self) -> bool {
        if !(*(this as *mut Self)).__sbuf.is_null()
            && CharTraitsI8::eq_int_type(basic_streambuf::sgetc((*(this as *mut Self)).__sbuf), CharTraitsI8::eof())
        {
            (*(this as *mut Self)).__sbuf = std::ptr::null_mut::<basic_streambuf>();
        }
        (*(this as *mut Self)).__sbuf.is_null()
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __sbuf: std::ptr::null_mut::<basic_streambuf>() } }

    #[inline]
    pub unsafe fn from_istream(__s: *mut basic_istream) -> Self {
        Self { __sbuf: basic_ios::rdbuf(rt::virtual_base_const::<basic_istream, basic_ios>(__s, -3)) }
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> i8 { basic_streambuf::sgetc((*(this as *mut Self)).__sbuf) as i8 }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        basic_streambuf::sbumpc((*this).__sbuf);
        this
    }

    #[inline]
    pub unsafe fn equal(this: *const Self, __b: *const Self) -> bool {
        Self::__test_for_eof(this) == Self::__test_for_eof(__b)
    }
}

#[inline]
pub unsafe fn eq(__a: *const istreambuf_iterator, __b: *const istreambuf_iterator) -> bool {
    istreambuf_iterator::equal(__a, __b)
}

// [iterator.cust.move]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    // NOLINTEND(libcpp-robust-against-adl)

    #[inline]
    pub unsafe fn call<T: Copy>(self, __i: *mut T) -> *mut T { __i }

    #[inline]
    pub unsafe fn call_ptr___wrap_iter<T: Copy>(self, __i: __wrap_iter<*mut T>) -> *mut T { __i.deref() }
}

pub const ITER_MOVE: __fn = __fn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterSwapFn {
    pub _empty: u8,
}

impl IterSwapFn {
    // NOLINTEND(libcpp-robust-against-adl)

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(self, __x: *mut i32, __y: *mut i32) { SWAP.call_i32(__x, __y); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_loop_info(self, __x: *mut LoopInfo, __y: *mut LoopInfo) { SWAP.call_loop_info(__x, __y); }
}

pub const ITER_SWAP: IterSwapFn = IterSwapFn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct input_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct forward_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bidirectional_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct random_access_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator<_Iter> {
    pub __current: _Iter,
}

#[cfg(feature = "v8")]
pub type MoveIteratorPendingAssessment = move_iterator<*mut *mut pair<*const PendingAssessment, i32>>;

#[cfg(feature = "v8")]
pub type MoveIteratorI32PairPtrPtr = move_iterator<*mut *mut pair<i32, V8StackTraceId>>;

pub type MoveIteratorUsize = move_iterator<*mut *mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type MoveIteratorDefaultForegroundTaskRunnerNestability =
    move_iterator<*mut *mut pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>>;

#[cfg(feature = "unittests")]
pub type MoveIteratorSnapshotData = move_iterator<*mut *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type MoveIteratorSnapshotData_2 =
    move_iterator<*mut *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "v8")]
pub type MoveIteratorSnapshotData_3 = move_iterator<*mut *mut SnapshotTableSnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type MoveIteratorSnapshotData_4 = move_iterator<*mut *mut SnapshotTableSnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type MoveIteratorSnapshotData_5 =
    move_iterator<*mut *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type MoveIteratorSnapshotData_6 =
    move_iterator<*mut *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type MoveIteratorSnapshotData_7 = move_iterator<*mut *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type MoveIteratorBool = move_iterator<*mut *mut SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type MoveIteratorI32SnapshotTableEntryPtrPtr =
    move_iterator<*mut *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "v8")]
pub type MoveIteratorOpIndex = move_iterator<*mut *mut SnapshotTableEntry<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type MoveIteratorOpIndex_2 = move_iterator<*mut *mut SnapshotTableEntry<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type MoveIteratorOpIndex_3 =
    move_iterator<*mut *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type MoveIteratorStoreObservability =
    move_iterator<*mut *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type MoveIteratorValueNode = move_iterator<*mut *mut SnapshotTableEntry<*mut ValueNode, ObjectField>>;

impl<_Iter: Copy> move_iterator<_Iter> {
    #[inline]
    pub unsafe fn new(__i: _Iter) -> Self { Self { __current: __i } }

    #[inline]
    pub unsafe fn base(this: *const Self) -> *const _Iter { &raw const (*this).__current }
}

impl<T: Copy> move_iterator<*mut T> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__current = (*this).__current.add(1);
        this
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *mut T { ITER_MOVE.call::<T>((*this).__current) }
}

impl<T: Copy> move_iterator<__wrap_iter<*mut T>> {
    #[inline]
    pub unsafe fn inc_2(this: *mut Self) -> *mut Self {
        __wrap_iter::<*mut T>::inc_2(&raw mut (*this).__current);
        this
    }

    #[inline]
    pub unsafe fn deref_2(this: *const Self) -> *mut T { ITER_MOVE.call_ptr___wrap_iter::<T>((*this).__current) }

    #[inline]
    pub unsafe fn add(self, __n: isize) -> Self { Self::new(self.__current.add(__n)) }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter::<*mut T>::add_assign(&raw mut (*this).__current, __n);
        this
    }
}

pub trait Inc_2: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

impl<T: Copy> Inc_2 for move_iterator<*mut T> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { move_iterator::<*mut T>::inc(this) }
}

impl<T: Copy> Inc_2 for move_iterator<__wrap_iter<*mut T>> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { move_iterator::<__wrap_iter<*mut T>>::inc_2(this) }
}

pub trait Deref<T>: Sized {
    unsafe fn deref(this: *const Self) -> *mut T;
}

impl<T: Copy> Deref<T> for move_iterator<*mut T> {
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> *mut T { move_iterator::<*mut T>::deref(this) }
}

impl<T: Copy> Deref<T> for move_iterator<__wrap_iter<*mut T>> {
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> *mut T { move_iterator::<__wrap_iter<*mut T>>::deref_2(this) }
}

impl<T: Copy> AddAssign<0> for move_iterator<__wrap_iter<*mut T>> {
    #[inline(always)]
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        move_iterator::<__wrap_iter<*mut T>>::add_assign(this, __n)
    }
}

#[inline]
pub unsafe fn eq_ptr<T: Copy>(
    __x: *const move_iterator<__wrap_iter<*mut T>>,
    __y: *const move_iterator<__wrap_iter<*mut T>>,
) -> bool {
    eq_wrap_iter::<T>(
        *move_iterator::<__wrap_iter<*mut T>>::base(__x),
        *move_iterator::<__wrap_iter<*mut T>>::base(__y),
    )
}

#[inline]
pub unsafe fn sub<T: Copy>(__x: *const move_iterator<*mut T>, __y: *const move_iterator<*mut T>) -> isize {
    rt::ptr_diff(*move_iterator::<*mut T>::base(__x), *move_iterator::<*mut T>::base(__y))
}

pub trait Sub_2: Sized {
    unsafe fn sub(__x: Self, __y: Self) -> isize;
}

#[inline]
pub unsafe fn sub_ptr___wrap_iter<T: Copy>(
    __x: *const move_iterator<__wrap_iter<*mut T>>,
    __y: *const move_iterator<__wrap_iter<*mut T>>,
) -> isize {
    sub_wrap_iter_ptr_ptr___wrap_iter::<T>(
        *move_iterator::<__wrap_iter<*mut T>>::base(__x),
        *move_iterator::<__wrap_iter<*mut T>>::base(__y),
    )
}

impl<T: Copy> Sub_2 for *const move_iterator<*mut T> {
    #[inline(always)]
    unsafe fn sub(__x: Self, __y: Self) -> isize { sub::<T>(__x, __y) }
}

impl<T: Copy> Sub_2 for *const move_iterator<__wrap_iter<*mut T>> {
    #[inline(always)]
    unsafe fn sub(__x: Self, __y: Self) -> isize { sub_ptr___wrap_iter::<T>(__x, __y) }
}

#[inline]
pub unsafe fn make_move_iterator<T: Copy>(__i: __wrap_iter<*mut T>) -> move_iterator<__wrap_iter<*mut T>> {
    move_iterator::<__wrap_iter<*mut T>>::new(__i)
}

#[inline]
pub unsafe fn next<_InputIter: Copy>(mut __x: _InputIter, __n: isize) -> _InputIter
where
    *mut _InputIter: Advance,
{
    <*mut _InputIter as Advance>::advance(&raw mut __x, __n);
    __x
}

// [range.iter.op.next]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __next {
    pub _empty: u8,
}

impl __next {
    #[inline]
    pub unsafe fn call<T: Copy>(self, mut __x: *mut T, __bound_sentinel: *mut T) -> *mut T {
        ADVANCE.call_ptr::<T>(&raw mut __x, __bound_sentinel);
        __x
    }
}

pub const NEXT: __next = __next { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostreambuf_iterator {
    pub __sbuf: *mut basic_streambuf,
}

impl ostreambuf_iterator {
    #[inline]
    pub unsafe fn new(__s: *mut basic_ostream) -> Self {
        Self { __sbuf: basic_ios::rdbuf(rt::virtual_base_const::<basic_ostream, basic_ios>(__s, -3)) }
    }

    #[inline]
    pub unsafe fn failed(self) -> bool { self.__sbuf.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializedAlgorithmStr {
    pub _empty: u8,
}

impl SpecializedAlgorithmStr {
    #[inline]
    pub unsafe fn call(
        __first: *const i8,
        __last: *const i8,
        mut __result: ostreambuf_iterator,
    ) -> __in_out_result<*const i8, ostreambuf_iterator> {
        let size: isize = rt::ptr_diff(__last, __first);
        if !__result.__sbuf.is_null() && size > 0 {
            if basic_streambuf::sputn(__result.__sbuf, __first, rt::ptr_diff(__last, __first)) != size {
                __result.__sbuf = std::ptr::null_mut::<basic_streambuf>();
            }
        }
        __in_out_result::<*const i8, ostreambuf_iterator> { __in: __last, __out: __result }
    }
}

impl Call<*const i8, ostreambuf_iterator> for SpecializedAlgorithmStr {
    #[inline(always)]
    unsafe fn call(
        __first: *const i8,
        __last: *const i8,
        __result: ostreambuf_iterator,
    ) -> __in_out_result<*const i8, ostreambuf_iterator> {
        SpecializedAlgorithmStr::call(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn prev_with_n<_InputIter: Copy>(mut __x: _InputIter, __n: isize) -> _InputIter
where
    *mut _InputIter: Advance,
{
    <*mut _InputIter as Advance>::advance(&raw mut __x, __n.wrapping_neg());
    __x
}

/// LWG 3197
/// It is unclear what the implications of "BidirectionalIterator" in the standard are.
/// However, calling std::prev(non-bidi-iterator) is obviously an error and we should catch it at compile time.
#[inline]
pub unsafe fn prev<_InputIter: Copy>(__it: _InputIter) -> _InputIter
where
    *mut _InputIter: Advance,
{
    prev_with_n::<_InputIter>(__it, 1)
}

#[inline]
pub unsafe fn rbegin<_Tp: Copy>(__array: *const [_Tp; 6]) -> reverse_iterator<*const _Tp> {
    reverse_iterator::<*const _Tp>::new((__array as *const _Tp).add(6))
}

#[inline]
pub unsafe fn rend<_Tp: Copy>(__array: *const [_Tp; 6]) -> reverse_iterator<*const _Tp> {
    reverse_iterator::<*const _Tp>::new(__array as *const _Tp)
}

pub trait Rbegin<T, _Cp>: Sized {
    unsafe fn rbegin(__c: Self) -> T;
}

#[cfg(feature = "builtins")]
impl Rbegin<reverse_iterator<*const Register>, Register> for initializer_list<Register> {
    #[inline(always)]
    unsafe fn rbegin(__il: Self) -> reverse_iterator<*const Register> {
        crate::src::builtins::copies::lib::iterator::rbegin(__il)
    }
}

pub trait Rend<T, _Cp>: Sized {
    unsafe fn rend(__c: Self) -> T;
}

#[cfg(feature = "builtins")]
impl Rend<reverse_iterator<*const Register>, Register> for initializer_list<Register> {
    #[inline(always)]
    unsafe fn rend(__il: Self) -> reverse_iterator<*const Register> {
        crate::src::builtins::copies::lib::iterator::rend(__il)
    }
}

#[inline]
pub unsafe fn rbegin_ref<_Cp: Copy, T: Copy>(__c: *mut _Cp) -> reverse_iterator<T>
where
    _Cp: small_vector::Rbegin<T>,
{
    // --------
    <_Cp as small_vector::Rbegin<T>>::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_ref_2<_Cp: Copy, T: Copy>(__c: *mut _Cp) -> reverse_iterator<T>
where
    _Cp: crate::src::base::iterator::Rbegin<T>,
{
    // --------
    <_Cp as crate::src::base::iterator::Rbegin<T>>::rbegin(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_ref_vector<T: Copy>(__c: ConstVector<T>) -> reverse_iterator<*const T> {
    // --------
    __c.rbegin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_ref_log_entry<T: Copy, U: Copy, V: Copy>(
    __c: Vector<SnapshotTableLogEntry<T, U, V>>,
) -> reverse_iterator<*mut SnapshotTableLogEntry<T, U, V>> {
    // --------
    __c.rbegin()
}

impl<T: Copy, _Cp: Copy> Rbegin<reverse_iterator<T>, _Cp> for *mut _Cp
where
    _Cp: small_vector::Rbegin<T>,
{
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<T> { rbegin_ref::<_Cp, T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Rbegin<reverse_iterator<*const T>, ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<*const T> { rbegin_ref_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    Rbegin<reverse_iterator<*mut SnapshotTableLogEntry<T, U, V>>, Vector<SnapshotTableLogEntry<T, U, V>>>
    for Vector<SnapshotTableLogEntry<T, U, V>>
{
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<*mut SnapshotTableLogEntry<T, U, V>> {
        rbegin_ref_log_entry::<T, U, V>(__c)
    }
}

#[cfg(feature = "v8")]
impl Rbegin<reverse_iterator<RepeatIterator>, iterator_range<RepeatIterator>> for iterator_range<RepeatIterator> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<RepeatIterator> {
        rbegin_register_repeat_iterator_iterator_range(__c)
    }
}

#[inline]
pub unsafe fn rbegin_c<_Cp: Copy, T: Copy>(__c: *const _Cp) -> reverse_iterator<T>
where
    _Cp: crate::src::base::iterator::Rbegin<T>,
{
    // --------
    <_Cp as crate::src::base::iterator::Rbegin<T>>::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_c_block<T: Copy>(
    __c: iterator_range<DerefPtrIterator<T>>,
) -> reverse_iterator<DerefPtrIterator<T>> {
    // --------
    __c.rbegin_2()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_c_reg_list_base<T: Copy>(__c: RegListBase<T>) -> RegListBaseReverseIterator<T> {
    // --------
    __c.rbegin()
}

impl<T: Copy, _Cp: Copy> Rbegin<reverse_iterator<T>, _Cp> for *const _Cp
where
    _Cp: crate::src::base::iterator::Rbegin<T>,
{
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<T> { rbegin_c::<_Cp, T>(__c) }
}

impl<T: Copy> Rbegin<reverse_iterator<DerefPtrIterator<T>>, iterator_range<DerefPtrIterator<T>>>
    for iterator_range<DerefPtrIterator<T>>
{
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<DerefPtrIterator<T>> { rbegin_c_block::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Rbegin<RegListBaseReverseIterator<T>, RegListBase<T>> for RegListBase<T> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> RegListBaseReverseIterator<T> { rbegin_c_reg_list_base::<T>(__c) }
}

#[inline]
pub unsafe fn rend_ref<_Cp: Copy, T: Copy>(__c: *mut _Cp) -> reverse_iterator<T>
where
    _Cp: small_vector::Rend<T>,
{
    // --------
    <_Cp as small_vector::Rend<T>>::rend(__c)
}

#[inline]
pub unsafe fn rend_ref_2<_Cp: Copy, T: Copy>(__c: *mut _Cp) -> reverse_iterator<T>
where
    _Cp: crate::src::base::iterator::Rend<T>,
{
    // --------
    <_Cp as crate::src::base::iterator::Rend<T>>::rend(__c)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_ref_vector<T: Copy>(__c: ConstVector<T>) -> reverse_iterator<*const T> {
    // --------
    __c.rend()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_ref_log_entry<T: Copy, U: Copy, V: Copy>(
    __c: Vector<SnapshotTableLogEntry<T, U, V>>,
) -> reverse_iterator<*mut SnapshotTableLogEntry<T, U, V>> {
    // --------
    __c.rend()
}

impl<T: Copy, _Cp: Copy> Rend<reverse_iterator<T>, _Cp> for *mut _Cp
where
    _Cp: small_vector::Rend<T>,
{
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<T> { rend_ref::<_Cp, T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Rend<reverse_iterator<*const T>, ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<*const T> { rend_ref_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    Rend<reverse_iterator<*mut SnapshotTableLogEntry<T, U, V>>, Vector<SnapshotTableLogEntry<T, U, V>>>
    for Vector<SnapshotTableLogEntry<T, U, V>>
{
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<*mut SnapshotTableLogEntry<T, U, V>> {
        rend_ref_log_entry::<T, U, V>(__c)
    }
}

#[cfg(feature = "v8")]
impl Rend<reverse_iterator<RepeatIterator>, iterator_range<RepeatIterator>> for iterator_range<RepeatIterator> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<RepeatIterator> { rend_register_repeat_iterator_iterator_range(__c) }
}

#[inline]
pub unsafe fn rend_c<_Cp: Copy, T: Copy>(__c: *const _Cp) -> reverse_iterator<T>
where
    _Cp: crate::src::base::iterator::Rend<T>,
{
    // --------
    <_Cp as crate::src::base::iterator::Rend<T>>::rend(__c)
}

#[inline]
pub unsafe fn rend_c_block<T: Copy>(__c: iterator_range<DerefPtrIterator<T>>) -> reverse_iterator<DerefPtrIterator<T>> {
    // --------
    __c.rend()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_c_reg_list_base<T: Copy>(__c: RegListBase<T>) -> RegListBaseReverseIterator<T> {
    // --------
    __c.rend()
}

impl<T: Copy, _Cp: Copy> Rend<reverse_iterator<T>, _Cp> for *const _Cp
where
    _Cp: crate::src::base::iterator::Rend<T>,
{
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<T> { rend_c::<_Cp, T>(__c) }
}

impl<T: Copy> Rend<reverse_iterator<DerefPtrIterator<T>>, iterator_range<DerefPtrIterator<T>>>
    for iterator_range<DerefPtrIterator<T>>
{
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<DerefPtrIterator<T>> { rend_c_block::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Rend<RegListBaseReverseIterator<T>, RegListBase<T>> for RegListBase<T> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> RegListBaseReverseIterator<T> { rend_c_reg_list_base::<T>(__c) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator<_Iter> {
    pub current: _Iter,
}

#[cfg(feature = "unittests")]
pub type ReverseIteratorExpectationBase = reverse_iterator<__wrap_iter<*const shared_ptr<ExpectationBase>>>;

pub type ReverseIteratorString = reverse_iterator<__wrap_iter<*const basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type ReverseIteratorFixedArray = reverse_iterator<__wrap_iter<*const Handle<FixedArray>>>;

pub type ReverseIteratorString_2 = reverse_iterator<__wrap_iter<*mut basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type ReverseIteratorChunkedStreamChunk = reverse_iterator<__wrap_iter<*mut ChunkedStreamChunk<u8>>>;

#[cfg(feature = "v8")]
pub type ReverseIteratorChunkedStreamChunk_2 = reverse_iterator<__wrap_iter<*mut ChunkedStreamChunk<u16>>>;

#[cfg(feature = "v8")]
pub type ReverseIteratorSharedFunctionInfoHandlePtrWrapIter =
    reverse_iterator<__wrap_iter<*mut Handle<SharedFunctionInfo>>>;

#[cfg(feature = "v8")]
pub type ReverseIteratorSharedFunctionInfoTaggedPtrWrapIter =
    reverse_iterator<__wrap_iter<*mut Tagged<SharedFunctionInfo>>>;

#[cfg(feature = "v8")]
pub type ReverseIteratorI32 = reverse_iterator<*mut pair<i32, *mut Node>>;

#[cfg(feature = "redline")]
pub type ReverseIteratorBuilderSlot = reverse_iterator<*mut pair<BuilderSlot, *mut Statement>>;

pub type ReverseIteratorUsize = reverse_iterator<*mut pair<usize, i32>>;

#[cfg(feature = "v8")]
pub type ReverseIteratorWriteIterator = reverse_iterator<WriteIterator<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type ReverseIteratorWriteIterator_2 = reverse_iterator<WriteIterator<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "unittests")]
pub type ReverseIteratorSnapshotData = reverse_iterator<*mut *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "v8")]
pub type ReverseIteratorSnapshotData_2 = reverse_iterator<*mut *mut SnapshotTableSnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type ReverseIteratorSnapshotData_3 = reverse_iterator<*mut *mut SnapshotTableSnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type ReverseIteratorSnapshotData_4 =
    reverse_iterator<*mut *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type ReverseIteratorSnapshotData_5 =
    reverse_iterator<*mut *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type ReverseIteratorSnapshotData_6 =
    reverse_iterator<*mut *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

impl<_Iter: Copy> reverse_iterator<_Iter> {
    #[inline]
    pub unsafe fn new(__x: _Iter) -> Self { Self { current: __x } }

    #[inline]
    pub unsafe fn base(self) -> _Iter { self.current }

    #[inline]
    pub unsafe fn deref_3<T: Copy>(self) -> T
    where
        _Iter: tree::Deref<T> + Dec,
    {
        let mut tmp = self.current;
        <_Iter as tree::Deref<T>>::deref(<_Iter as Dec>::dec(&raw mut tmp))
    }

    #[inline]
    pub unsafe fn arrow_2<T: Copy>(self) -> T
    where
        _Iter: Dec + Arrow<T>,
    {
        let mut tmp = self.current;
        <_Iter as Dec>::dec(&raw mut tmp);
        <_Iter as Arrow<T>>::arrow(&raw const tmp)
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        _Iter: Dec,
    {
        <_Iter as Dec>::dec(&raw mut (*this).current);
        this
    }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self
    where
        _Iter: Dec,
    {
        let tmp = *this;
        <_Iter as Dec>::dec(&raw mut (*this).current);
        tmp
    }
}

impl<T: Copy> reverse_iterator<*const T> {
    #[inline]
    pub unsafe fn deref_2(self) -> *const T {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }

    #[inline]
    pub unsafe fn inc_2(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl<T: Copy> reverse_iterator<*mut T> {
    #[inline]
    pub unsafe fn deref(self) -> *mut T {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }

    #[inline]
    pub unsafe fn inc_3(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.add(1);
        this
    }
}

impl<T: Copy> reverse_iterator<__wrap_iter<T>> {
    #[inline]
    pub unsafe fn deref_4(self) -> T
    where
        __wrap_iter<T>: Dec,
    {
        let mut tmp = self.current;
        (*<__wrap_iter<T> as Dec>::dec(&raw mut tmp)).deref()
    }

    #[inline]
    pub unsafe fn arrow(self) -> T
    where
        __wrap_iter<T>: Dec,
    {
        let mut tmp = self.current;
        <__wrap_iter<T> as Dec>::dec(&raw mut tmp);
        tmp.arrow()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> reverse_iterator<transform_view_iterator<T>> {
    #[inline]
    pub unsafe fn deref_5<const N: usize>(self) -> Input
    where
        T: minimize_command::Call<i32, Input, N, (), 0>,
    {
        let mut tmp = self.current;
        (*transform_view_iterator::<T>::dec(&raw mut tmp)).deref::<Input, N>()
    }
}

impl<T: Copy> reverse_iterator<DerefPtrIterator<T>> {
    #[inline]
    pub unsafe fn deref_6(self) -> T {
        let mut tmp = self.current;
        (*DerefPtrIterator::<T>::dec(&raw mut tmp)).deref()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> reverse_iterator<OperationIterator<T>> {
    #[inline]
    pub unsafe fn deref_7<U: Copy>(self) -> U
    where
        OperationIterator<T>: graph::Deref<U> + Dec,
    {
        let mut tmp = self.current;
        <OperationIterator<T> as graph::Deref<U>>::deref(<OperationIterator<T> as Dec>::dec(&raw mut tmp))
    }
}

impl<T: Copy, const N: usize> reverse_iterator<WriteIterator<T, N>> {
    #[inline]
    pub unsafe fn arrow_3(self) -> *mut T {
        let mut tmp = self.current;
        WriteIterator::<T, N>::dec(&raw mut tmp);
        tmp.arrow()
    }
}

#[cfg(feature = "torque_base")]
impl AddAssign<0> for ReverseIteratorString_2 {
    #[inline(always)]
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self { ReverseIteratorString_2::add_assign(this, __n) }
}

#[inline]
pub unsafe fn eq_reverse_iterator_ptr<T: Copy>(__x: reverse_iterator<*mut T>, __y: reverse_iterator<*mut T>) -> bool {
    __x.base() == __y.base()
}

#[inline]
pub unsafe fn eq_reverse_iterator<T: Copy>(
    __x: reverse_iterator<__wrap_iter<*mut T>>,
    __y: reverse_iterator<__wrap_iter<*mut T>>,
) -> bool {
    eq_wrap_iter::<T>(__x.base(), __y.base())
}

#[inline]
pub unsafe fn ne<T: Copy>(__x: reverse_iterator<*const T>, __y: reverse_iterator<*const T>) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn ne_ptr<T: Copy>(__x: reverse_iterator<*mut T>, __y: reverse_iterator<*mut T>) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn ne_segmented_table_segment<T: Copy, const N: usize>(
    __x: reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>,
    >,
    __y: reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>,
    >,
) -> bool {
    ne_tree_const_iterator::<SegmentedTableSegment<T, N>, __tree_node_2<SegmentedTableSegment<T, N>>>(
        __x.base(),
        __y.base(),
    )
}

#[inline]
pub unsafe fn ne_ptr___wrap_iter<T: Copy>(
    __x: reverse_iterator<__wrap_iter<T>>,
    __y: reverse_iterator<__wrap_iter<T>>,
) -> bool
where
    __wrap_iter<T>: Eq<T>,
{
    !<__wrap_iter<T> as Eq<T>>::eq(__x.base(), __y.base())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_iterator<T: Copy>(
    __x: reverse_iterator<transform_view_iterator<T>>,
    __y: reverse_iterator<transform_view_iterator<T>>,
) -> bool {
    !eq_iterator::<T>(__x.base(), __y.base())
}

#[inline]
pub unsafe fn ne_block<T: Copy>(
    __x: reverse_iterator<DerefPtrIterator<T>>,
    __y: reverse_iterator<DerefPtrIterator<T>>,
) -> bool {
    !__x.base().eq(__y.base())
}

#[inline]
pub unsafe fn ne_write_iterator<T: Copy, const N: usize>(
    __x: reverse_iterator<WriteIterator<T, N>>,
    __y: reverse_iterator<WriteIterator<T, N>>,
) -> bool {
    __x.base().ne(__y.base())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_operation<T: Copy>(
    __x: reverse_iterator<OperationIterator<T>>,
    __y: reverse_iterator<OperationIterator<T>>,
) -> bool {
    __x.base().ne(__y.base())
}

pub trait Sub<_Iter>: Sized {
    unsafe fn sub(__x: Self, __y: Self) -> isize;
}

#[cfg(feature = "torque_base")]
impl Sub<__wrap_iter<*mut basic_string<i8>>> for ReverseIteratorString_2 {
    #[inline(always)]
    unsafe fn sub(__x: Self, __y: Self) -> isize { crate::src::torque::copies::lib::iterator::sub(__x, __y) }
}

#[inline]
pub unsafe fn make_reverse_iterator<_Iter: Copy>(__i: _Iter) -> reverse_iterator<_Iter> {
    reverse_iterator::<_Iter>::new(__i)
}

#[inline]
pub unsafe fn size<_Cont: Copy>(__c: *const _Cont) -> usize
where
    _Cont: v8_local_handle::Size,
{
    <_Cont as v8_local_handle::Size>::size(__c)
}

pub trait Size<_Cont>: Sized {
    unsafe fn size(__c: Self) -> usize;
}

pub trait Size_2: Sized {
    unsafe fn size(__c: Self) -> usize;
}

#[inline]
pub unsafe fn size_array<T: Copy, const N: usize>(__c: array<T, N>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_array_2<T: Copy>(__c: Array0<T, 1>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_span<T: Copy>(__c: span<T, *const T>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn size_vector<T: Copy>(__c: ConstVector<T>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn size_vector_2<T: Copy>(__c: Vector<T>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn size_small_zone_vector<T: Copy, const N: usize>(__c: *const SmallZoneVector<T, N>) -> usize {
    SmallVectorZoneAllocator::<T, N>::size(__c as *const SmallVectorZoneAllocator<T, N>)
}

impl<_Cont: Copy> Size<_Cont> for *const _Cont
where
    _Cont: v8_local_handle::Size,
{
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size::<_Cont>(__c) }
}

#[cfg(feature = "unittests")]
impl Size_2 for Array0_3<NonTrivial, 8> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_i32(__c) }
}

#[cfg(feature = "tests")]
impl Size_2 for Array0_2<DirectHandle<Object>> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { crate::test_::shared::copies::lib::iterator::size(__c) }
}

impl<T: Copy, const N: usize> Size_2 for array<T, N> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_array::<T, N>(__c) }
}

impl<T: Copy> Size<Array0<T, 1>> for Array0<T, 1> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_array_2::<T>(__c) }
}

impl<T: Copy> Size<span<T, *const T>> for span<T, *const T> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_span::<T>(__c) }
}

#[cfg(feature = "v8")]
impl Size<basic_string_view<i8, CharTraitsI8>> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { iterator::size(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Size<ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Size<Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_vector_2::<T>(__c) }
}

#[inline]
pub unsafe fn size_array_3<_Tp: Copy, const SZ: usize>(p1: *const [_Tp; SZ]) -> usize { SZ }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter<_Iter> {
    pub __i: _Iter,
}

#[cfg(feature = "unittests")]
pub type WrapIterFn = __wrap_iter<*const AnyInvocable<Impl_2<CoreImplStringView>>>;

#[cfg(feature = "unittests")]
pub type WrapIterEphemeronKey = __wrap_iter<*const EphemeronPair<EphemeronKey, EphemeronValue>>;

#[cfg(feature = "v8")]
pub type WrapIterMicrotaskQueue = __wrap_iter<*const BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type WrapIterStringDictionaryEntryPtr = __wrap_iter<*const DictionaryEntry<basic_string<i8>>>;

pub type WrapIterI32ArrayPtr = __wrap_iter<*const array<i32, 4>>;

pub type WrapIterU8ArrayPtr = __wrap_iter<*const array<u8, 16>>;

#[cfg(feature = "unittests")]
pub type WrapIterSimd128 = __wrap_iter<*const array<Simd128, 2>>;

#[cfg(feature = "unittests")]
pub type WrapIterSimd128_2 = __wrap_iter<*const array<Simd128, 3>>;

#[cfg(feature = "unittests")]
pub type WrapIterSimd128_3 = __wrap_iter<*const array<Simd128, 4>>;

pub type WrapIterStrPairPtr = __wrap_iter<*const pair<*const i8, *const i8>>;

pub type WrapIterStrPairPtr_2 = __wrap_iter<*const pair<*const i8, i32>>;

#[cfg(feature = "unittests")]
pub type WrapIterUseCounterFeature = __wrap_iter<*const pair<UseCounterFeature, i32>>;

pub type WrapIterVoid = __wrap_iter<*const pair<*const rt::c_void, *const rt::c_void>>;

pub type WrapIterI32PairPtr = __wrap_iter<*const pair<i32, i32>>;

pub type WrapIterI32PairPtr_2 = __wrap_iter<*const pair<i32, usize>>;

pub type WrapIterU32PairPtr = __wrap_iter<*const pair<u32, f64>>;

pub type WrapIterU32PairPtr_2 = __wrap_iter<*const pair<u32, i32>>;

pub type WrapIterU32PairPtr_3 = __wrap_iter<*const pair<u32, u8>>;

pub type WrapIterU32PairPtr_4 = __wrap_iter<*const pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type WrapIterU32PairPtr_5 = __wrap_iter<*const pair<u32, WellKnownImport>>;

pub type WrapIterUsizePairPtr = __wrap_iter<*const pair<usize, usize>>;

pub type WrapIterStringView = __wrap_iter<*const basic_string_view<i8, CharTraitsI8>>;

pub type WrapIterStrTuplePtr = __wrap_iter<*const tuple_2<*const i8, i32>>;

pub type WrapIterI32SetTuplePtr = __wrap_iter<*const tuple_2<SetI32Allocator, SetI32Allocator>>;

pub type WrapIterStringTuplePtr = __wrap_iter<*const tuple<basic_string<i8>>>;

pub type WrapIterI32VectorTuplePtr = __wrap_iter<*const tuple_2<VectorI32Allocator, i32>>;

#[cfg(feature = "unittests")]
pub type WrapIterWasmOpcode = __wrap_iter<*const tuple_2<WasmOpcode, Float32>>;

#[cfg(feature = "unittests")]
pub type WrapIterI32MatcherPtr = __wrap_iter<*const Matcher<*const i32, i32>>;

#[cfg(feature = "unittests")]
pub type WrapIterTryAbortResult = __wrap_iter<*const Matcher<*const TryAbortResult, TryAbortResult>>;

#[cfg(feature = "unittests")]
pub type WrapIterNode = __wrap_iter<*const Matcher<*const *mut node::Node, *mut node::Node>>;

#[cfg(feature = "unittests")]
pub type WrapIterSharedFlag = __wrap_iter<*const StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "unittests")]
pub type WrapIterEphemeronKey_2 = __wrap_iter<*mut EphemeronPair<EphemeronKey, EphemeronValue>>;

#[cfg(feature = "unittests")]
pub type WrapIterGCedBasicCrossThreadPersistentPtr =
    __wrap_iter<*mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type WrapIterGCedBasicCrossThreadPersistentPtr_2 =
    __wrap_iter<*mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type WrapIterGCedBasicPersistentPtr = __wrap_iter<*mut BasicPersistent<GCed, StrongPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type WrapIterGCedBasicPersistentPtr_2 = __wrap_iter<*mut BasicPersistent<GCed, WeakPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type WrapIterMicrotaskQueue_2 = __wrap_iter<*mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type WrapIterStringDictionaryEntryPtr_2 = __wrap_iter<*mut DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type WrapIterWorklistLocal = __wrap_iter<*mut WorklistLocal<TaggedHeapObject, 64>>;

pub type WrapIterF64 = __wrap_iter<*mut array<f64, 8>>;

pub type WrapIterF32 = __wrap_iter<*mut array<f32, 16>>;

pub type WrapIterF32_2 = __wrap_iter<*mut array<f32, 8>>;

pub type WrapIterI16 = __wrap_iter<*mut array<i16, 16>>;

pub type WrapIterI8 = __wrap_iter<*mut array<i8, 32>>;

pub type WrapIterU8ArrayPtr_2 = __wrap_iter<*mut array<u8, 32>>;

pub type WrapIterUsizeArrayPtr = __wrap_iter<*mut array<usize, 12>>;

pub type WrapIterUsizeArrayPtr_2 = __wrap_iter<*mut array<usize, 4>>;

pub type WrapIterUsizeArrayPtr_3 = __wrap_iter<*mut array<usize, 8>>;

pub type WrapIterU16 = __wrap_iter<*mut array<u16, 16>>;

#[cfg(feature = "unittests")]
pub type WrapIterASTNode = __wrap_iter<*mut optional_2<ASTNode, OptionalMoveBaseASTNode>>;

pub type WrapIterVoid_2 = __wrap_iter<*mut pair<*const rt::c_void, *const rt::c_void>>;

#[cfg(feature = "unittests")]
pub type WrapIterHeapObjectHeader = __wrap_iter<*mut pair<*mut HeapObjectHeader, bool>>;

pub type WrapIterI32PairPtr_3 = __wrap_iter<*mut pair<i32, i32>>;

pub type WrapIterI32PairPtr_4 = __wrap_iter<*mut pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type WrapIterI32PairPtr_5 = __wrap_iter<*mut pair<i32, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type WrapIterI32PairPtr_6 = __wrap_iter<*mut pair<i32, String16>>;

#[cfg(feature = "redline")]
pub type WrapIterBuilderSlot = __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>;

pub type WrapIterI32VectorPairPtr = __wrap_iter<*mut pair<VectorI32Allocator, VectorI32Allocator>>;

pub type WrapIterU32PairPtr_6 = __wrap_iter<*mut pair<u32, f64>>;

pub type WrapIterU32PairPtr_7 = __wrap_iter<*mut pair<u32, u32>>;

pub type WrapIterUsizePairPtr_2 = __wrap_iter<*mut pair<usize, i32>>;

pub type WrapIterUsizePairPtr_3 = __wrap_iter<*mut pair<usize, u32>>;

pub type WrapIterUsizePairPtr_4 = __wrap_iter<*mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type WrapIterUsizePairPtr_5 = __wrap_iter<*mut pair<usize, *mut NormalPage>>;

#[cfg(feature = "v8")]
pub type WrapIterBuiltin = __wrap_iter<*mut pair<Builtin, *mut JSEntryStub>>;

#[cfg(feature = "v8")]
pub type WrapIterGlobalHandlesNode = __wrap_iter<*mut pair<*mut GlobalHandlesNode, PendingPhantomCallback>>;

#[cfg(feature = "v8")]
pub type WrapIterMutablePage = __wrap_iter<*mut pair<*mut MutablePage, usize>>;

#[cfg(feature = "v8")]
pub type WrapIterVariable = __wrap_iter<*mut pair<*mut Variable, *mut Variable>>;

#[cfg(feature = "v8")]
pub type WrapIterArchInstResource = __wrap_iter<*mut pair<ArchInstResource, i8>>;

#[cfg(feature = "unittests")]
pub type WrapIterLocationOperand = __wrap_iter<*mut pair<LocationOperand, LocationOperand>>;

#[cfg(feature = "torque_base")]
pub type WrapIterSourcePosition = __wrap_iter<*mut pair<SourcePosition, SourcePosition>>;

#[cfg(feature = "testing")]
pub type WrapIterWasmValue = __wrap_iter<*mut pair<WasmValue, WasmValue>>;

#[cfg(feature = "v8")]
pub type WrapIterString16 = __wrap_iter<*mut pair<String16, UniquePtrDictionaryValue>>;

#[cfg(feature = "redline")]
pub type WrapIterProgramPtr = __wrap_iter<*mut shared_ptr<Program, *const Program>>;

pub type WrapIterStringView_2 = __wrap_iter<*mut basic_string_view<i8, CharTraitsI8>>;

#[cfg(feature = "v8")]
pub type WrapIterFlag = __wrap_iter<*mut tuple_2<*mut Flag, *mut Flag>>;

#[cfg(feature = "unittests")]
pub type WrapIterI32MatcherPtr_2 = __wrap_iter<*mut Matcher<*const i32, i32>>;

#[cfg(feature = "unittests")]
pub type WrapIterU8MatcherPtr = __wrap_iter<*mut Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type WrapIterU32MatcherPtr = __wrap_iter<*mut Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type WrapIterBasicBlock = __wrap_iter<*mut Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type WrapIterNode_2 = __wrap_iter<*mut Matcher<*const *mut node::Node, *mut node::Node>>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo =
    __wrap_iter<*mut ParameterizedTestSuiteInfoInstantiationInfo<RandomNumberGeneratorTest, i32>>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_2 = __wrap_iter<
    *mut ParameterizedTestSuiteInfoInstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>,
>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_3 =
    __wrap_iter<*mut ParameterizedTestSuiteInfoInstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_4 =
    __wrap_iter<*mut ParameterizedTestSuiteInfoInstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_5 =
    __wrap_iter<*mut ParameterizedTestSuiteInfoInstantiationInfo<CommonSharedOperatorTest, SharedOperator>>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_6 = __wrap_iter<
    *mut ParameterizedTestSuiteInfoInstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_7 = __wrap_iter<
    *mut ParameterizedTestSuiteInfoInstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationTuple>,
>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_8 =
    __wrap_iter<*mut ParameterizedTestSuiteInfoInstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_9 =
    __wrap_iter<*mut ParameterizedTestSuiteInfoInstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_10 =
    __wrap_iter<*mut ParameterizedTestSuiteInfoInstantiationInfo<BytecodeGeneratorTest, path>>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_11 = __wrap_iter<
    *mut ParameterizedTestSuiteInfoInstantiationInfo<FunctionBodyDecoderTestAtomicInvalid, TupleBoolValueType>,
>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_12 = __wrap_iter<
    *mut ParameterizedTestSuiteInfoInstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        TupleSharedFlagStrongAliasValueType,
    >,
>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_13 = __wrap_iter<
    *mut ParameterizedTestSuiteInfoInstantiationInfo<FunctionBodyDecoderTestAtomicRMWInvalid, TupleBoolValueType>,
>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_14 = __wrap_iter<
    *mut ParameterizedTestSuiteInfoInstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_15 =
    __wrap_iter<*mut ParameterizedTestSuiteInfoInstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_16 =
    __wrap_iter<*mut ParameterizedTestSuiteInfoInstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>;

#[cfg(feature = "unittests")]
pub type WrapIterInstantiationInfo_17 =
    __wrap_iter<*mut ParameterizedTestSuiteInfoInstantiationInfo<WasmUseCounterTest, CompileType>>;

#[cfg(feature = "v8")]
pub type WrapIterDeclarationParsingResultDeclaration =
    __wrap_iter<*mut DeclarationParsingResultDeclaration<Parser, *mut Expression>>;

#[cfg(feature = "v8")]
pub type WrapIterSegmentedTableSegment = __wrap_iter<*mut SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type WrapIterSegmentedTableSegment_2 =
    __wrap_iter<*mut SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type WrapIterSegmentedTableSegment_3 = __wrap_iter<*mut SegmentedTableSegment<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type WrapIterSegmentedTableSegment_4 = __wrap_iter<*mut SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "unittests")]
pub type WrapIterStackEntry = __wrap_iter<*mut IteratorStackEntry<i32, i32>>;

#[cfg(feature = "v8")]
pub type WrapIterStackEntry_2 = __wrap_iter<*mut IteratorStackEntry<*mut ValueNode, Range>>;

#[cfg(feature = "v8")]
pub type WrapIterSubgraphBaseVariable =
    __wrap_iter<*const *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>;

impl<T: Copy> __wrap_iter<*const T> {
    #[inline]
    pub unsafe fn from_ptr(__u: __wrap_iter<*mut T>) -> Self { Self { __i: __u.__i } }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__i = (*this).__i.add(1);
        this
    }

    #[inline]
    pub unsafe fn dec_2(this: *mut Self) -> *mut Self {
        (*this).__i = (*this).__i.sub(1);
        this
    }

    #[inline]
    pub unsafe fn add_assign_2(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i = (*this).__i.offset(__n);
        this
    }

    #[inline]
    pub unsafe fn index_2(self, __n: isize) -> *const T { self.__i.offset(__n) }
}

impl<_Iter: Copy> __wrap_iter<_Iter> {
    #[inline]
    pub unsafe fn deref(self) -> _Iter { self.__i }

    #[inline]
    pub unsafe fn arrow(self) -> _Iter { self.__i }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self
    where
        Self: Inc,
    {
        let tmp = *this;
        <Self as Inc>::inc(this);
        tmp
    }

    #[inline]
    pub unsafe fn add(self, __n: isize) -> Self
    where
        Self: AddAssign<0>,
    {
        let mut w = self;
        <Self as AddAssign<0>>::add_assign(&raw mut w, __n);
        w
    }

    #[inline]
    pub unsafe fn sub(self, __n: isize) -> Self
    where
        Self: AddAssign<0>,
    {
        self.add(__n.wrapping_neg())
    }

    #[inline]
    pub unsafe fn with_x(__x: _Iter) -> Self { Self { __i: __x } }
}

impl<T: Copy> __wrap_iter<*mut T> {
    #[inline]
    pub unsafe fn inc_2(this: *mut Self) -> *mut Self {
        (*this).__i = (*this).__i.add(1);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).__i = (*this).__i.sub(1);
        this
    }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i = (*this).__i.offset(__n);
        this
    }

    #[inline]
    pub unsafe fn index(self, __n: isize) -> *mut T { self.__i.offset(__n) }
}

#[inline]
pub unsafe fn eq_wrap_iter<T: Copy>(p1: __wrap_iter<*mut T>, p2: __wrap_iter<*mut T>) -> bool { p1.__i == p2.__i }

#[inline]
pub unsafe fn eq_wrap_iter_wrap_iter<T: Copy>(p1: __wrap_iter<*const T>, p2: __wrap_iter<*const T>) -> bool {
    p1.__i == p2.__i
}

#[inline]
pub unsafe fn eq_wrap_iter_ptr<T: Copy>(__x: __wrap_iter<*const T>, __y: __wrap_iter<*mut T>) -> bool {
    __x.__i == __y.__i as *const T
}

#[inline]
pub unsafe fn cmp_ptr<T: Copy>(__x: __wrap_iter<*mut T>, __y: __wrap_iter<*mut T>) -> strong_ordering {
    if __x.__i < __y.__i {
        strong_ordering::LESS
    } else if __x.__i > __y.__i {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

#[inline]
pub unsafe fn cmp<T: Copy>(__x: __wrap_iter<*const T>, __y: __wrap_iter<*const T>) -> strong_ordering {
    if __x.__i < __y.__i {
        strong_ordering::LESS
    } else if __x.__i > __y.__i {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

#[inline]
pub unsafe fn sub_wrap_iter_ptr_wrap_iter<T: Copy>(__x: __wrap_iter<*const T>, __y: __wrap_iter<*mut T>) -> isize {
    rt::ptr_diff(__x.__i, __y.__i)
}

#[inline]
pub unsafe fn sub_wrap_iter_ptr_ptr___wrap_iter<T: Copy>(__x: __wrap_iter<*mut T>, __y: __wrap_iter<*mut T>) -> isize {
    rt::ptr_diff(__x.__i, __y.__i)
}

#[inline]
pub unsafe fn sub_wrap_iter<T: Copy>(__x: __wrap_iter<*const T>, __y: __wrap_iter<*const T>) -> isize {
    rt::ptr_diff(__x.__i, __y.__i)
}

#[cfg(feature = "v8")]
impl scope::New for __wrap_iter<*const i8> {
    #[inline(always)]
    unsafe fn new() -> Self { __wrap_iter::<*const i8>::new() }
}

pub trait Inc: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

impl<T: Copy> Inc for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { __wrap_iter::<*mut T>::inc_2(this) }
}

impl<T: Copy> Inc for __wrap_iter<*const T> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { __wrap_iter::<*const T>::inc(this) }
}

impl<T: Copy> Dec for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { __wrap_iter::<*mut T>::dec(this) }
}

impl<T: Copy> Dec for __wrap_iter<*const T> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { __wrap_iter::<*const T>::dec_2(this) }
}

impl<T: Copy> AddAssign<0> for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self { __wrap_iter::<*mut T>::add_assign(this, __n) }
}

impl<T: Copy> AddAssign<0> for __wrap_iter<*const T> {
    #[inline(always)]
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self { __wrap_iter::<*const T>::add_assign_2(this, __n) }
}

impl<T: Copy> Eq<*mut T> for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: Self) -> bool { eq_wrap_iter::<T>(p1, p2) }
}

impl<T: Copy> Eq<*const T> for __wrap_iter<*const T> {
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: Self) -> bool { eq_wrap_iter_wrap_iter::<T>(p1, p2) }
}

pub trait Cmp: Sized {
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering;
}

impl<T: Copy> Cmp for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering { cmp_ptr::<T>(__x, __y) }
}

impl<T: Copy> Cmp for __wrap_iter<*const T> {
    #[inline(always)]
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering { cmp::<T>(__x, __y) }
}

impl<T: Copy> Sub<*mut T> for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn sub(__x: Self, __y: Self) -> isize { sub_wrap_iter_ptr_ptr___wrap_iter::<T>(__x, __y) }
}

impl<T: Copy> Sub<*const T> for __wrap_iter<*const T> {
    #[inline(always)]
    unsafe fn sub(__x: Self, __y: Self) -> isize { sub_wrap_iter::<T>(__x, __y) }
}
