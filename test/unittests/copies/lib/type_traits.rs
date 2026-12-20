// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h, third_party/libc++/src/include/__type_traits/is_same.h

use crate::experimental::fuzztests::modules_fuzztest::{DefaultExportKind, ModuleGraphFuzzTest, ModuleGraphSpec};
use crate::include::cppgc::internal::pointer_policies::NoWriteBarrierPolicy;
use crate::include::cppgc::member::BasicMember;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::absl::functional::any_invocable::AnyInvocable_2;
use crate::lib::absl::functional::internal::any_invocable::{Impl_2, TypeErasedState};
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::{FindGenericClosureGCed, __equal_to};
use crate::lib::array::array;
use crate::lib::functional::{__bind_front_t, __perfect_forward_impl, function_2, function_6, plus};
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleList, TupleMemberPtr, TupleU8ListU8,
    TupleWasmOpcodeWasmOpcodeSimd128, tuple_13, tuple_1_3,
};
use crate::lib::type_traits::{__invoke_8, __invoke_void_return_wrapper};
use crate::lib::utility::{PairU8SpanTestObject, pair};
use crate::lib::variant::{
    AltASTNode, AltRegexpDFAEdge, AltTuple, DestroyClosure, GenericAssignClosureFunctionType,
    GenericAssignClosureMonostateMoveAssignment, GenericConstructClosureRegexpDFAEdge,
    TraitsElementOfImplCorpusTypeVariant, __alt, monostate,
};
use crate::lib::vector::vector;
use crate::opaque::UntracedMemberTag;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{AllocatedOperand, LocationOperand};
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::heap::local_heap::{ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure};
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::TaggedObject;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringFuzzTest;
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleModuleGraphSpec,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplInitClosureSimd128Array, AggregateOfImplInitClosureThenExportSpec,
    AggregateOfImplInitClosureWasmOpcodeElementOfImpl, AggregateOfImplU8InRangeImplU8,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplI32,
};
use crate::test_::unittests::heap::concurrent_allocation_unittest::ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure;
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;
use crate::test_::unittests::heap::heap_unittest::{
    TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure,
    TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure,
};
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure;
use crate::test_::unittests::wasm::run_wasm_unittest::{
    RunWasmI32ShrUOnDifferentRegistersClosure, RunWasmI64ShrUOnDifferentRegistersClosure,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::SimdCrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{ArrayType, FieldType, StructType};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::domain_core::ConstructorOfClosureValType;
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::FuzzingBitGenInvokeMockClosure;
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::ListRegisteredTestsClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplInitClosure, AggregateOfImplInitClosure_2,
    AggregateOfImplSimd128, AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplU8ArbitraryImpl,
    RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImplBool;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplStmtSpec,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, NodeCountClosure};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{MapImplInitClosure, MapImplInitClosureU8};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::VariantOfImplNumType;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::FixtureDriverTestClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    ForEachInputClosure, FuzzTest, FuzzTestFuzzerImpl, FuzzTestFuzzerImplInput, RuntimeWatchdog,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{FromCorpusClosure, IRObject};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceActionIgnoreIncomingArguments, OnceActionIgnoreIncomingArgumentsU32, OnceImpl, ReturnActionImpl,
    StdFunctionAdaptor,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ActionAdaptor;
use crate::third_party::re2::src::re2::regexp::Regexp;

#[inline]
pub unsafe fn __invoke_execute_while_parked_closure(
    __args: *mut ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>,
) {
    ExecuteWhileParkedClosure::<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>::call_test_body_closure(__args);
}

#[inline]
pub unsafe fn __invoke_execute_main_thread_while_parked_closure(
    __args: *mut ExecuteMainThreadWhileParkedClosure<
        ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
    >,
) {
    ExecuteMainThreadWhileParkedClosure::<
        ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
    >::call_test_body_closure(__args);
}

#[inline]
pub unsafe fn __invoke_closure_location_operand(
    __args: impl Fn(pair<LocationOperand, LocationOperand>) -> bool + Copy,
    __args_2: pair<LocationOperand, LocationOperand>,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_closure_machine_representation(
    __args: impl Fn(pair<MachineRepresentation, i32>) -> bool + Copy,
    __args_2: pair<MachineRepresentation, i32>,
) -> bool {
    __args(pair::<MachineRepresentation, i32>::from_pair_copy_2(__args_2))
}

#[inline]
pub unsafe fn __invoke_closure_allocated_operand(
    __args: impl Fn(*const AllocatedOperand) -> bool + Copy,
    __args_2: *const AllocatedOperand,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_closure_operation(
    __args: impl Fn(*const Operation) -> bool + Copy,
    __args_2: *mut Operation,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_closure_wasm_code(
    __args: impl Fn(*const WasmCode) -> bool + Copy,
    __args_2: *mut WasmCode,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_fast_type_id_type(
    __args: *mut FuzzingBitGenInvokeMockClosure,
    __args_2: FastTypeIdType,
    __args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    FuzzingBitGenInvokeMockClosure::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_fuzz_test(__args: *mut ListRegisteredTestsClosure, __args_2: *mut FuzzTest) {
    ListRegisteredTestsClosure::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_field_type_aggregate_of_impl(
    __args: *mut AggregateOfImplInitClosure<
        ArrayType,
        { RequireCustomCorpusType::Yes as i32 },
        AggregateOfImplConstructorOfClosure,
    >,
    __args_2: *mut AggregateOfImplConstructorOfClosure,
) -> TupleElementOfImplCorpusTypeTuple {
    AggregateOfImplInitClosure::<ArrayType, { RequireCustomCorpusType::Yes as i32 }, AggregateOfImplConstructorOfClosure>::call_field_type_aggregate_of_impl(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_wasm_opcode_element_of_impl_simd128(
    ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    __args: *mut AggregateOfImplInitClosureSimd128Array,
    __args_2: *mut ElementOfImplWasmOpcode,
    __args_3: *mut ElementOfImplWasmOpcode,
    __args_4: *mut ElementOfImplWasmOpcode,
    __args_5: *mut AggregateOfImplSimd128DomainSimd128Domain,
    __args_6: *mut AggregateOfImplU8InRangeImplU8,
    __args_7: *mut AggregateOfImplU8InRangeImplU8,
    __args_8: *mut AggregateOfImplU8InRangeImplU8,
    __args_9: *mut AggregateOfImplU8InRangeImplU8,
    __args_10: *mut AggregateOfImplU8InRangeImplU8,
    __args_11: *mut AggregateOfImplU8InRangeImplU8,
    __args_12: *mut InRangeImpl<i32>,
    __args_13: *mut ArbitraryImplBool,
) {
    AggregateOfImplInitClosureSimd128Array::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
        __args_11, __args_12, __args_13,
    );
}

#[inline]
pub unsafe fn __invoke_wasm_opcode_element_of_impl_wasm_opcode(
    ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __args: *mut AggregateOfImplInitClosureWasmOpcodeElementOfImpl,
    __args_2: *mut ElementOfImplWasmOpcode,
    __args_3: *mut ElementOfImplWasmOpcode,
    __args_4: *mut ElementOfImplWasmOpcode,
    __args_5: *mut ElementOfImplWasmOpcode,
    __args_6: *mut AggregateOfImplSimd128,
    __args_7: *mut OneOfImplI32,
    __args_8: *mut InRangeImpl<u8>,
    __args_9: *mut InRangeImpl<i32>,
    __args_10: *mut ArbitraryImplBool,
) {
    AggregateOfImplInitClosureWasmOpcodeElementOfImpl::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
    );
}

#[inline]
pub unsafe fn __invoke_constructor_of_closure(
    __args: *mut AggregateOfImplInitClosure_2<
        FieldType,
        { RequireCustomCorpusType::Yes as i32 },
        OneOfImplConstructorOfClosure,
        ArbitraryImplBool,
    >,
    __args_2: *mut OneOfImplConstructorOfClosure,
    __args_3: *mut ArbitraryImplBool,
) -> TupleElementOfImplCorpusTypeVariantVariant {
    AggregateOfImplInitClosure_2::<
        FieldType,
        { RequireCustomCorpusType::Yes as i32 },
        OneOfImplConstructorOfClosure,
        ArbitraryImplBool,
    >::call_constructor_of_closure(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_edge_spec(
    ret: *mut TupleU8ListU8,
    __args: *mut AggregateOfImplInitClosureThenExportSpec,
    __args_2: *mut SequenceContainerOfImplEdgeSpec,
    __args_3: *mut ElementOfImpl<DefaultExportKind>,
    __args_4: *mut InRangeImpl<u8>,
    __args_5: *mut AggregateOfImplU8ArbitraryImpl,
    __args_6: *mut SequenceContainerOfImplStmtSpec,
) {
    AggregateOfImplInitClosureThenExportSpec::call(ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6);
}

#[inline]
pub unsafe fn __invoke_field_type_vector(
    ret: *mut TupleList<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
    __args: *mut AggregateOfImplInitClosure<
        StructType,
        { RequireCustomCorpusType::Yes as i32 },
        SequenceContainerOfImplFieldType,
    >,
    __args_2: *mut SequenceContainerOfImplFieldType,
) {
    AggregateOfImplInitClosure::<StructType, { RequireCustomCorpusType::Yes as i32 }, SequenceContainerOfImplFieldType>::call_field_type_vector(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_ast_node(
    __args: *mut NodeCountClosure,
    __args_2: *const vector<ASTNode, allocator<ASTNode>>,
) -> usize {
    NodeCountClosure::call_ast_node(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_wasm_opcode_element_of_impl_u8(
    __args: *mut MapImplInitClosureU8,
    __args_2: *mut ElementOfImplWasmOpcode,
    __args_3: *mut ElementOfImplWasmOpcode,
    __args_4: *mut InRangeImpl<u8>,
    __args_5: *mut InRangeImpl<u8>,
    __args_6: *mut ElementOfImplWasmOpcode,
    __args_7: *mut ElementOfImplWasmOpcode,
    __args_8: *mut InRangeImpl<u8>,
    __args_9: *mut InRangeImpl<u8>,
    __args_10: *mut ElementOfImplWasmOpcode,
    __args_11: *mut InRangeImpl<u8>,
    __args_12: *mut ArbitraryImplBool,
    __args_13: *mut ElementOfImplWasmOpcode,
    __args_14: *mut ArbitraryImplBool,
) -> tuple_13<ElementOfImplCorpusType, u8, bool> {
    MapImplInitClosureU8::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14,
    )
}

#[inline]
pub unsafe fn __invoke_num_type(
    __args: *mut MapImplInitClosure<ConstructorOfClosureValType<VariantOfImplNumType>, VariantOfImplNumType>,
    __args_2: *mut VariantOfImplNumType,
) -> TupleElementOfImplCorpusTypeVariant {
    MapImplInitClosure::<ConstructorOfClosureValType<VariantOfImplNumType>, VariantOfImplNumType>::call_num_type(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_i32(
    __args: *mut FixtureDriverTestClosure<SimplifiedLoweringFuzzTest, tuple_1_3>,
    __args_2: *mut i32,
) {
    FixtureDriverTestClosure::<SimplifiedLoweringFuzzTest, tuple_1_3>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_module_graph_spec(
    __args: *mut FixtureDriverTestClosure<ModuleGraphFuzzTest, TupleModuleGraphSpec>,
    __args_2: *mut ModuleGraphSpec,
) {
    FixtureDriverTestClosure::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_wasm_opcode_ref(
    __args: *mut FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>,
    __args_2: *mut WasmOpcode,
    __args_3: *mut WasmOpcode,
    __args_4: *mut WasmOpcode,
    __args_5: *mut WasmOpcode,
    __args_6: *mut array<Simd128, 2>,
    __args_7: *mut i32,
    __args_8: *mut u8,
    __args_9: *mut i32,
    __args_10: *mut bool,
) {
    FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
    );
}

#[inline]
pub unsafe fn __invoke_string_view_for_each_input_closure(
    ret: *mut Status,
    __args: *mut ForEachInputClosure,
    __args_2: string_view,
    __args_3: optional<i32>,
    __args_4: *mut string,
) {
    ForEachInputClosure::call(ret, __args, __args_2, __args_3, &mut rt::scoped(string::new_move(__args_4)).0);
}

#[inline]
pub unsafe fn __invoke_u8(
    ret: *mut IRObject,
    __args: *mut FromCorpusClosure<array<u8, 16>>,
    __args_2: *const u8,
    __args_3: *const u8,
    __args_4: *const u8,
    __args_5: *const u8,
    __args_6: *const u8,
    __args_7: *const u8,
    __args_8: *const u8,
    __args_9: *const u8,
    __args_10: *const u8,
    __args_11: *const u8,
    __args_12: *const u8,
    __args_13: *const u8,
    __args_14: *const u8,
    __args_15: *const u8,
    __args_16: *const u8,
    __args_17: *const u8,
) {
    FromCorpusClosure::<array<u8, 16>>::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
        __args_11, __args_12, __args_13, __args_14, __args_15, __args_16, __args_17,
    );
}

#[inline]
pub unsafe fn __invoke_u8_span(
    __args: impl Fn(*const PairU8SpanTestObject, span<u8, *const u8>) -> bool + Copy,
    __args_2: *const PairU8SpanTestObject,
    __args_3: span<u8, *const u8>,
) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_closure_regexp(__args: impl Fn(*mut Regexp) -> bool + Copy, __args_2: *mut Regexp) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_closure_wasm_code_2(
    __args: impl Fn(*mut WasmCode) -> bool + Copy,
    __args_2: *mut WasmCode,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_g_ced(
    __args: *mut FindGenericClosureGCed,
    __args_2: *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
) -> bool {
    FindGenericClosureGCed::call_g_ced(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_alt_ref_destroy_closure(
    __args: *mut DestroyClosure<TraitsElementOfImplCorpusTypeVariant>,
    __args_2: *mut AltTuple,
) {
    DestroyClosure::<TraitsElementOfImplCorpusTypeVariant>::call_element_of_impl_corpus_type(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_alt(__args: *mut GenericConstructClosureRegexpDFAEdge, __args_2: *const AltRegexpDFAEdge) {
    GenericConstructClosureRegexpDFAEdge::call_monostate_copy_constructor_regexp_dfa_edge(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_alt_2(__args: *mut GenericConstructClosureRegexpDFAEdge, __args_2: *const AltASTNode) {
    GenericConstructClosureRegexpDFAEdge::call_monostate_copy_constructor_regexp_dfa_edge_2(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_alt_ref_generic_assign_closure(
    __args: *mut GenericAssignClosureMonostateMoveAssignment,
    __args_2: *mut __alt<0, monostate>,
    __args_3: *mut __alt<0, monostate>,
) {
    GenericAssignClosureMonostateMoveAssignment::call_monostate(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_alt_ref_generic_assign_closure_2(
    __args: *mut GenericAssignClosureMonostateMoveAssignment,
    __args_2: *mut AltASTNode,
    __args_3: *mut AltASTNode,
) {
    GenericAssignClosureMonostateMoveAssignment::call_monostate_2(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_alt_ref_generic_assign_closure_3(
    __args: *mut GenericAssignClosureFunctionType,
    __args_2: *mut __alt<2, ArrayType>,
    __args_3: *mut __alt<2, ArrayType>,
) {
    GenericAssignClosureFunctionType::call_function_type(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_closure_i32(__args: impl Fn(pair<i32, i32>) -> bool + Copy, __args_2: pair<i32, i32>) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_string_view_fn(__args: *const AnyInvocable_2, __args_2: string_view, __args_3: Span<string>) {
    Impl_2::<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)>::call_string_view(
        __args as *const Impl_2<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)>,
        __args_2,
        __args_3,
    );
}

#[inline]
pub unsafe fn __invoke_string_view_member(
    __args: *mut __bind_front_t<*mut FuzzTestFuzzerImpl, TupleMemberPtr<*mut FuzzTestFuzzerImpl>>,
    __args_2: string_view,
    __args_3: optional<i32>,
    __args_4: *mut FuzzTestFuzzerImplInput,
) {
    __perfect_forward_impl::<*mut FuzzTestFuzzerImpl, TupleMemberPtr<*mut FuzzTestFuzzerImpl>>::call_with_2_args(
        __args as *mut __perfect_forward_impl<*mut FuzzTestFuzzerImpl, TupleMemberPtr<*mut FuzzTestFuzzerImpl>>,
        __args_2,
        __args_3,
        __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_member(__args: *mut __bind_front_t<*mut RuntimeWatchdog, TupleMemberPtr<*mut RuntimeWatchdog>>) {
    __perfect_forward_impl::<*mut RuntimeWatchdog, TupleMemberPtr<*mut RuntimeWatchdog>>::call(
        __args as *mut __perfect_forward_impl<*mut RuntimeWatchdog, TupleMemberPtr<*mut RuntimeWatchdog>>,
    );
}

#[inline]
pub unsafe fn __invoke_test_class1(__args: __equal_to, __args_2: TestClass1, __args_3: TestClass1) -> bool {
    __args.call_test_class1(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_number_format_span(
    __args: __equal_to,
    __args_2: *const NumberFormatSpan,
    __args_3: *const NumberFormatSpan,
) -> bool {
    __args.call_number_format_span(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_object(__args: __equal_to, __args_2: TaggedObject, __args_3: TaggedObject) -> bool {
    __args.call_object(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_string(__args: __equal_to, __args_2: *mut string, __args_3: *mut string) -> bool {
    __args.call_string(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_u32(__args: plus<u32>, __args_2: u32, __args_3: u32) -> u32 { __args.call(__args_2, __args_3) }

#[inline]
pub unsafe fn __invoke_u16(__args: plus<u16>, __args_2: u16, __args_3: u16) -> u16 { __args.call(__args_2, __args_3) }

#[inline]
pub unsafe fn __invoke_usize_once_impl(__args: StdFunctionAdaptor<OnceImpl<i32, usize>>) -> usize { __args.call_fn() }

#[inline]
pub unsafe fn __invoke_isolate(
    __args: StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>,
    __args_2: *mut *mut Isolate,
    __args_3: *mut Local<SharedArrayBuffer>,
) -> Maybe<u32> {
    __args.call_shared_array_buffer(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_node(
    __args: StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>,
    __args_2: *mut *mut Node,
) -> Reduction {
    __args.call_reduction(__args_2)
}

#[inline]
pub unsafe fn __invoke_test_body_closure(
    __args: StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
) {
    __args.call_fn();
}

#[inline]
pub unsafe fn __invoke_usize_impl(__args: ReturnActionImpl<i32, usize>) -> usize { __args.call() }

#[inline]
pub unsafe fn __invoke_action_adaptor(__args: ActionAdaptor<function_2<usize>>) -> usize { __args.call() }

#[inline]
pub unsafe fn __invoke_action_adaptor_2(__args: ActionAdaptor<function_6>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_fuzz_test_fuzzer_impl(
    __args: *mut rt::MemberFn,
    __args_2: *mut FuzzTestFuzzerImpl,
    __args_3: string_view,
    __args_4: optional<i32>,
    __args_5: *mut FuzzTestFuzzerImplInput,
) {
    (*__args)
        .get::<unsafe fn(*mut FuzzTestFuzzerImpl, string_view, usize, *const FuzzTestFuzzerImplInput), _>(__args_2)(
        (*__args).adjust(__args_2),
        __args_3,
        rt::same_bytes(__args_4),
        __args_5,
    );
}

impl __invoke_void_return_wrapper<i32> {
    #[inline]
    pub unsafe fn __call_i32_run_wasm_i32_shr_u_on_different_registers_closure(
        __args: *mut RunWasmI32ShrUOnDifferentRegistersClosure,
        __args_2: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        __invoke_8::<RunWasmI32ShrUOnDifferentRegistersClosure, i32, i32, *mut bool, u32>(
            __args, __args_2, __args_3, __args_4,
        ) as i32
    }
}

impl __invoke_void_return_wrapper<isize> {
    #[inline]
    pub unsafe fn __call_isize_run_wasm_i64_shr_u_on_different_registers_closure(
        __args: *mut RunWasmI64ShrUOnDifferentRegistersClosure,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        __invoke_8::<RunWasmI64ShrUOnDifferentRegistersClosure, isize, isize, *mut bool, usize>(
            __args, __args_2, __args_3, __args_4,
        ) as isize
    }
}

impl __invoke_void_return_wrapper<*mut rt::c_void> {
    #[inline]
    pub unsafe fn __call_usize(
        __args: *mut TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure,
        __args_2: usize,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }
}

#[inline]
pub unsafe fn __invoke_r_i32(
    __args: *mut RunWasmI32ShrUOnDifferentRegistersClosure,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__call_i32_run_wasm_i32_shr_u_on_different_registers_closure(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_r_isize(
    __args: *mut RunWasmI64ShrUOnDifferentRegistersClosure,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__call_isize_run_wasm_i64_shr_u_on_different_registers_closure(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_r_void(
    __args: *mut TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure,
    __args_2: usize,
) -> *mut rt::c_void {
    __invoke_void_return_wrapper::<*mut rt::c_void>::__call_usize(__args, __args_2)
}

pub const IS_SAME_V: bool = false;

pub static IS_SAME_V_C0_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub const IS_SAME_V_OP_MASK_T: bool = true;

pub static IS_SAME_V_A11F8_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_B11F8_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_B0_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_B0100_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_D0100_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_A0_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_C0_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11_F8_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11_F8_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);
