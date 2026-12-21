// Copyright 2005, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/gtest.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::cppgc::heap_statistics::DetailLevel;
use crate::include::cppgc::internal::caged_heap_local_data::AgeTableAge;
use crate::include::cppgc::internal::gc_info::GCInfo;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::internal::write_barrier::WriteBarrierType;
use crate::include::cppgc::member::{BasicMemberCompactableGCed, MemberWithCustomBarrier, eq_member};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_object::Object;
use crate::include::v8_platform::PagePermissions;
use crate::include::v8_promise::PromiseState;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::atomic::{AtomicBaseFalse, AtomicJobState, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::compare::{
    CmpUnspecifiedParam, ge, ge_cmp_unspecified_param, gt_strong_ordering_2, le_2, le_cmp_unspecified_param,
    lt_strong_ordering_2,
};
use crate::lib::filesystem::path;
use crate::lib::hash_table::{HashNodeI32String, __hash_iterator};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, eq_value_ptrrtcvoid, shared_ptr, unique_ptr};
use crate::lib::optional::{OptionalStringBasicString, eq_value_2, nullopt_t, optional_2};
use crate::lib::ostream::print_str;
use crate::lib::span::{span, span_2};
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::tuple::tuple;
use crate::src::base::unique_array;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::flags::{Flags, Flags1};
use crate::src::base::platform::platform;
use crate::src::base::platform::memory_protection_key::MemoryProtectionKeyPermission;
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::platform::time::{ThreadTicks, Time, TimeDelta, TimeTicks};
use crate::src::base::small_map::SmallMapIteratorI8;
use crate::src::base::strong_alias::{GCEpoch, SharedFlag};
use crate::src::base::threaded_list::ThreadedListBaseIterator;
use crate::src::base::unique_array::{UniqueArray, eq_span};
use crate::src::base::vector::Vector;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::x64::assembler_x64::RoundingMode;
use crate::src::common::globals::{
    AllocationSpace, BranchHint, ExtendedMapKind, HeapObjectReferenceType, InlineCacheState, LanguageMode,
    ParseRestriction, ScopeType, VariableAllocationInfo, VariableLocation, VariableMode,
};
use crate::src::compiler::{common_operator, frame_states, wasm_compiler_definitions};
use crate::src::compiler::backend::instruction::InstructionOperandKind;
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, FlagsCondition, FlagsMode, LaneSize, RecordWriteMode, VectorLength,
};
use crate::src::compiler::backend::simd_shuffle::CanonicalShuffle;
use crate::src::compiler::common_operator::DeoptimizeParameters;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::node::{InputsConstIterator, UsesConstIterator};
use crate::src::compiler::node_matchers::DisplacementMode;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::{ElementAccess, NumberOperationHint};
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOpKind, ConstantOpKind, LoadOp, LoadOpKind, Operation,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::snapshot_table::{
    NoKeyData, SnapshotTableEntryNoKeyData, SnapshotTableKey, SnapshotTableSnapshot,
};
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::JobState;
use crate::src::debug::debug_interface::PropertyIterator;
use crate::src::diagnostics::eh_frame::{DwarfEncodingSpecifiers, DwarfOpcodes};
use crate::src::flags::flags::FlagValue;
use crate::src::heap::memory_reducer::MemoryReducerId;
use crate::src::interpreter::bytecode_operands::OperandScale;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::maglev::hamt::HAMTIterator;
use crate::src::maglev::maglev_kna_map::{KnaMapConstIteratorI32KnaMap, KnaMapIteratorI32};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::map::Map;
use crate::src::objects::scope_info::ScopeInfoFlags;
use crate::src::objects::script::CompilationKind;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Number};
use crate::src::profiler::heap_snapshot_generator::{HeapEntryType, HeapGraphEdgeType};
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::segmented_table::SegmentedTableBaseSegmentBase;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::torque::ls::message::DiagnosticSeverity;
use crate::src::torque::source_positions::{LineAndColumn, SourcePosition};
use crate::src::wasm::baseline::liftoff_register::LiftoffRegList;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, GenericKind, HeapType, IndependentHeapType, IndependentValueType, ValueType,
};
use crate::src::wasm::wasm_module::{AddressType, CallTarget, WasmDebugSymbolsType, WasmModule};
use crate::test_::shared::copies::src::base::strong_alias;
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;
use crate::test_::unittests::base::doubly_threaded_list_unittest::{
    DoublyThreadedListTestBasicTestTestTestBodyElem, DoublyThreadedListTestIteratorTestTestTestBodyElem,
};
use crate::test_::unittests::base::flags_unittest::{Flag1, Option_};
use crate::test_::unittests::base::threaded_list_unittest::{OtherTraits, ThreadedListTestNode};
use crate::test_::unittests::compiler::js_operator_unittest;
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::include::v8_traced_handle;
use crate::test_::unittests::copies::include::cppgc::member::{
    eq_compactable_g_ced, eq_sentinel_pointer, ne_compactable_g_ced,
};
use crate::test_::unittests::copies::include::v8_traced_handle::ne;
use crate::test_::unittests::copies::lib::optional::eq_usize_2;
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolBool, TupleI32TestCaseData, TupleMachineRepresentationMachineRepresentation,
    TupleMachineRepresentationMachineType, TupleParameterType, TupleValueTypeSharedFlagSharedFlagTag,
};
use crate::test_::unittests::copies::src::base::platform::platform::cmp;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    format_for_comparison_failure_message_dwarf_encoding_specifiers, format_for_comparison_failure_message_wasm_module,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_g_test_test_adaptor;
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::cppgc::allocation_unittest::LargeSampledObject;
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed;
use crate::test_::unittests::heap::cppgc::heap_unittest::Foo;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::test_::unittests::zone::zone_compact_set_unittest;
use crate::test_::unittests::zone::zone_compact_set_unittest::HandleLike;
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::{
    GTestTestAdaptor, RegisterFuzzTestAsGTestClosure,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    EqHelper, FactoryImpl, FactoryImplVtable, ScopedTrace, Test, TestInfo, TestWithParam, TestWithParamVtable,
    WithParamInterface, WithParamInterfaceVtable, cmp_helper_eq_failure, cmp_helper_eq_failure_2,
    cmp_helper_eq_failure_3, cmp_helper_eq_failure_4, cmp_helper_eq_failure_5, cmp_helper_eq_failure_6,
    cmp_helper_eq_failure_7, cmp_helper_eq_failure_8, cmp_helper_eq_failure_ptr_ptr,
    cmp_helper_eq_failure_sentinel_pointer, cmp_helper_eq_failure_u8, cmp_helper_eq_failure_u8_2,
    cmp_helper_eq_void_void, cmp_helper_op_failure, cmp_helper_op_failure_2, cmp_helper_op_failure_3,
    cmp_helper_op_failure_4, cmp_helper_op_failure_5, cmp_helper_op_failure_ptrrtcvoid,
    cmp_helper_op_failure_ptrrtcvoid_unique_ptr, cmp_helper_op_failure_unique_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    FormatForComparison, FormatForComparisonPtr, FormatForComparisonPtrI8, FormatForComparisonStr, UniversalPrinter,
    UniversalPrinterNulloptT, format_for_comparison_failure_message, format_for_comparison_failure_message_2,
    format_for_comparison_failure_message_3, format_for_comparison_failure_message_7,
    format_for_comparison_failure_message_array, format_for_comparison_failure_message_i8,
    format_for_comparison_failure_message_optional, format_for_comparison_failure_message_ptr,
    format_for_comparison_failure_message_ptrrtcvoid, format_for_comparison_failure_message_str,
    format_for_comparison_failure_message_string, format_for_comparison_failure_message_u8,
    format_for_comparison_failure_message_u8_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{GTestLog, GTestLogSeverity};
use crate::third_party::googletest::src::googletest::src::gtest::{eq_failure, is_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{assertion_failure, assertion_success};
use crate::third_party::inspector_protocol::crdtp::cbor::CBORTokenTag;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchCode;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Separate the error generating code from the code path to reduce the stack
/// frame size of cmp_helper_eq. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_* in a tight loop.
pub unsafe fn cmp_helper_eq_failure_str_i8(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<[i8; 1]>,
    rhs: Ptr<Ptr<i8>>,
) {
    rt::object!(
        string,
        t = format_for_comparison_failure_message_array::<Ptr<i8>, i8, 1, FormatForComparisonPtr<Ptr<i8>>>(lhs, rhs)
    );
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message::<i8, Ptr<[i8; 1]>, FormatForComparisonPtr<[i8; 1]>, ()>(*rhs, lhs)
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_string_str(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<i8>>,
    rhs: Ptr<string>,
) {
    rt::object!(
        string,
        t = format_for_comparison_failure_message::<i8, Ptr<string>, FormatForComparisonStr, ()>(*lhs, rhs)
    );
    rt::object!(string, t_2 = format_for_comparison_failure_message_string::<Ptr<i8>>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_string_view(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<i8>>,
    rhs: Ptr<string_view>,
) {
    rt::object!(
        string,
        t = format_for_comparison_failure_message::<i8, Ptr<string_view>, FormatForComparisonPtr<string_view>, ()>(
            *lhs, rhs
        )
    );
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message::<string_view, Ptr<Ptr<i8>>, FormatForComparison, UniversalPrinter>(
            rhs, lhs
        )
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_str_str(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<u8>>,
    rhs: Ptr<Ptr<u8>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_str::<Ptr<u8>>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_str::<Ptr<u8>>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_u8_ptr_str(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<u8>>,
    rhs: Ptr<Ptr<u8>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_str::<Ptr<u8>>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_u8_ptr::<Ptr<u8>>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_compactable_g_ced_basic_member(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<CompactableGCed>>,
    rhs: Ptr<BasicMemberCompactableGCed>,
) {
    rt::object!(
        string,
        t = format_for_comparison_failure_message_ptr::<CompactableGCed, Ptr<BasicMemberCompactableGCed>>(lhs, rhs)
    );
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message_3::<
            Ptr<BasicMemberCompactableGCed>,
            Ptr<Ptr<CompactableGCed>>,
            UniversalPrinter,
        >(rhs, lhs)
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_compactable_g_ced_ptr(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<BasicMemberCompactableGCed>,
    rhs: Ptr<Ptr<CompactableGCed>>,
) {
    rt::object!(
        string,
        t = format_for_comparison_failure_message_3::<
            Ptr<BasicMemberCompactableGCed>,
            Ptr<Ptr<CompactableGCed>>,
            UniversalPrinter,
        >(lhs, rhs)
    );
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message_ptr::<CompactableGCed, Ptr<BasicMemberCompactableGCed>>(rhs, lhs)
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_i8_i32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<i8>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_2::<i32, i8>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_i8::<i32>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_diagnostic_severity(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<DiagnosticSeverity>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_2::<i32, DiagnosticSeverity>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_7::<i32>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_i32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i8>,
    rhs: Ptr<i32>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_i8::<i32>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_2::<i32, i8>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_i8_i8(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i8>,
    rhs: Ptr<i8>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_i8::<i8>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_i8::<i8>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_usize_optional(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<nullopt_t>,
    rhs: Ptr<optional_2<usize>>,
) {
    rt::object!(
        string,
        t = format_for_comparison_failure_message::<
            nullopt_t,
            Ptr<optional_2<usize>>,
            FormatForComparison,
            UniversalPrinterNulloptT,
        >(lhs, rhs)
    );
    rt::object!(string, t_2 = format_for_comparison_failure_message_optional::<usize, nullopt_t>(rhs, *lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_nullopt_t(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<optional_2<usize>>,
    rhs: Ptr<nullopt_t>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_optional::<usize, nullopt_t>(lhs, *rhs));
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message::<
            nullopt_t,
            Ptr<optional_2<usize>>,
            FormatForComparison,
            UniversalPrinterNulloptT,
        >(rhs, lhs)
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_usize(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<optional_2<usize>>,
    rhs: Ptr<usize>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_optional::<usize, Ptr<usize>>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_2::<usize, optional_2<usize>>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_string_string(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<string>,
    rhs: Ptr<string>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_string::<string>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_string::<string>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_i8_array(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<string_view>,
    rhs: Ptr<[i8; 16]>,
) {
    rt::object!(
        string,
        t = format_for_comparison_failure_message::<string_view, Ptr<[i8; 16]>, FormatForComparison, UniversalPrinter>(
            lhs, rhs
        )
    );
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message_array::<string_view, i8, 16, FormatForComparisonPtr<string_view>>(
            rhs, lhs
        )
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_str_u8(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<u8>>,
    rhs: Ptr<Ptr<u8>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_u8_ptr::<Ptr<u8>>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_str::<Ptr<u8>>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_ptrrtcvoid(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<u8>>,
    rhs: Ptr<Ptr<rt::c_void>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_u8_ptr::<Ptr<rt::c_void>>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_ptrrtcvoid::<Ptr<u8>>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_u8_ptr_u8_ptr(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<u8>>,
    rhs: Ptr<Ptr<u8>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_u8_ptr::<Ptr<u8>>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_u8_ptr::<Ptr<u8>>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_u8_u8(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u8>,
    rhs: Ptr<u8>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_u8::<u8>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_u8::<u8>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_u8_ptr_u8_array(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<[u8; 17]>,
    rhs: Ptr<Ptr<u8>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_array::<Ptr<u8>, u8, 17, ()>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_u8_ptr::<[u8; 17]>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_usize_atomic(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u32>,
    rhs: Ptr<atomic<usize, __atomic_base<usize>>>,
) {
    rt::object!(
        string,
        t = format_for_comparison_failure_message_2::<u32, atomic<usize, __atomic_base<usize>>>(lhs, rhs)
    );
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message_3::<
            Ptr<atomic<usize, __atomic_base<usize>>>,
            Ptr<u32>,
            UniversalPrinter,
        >(rhs, lhs)
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub unsafe fn cmp_helper_eq_failure_u8_dwarf_encoding_specifiers(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<DwarfEncodingSpecifiers>,
    rhs: Ptr<u8>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_dwarf_encoding_specifiers(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_u8::<DwarfEncodingSpecifiers>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

/// The helper function for {ASSERT|EXPECT}_EQ.
pub unsafe fn cmp_helper_eq_test_body_elem_2(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>,
    rhs: Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>,
) {
    if (*lhs).eq(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_test_body_elem(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>,
    rhs: Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>,
) {
    if (*lhs).eq(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_bool_i32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<bool>,
    rhs: Ptr<i32>,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_bool_source_location(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<bool>,
    rhs: Ptr<SourceLocation>,
) {
    if *lhs == rhs.to_bool() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i8_i8(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i8>,
    rhs: Ptr<i8>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i8_array(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<[i8; 1]>,
    rhs: Ptr<Ptr<i8>>,
) {
    if lhs.cast() == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_str_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_str_string(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<i8>>,
    rhs: Ptr<string>,
) {
    if eq_str(rhs, *lhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_string_str(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_str_string_view(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<i8>>,
    rhs: Ptr<string_view>,
) {
    if eq(*rhs, string_view::from_value(*lhs)) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_string_view(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_str_str(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<u8>>,
    rhs: Ptr<Ptr<u8>>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_str_str(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_str_u8(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<u8>>,
    rhs: Ptr<Ptr<u8>>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_ptr_str(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_load_op(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<LoadOp>>,
    rhs: Ptr<Ptr<Operation>>,
) {
    if (*lhs).base.base.p() == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptr_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_void(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<rt::c_void>>,
    rhs: Ptr<StackSlot>,
) {
    if *lhs == rhs.to_void_ptr() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_detail_level(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<DetailLevel>,
    rhs: Ptr<DetailLevel>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_compactable_g_ced_ptr(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<CompactableGCed>>,
    rhs: Ptr<BasicMemberCompactableGCed>,
) {
    if eq_compactable_g_ced(*lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_compactable_g_ced_basic_member(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_foo(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<Foo>>,
    rhs: Ptr<Ptr<rt::c_void>>,
) {
    if rt::load_volatile::<Ptr<Foo>>(lhs).cast() == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_age_table_age(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<AgeTableAge>,
    rhs: Ptr<AgeTableAge>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_compactable_g_ced_basic_member(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<BasicMemberCompactableGCed>,
    rhs: Ptr<Ptr<CompactableGCed>>,
) {
    if eq_member(lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_compactable_g_ced_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_sentinel_pointer(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<SentinelPointer>,
    rhs: Ptr<MemberWithCustomBarrier>,
) {
    if eq_sentinel_pointer(*lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_sentinel_pointer(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_write_barrier_type(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<WriteBarrierType>,
    rhs: Ptr<WriteBarrierType>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_f64(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<f64>,
) {
    if *lhs as f64 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_6(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_i16(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<i16>,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_i8(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<i8>,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_i8_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_u8(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<u8>,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_u16(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<u16>,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_memory_reducer_id(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<MemoryReducerId>,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_6(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_diagnostic_severity(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<DiagnosticSeverity>,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_diagnostic_severity(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i64(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i64>,
    rhs: Ptr<i64>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_isize(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<isize>,
    rhs: Ptr<u32>,
) {
    if *lhs == *rhs as isize {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i16_i32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i16>,
    rhs: Ptr<i32>,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i16_i16(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i16>,
    rhs: Ptr<i16>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i8_i32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i8>,
    rhs: Ptr<i32>,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i8_i8_2(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i8>,
    rhs: Ptr<i8>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_i8_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_job_state(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<AtomicJobState>,
    rhs: Ptr<JobState>,
) {
    if AtomicBaseFalse::<JobState, __cxx_atomic_base_impl<JobState>>::to_value(&*lhs) == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_string_optional(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<OptionalStringBasicString>,
    rhs: Ptr<nullopt_t>,
) {
    if eq_value_2(lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    gtest::cmp_helper_eq_failure_nullopt_t(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize_optional(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<optional_2<usize>>,
    rhs: Ptr<usize>,
) {
    if eq_usize_2(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_span(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<span_2<i32, 3>>,
    rhs: Ptr<UniqueArray<i32>>,
) {
    if eq_span(rhs, span::from_span_3(*lhs)) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_string_basic_string(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<string>,
    rhs: Ptr<string>,
) {
    if crate::lib::string::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_string_string(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_string_view(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<string_view>,
    rhs: Ptr<[i8; 16]>,
) {
    if eq(*lhs, string_view::from_value(rhs.cast())) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_i8_array(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_ptr_str(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<u8>>,
    rhs: Ptr<Ptr<u8>>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_str_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_ptr_ptrrtcvoid(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<u8>>,
    rhs: Ptr<Ptr<rt::c_void>>,
) {
    if (*lhs).is_null() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptrrtcvoid(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_ptr_u8(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<u8>>,
    rhs: Ptr<Ptr<u8>>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_ptr_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_i32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u8>,
    rhs: Ptr<i32>,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_u8(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u8>,
    rhs: Ptr<u8>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_u32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u8>,
    rhs: Ptr<u32>,
) {
    if *lhs as u32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_usize(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u8>,
    rhs: Ptr<usize>,
) {
    if *lhs as usize == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_array(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<[u8; 17]>,
    rhs: Ptr<Ptr<u8>>,
) {
    if lhs.cast() == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_ptr_u8_array(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_f64(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u32>,
    rhs: Ptr<f64>,
) {
    if *lhs as f64 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_6(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_isize(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u32>,
    rhs: Ptr<isize>,
) {
    if *lhs as isize == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_usize(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u32>,
    rhs: Ptr<atomic<usize, __atomic_base<usize>>>,
) {
    if *lhs as usize == rhs.to_value() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_usize_atomic(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_u8(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u32>,
    rhs: Ptr<u8>,
) {
    if *lhs == *rhs as u32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u64(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u64>,
    rhs: Ptr<u64>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<usize>,
    rhs: Ptr<u8>,
) {
    if *lhs == *rhs as usize {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u16_i32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u16>,
    rhs: Ptr<i32>,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u16_u32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u16>,
    rhs: Ptr<u32>,
) {
    if *lhs as u32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u16_u16(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u16>,
    rhs: Ptr<u16>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_crash_key_size(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<CrashKeySize>,
    rhs: Ptr<CrashKeySize>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_bool_maybe(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Maybe<bool>>,
    rhs: Ptr<Maybe<bool>>,
) {
    if (*lhs).eq(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_microtasks_policy(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<MicrotasksPolicy>,
    rhs: Ptr<MicrotasksPolicy>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_page_permissions(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<PagePermissions>,
    rhs: Ptr<PagePermissions>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_promise_state(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<PromiseState>,
    rhs: Ptr<PromiseState>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_traced_reference_base(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TracedReferenceBase>,
    rhs: Ptr<Local<Object>>,
) {
    if v8_traced_handle::eq(*lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_flag1(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Flag1>,
    rhs: Ptr<i32>,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_test_flag(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TestFlag>,
    rhs: Ptr<TestFlag>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_option(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Option_>,
    rhs: Ptr<i32>,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_address_region(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<AddressRegion>,
    rhs: Ptr<AddressRegion>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_memory_protection_key_permission(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<MemoryProtectionKeyPermission>,
    rhs: Ptr<MemoryProtectionKeyPermission>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_small_map_iterator(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<SmallMapIteratorI8>,
    rhs: Ptr<SmallMapIteratorI8>,
) {
    if (*lhs).eq::<__hash_iterator<Ptr<HashNodeI32String>>>(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_stack_slot(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<StackSlot>,
    rhs: Ptr<Ptr<rt::c_void>>,
) {
    if lhs.to_void_ptr() == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_threaded_list_base_iterator(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>>,
    rhs: Ptr<ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_time(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Time>,
    rhs: Ptr<Time>,
) {
    if (*lhs).eq(rhs.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_vector(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Vector<u8>>,
    rhs: Ptr<UniqueArray<u8>>,
) {
    if eq_span(rhs, span::from_value(*lhs)) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_7::<_, _, UniversalPrinter>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_vector(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Vector<i32>>,
    rhs: Ptr<Vector<i32>>,
) {
    if (*lhs).eq_as(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_allocation_space(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<AllocationSpace>,
    rhs: Ptr<AllocationSpace>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_atomic_memory_order(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<AtomicMemoryOrder>,
    rhs: Ptr<AtomicMemoryOrder>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_branch_hint(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<BranchHint>,
    rhs: Ptr<BranchHint>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_dwarf_encoding_specifiers(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<DwarfEncodingSpecifiers>,
    rhs: Ptr<u8>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_dwarf_encoding_specifiers(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_dwarf_opcodes(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<DwarfOpcodes>,
    rhs: Ptr<DwarfOpcodes>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_elements_kind(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<ElementsKind>,
    rhs: Ptr<ElementsKind>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_extended_map_kind(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<ExtendedMapKind>,
    rhs: Ptr<ExtendedMapKind>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_flag_value(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<FlagValue<u32>>,
    rhs: Ptr<f64>,
) {
    if lhs.to_value() as f64 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_function_syntax_kind(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<FunctionSyntaxKind>,
    rhs: Ptr<FunctionSyntaxKind>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_handle_like(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<HandleLike>,
    rhs: Ptr<HandleLike>,
) {
    if zone_compact_set_unittest::eq(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_heap_entry_type(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<HeapEntryType>,
    rhs: Ptr<HeapEntryType>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_heap_graph_edge_type(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<HeapGraphEdgeType>,
    rhs: Ptr<HeapGraphEdgeType>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_inline_cache_state(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<InlineCacheState>,
    rhs: Ptr<InlineCacheState>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_instance_type(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<InstanceType>,
    rhs: Ptr<InstanceType>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_language_mode(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<LanguageMode>,
    rhs: Ptr<LanguageMode>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_machine_representation(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<MachineRepresentation>,
    rhs: Ptr<MachineRepresentation>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_machine_type(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<MachineType>,
    rhs: Ptr<MachineType>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_memory_reducer_id(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<MemoryReducerId>,
    rhs: Ptr<MemoryReducerId>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_parse_restriction(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<ParseRestriction>,
    rhs: Ptr<ParseRestriction>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_rounding_mode(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<RoundingMode>,
    rhs: Ptr<i32>,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_function_id(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<FunctionId>,
    rhs: Ptr<FunctionId>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_scope_info_flags(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<ScopeInfoFlags>,
    rhs: Ptr<ScopeInfoFlags>,
) {
    if lhs.to_value() == rhs.to_value() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_scope_type_i32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<ScopeType>,
    rhs: Ptr<i32>,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_scope_type_scope_type(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<ScopeType>,
    rhs: Ptr<ScopeType>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_compilation_kind(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<CompilationKind>,
    rhs: Ptr<CompilationKind>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_segment_base(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<SegmentedTableBaseSegmentBase>,
    rhs: Ptr<SegmentedTableBaseSegmentBase>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_heap_object(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TaggedHeapObject>,
    rhs: Ptr<TaggedHeapObject>,
) {
    if lhs.base.eq(rhs.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_map(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Tagged<Map>>,
    rhs: Ptr<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>,
) {
    if lhs.base.base.eq(rhs.base.base.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_object_object(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TaggedObject>,
    rhs: Ptr<TaggedObject>,
) {
    if (*lhs).eq(rhs.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_object_smi(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TaggedObject>,
    rhs: Ptr<TaggedSmi>,
) {
    if (*lhs).eq(rhs.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_weak_array_list(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>>>,
    rhs: Ptr<TaggedObject>,
) {
    if lhs.base.base.base.eq(rhs.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_smi_smi(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TaggedSmi>,
    rhs: Ptr<TaggedSmi>,
) {
    if (*lhs).eq(rhs.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_smi_number(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TaggedSmi>,
    rhs: Ptr<TaggedUnion<Number, TaggedObject>>,
) {
    if (*lhs).eq(rhs.base.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_maybe_object(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>,
    rhs: Ptr<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>,
) {
    if (*lhs).eq(rhs.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_try_abort_result(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TryAbortResult>,
    rhs: Ptr<TryAbortResult>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_variable_allocation_info(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<VariableAllocationInfo>,
    rhs: Ptr<VariableAllocationInfo>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_variable_location(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<VariableLocation>,
    rhs: Ptr<VariableLocation>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_variable_mode(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<VariableMode>,
    rhs: Ptr<VariableMode>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_addressing_mode(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<AddressingMode>,
    rhs: Ptr<AddressingMode>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_arch_opcode(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<ArchOpcode>,
    rhs: Ptr<ArchOpcode>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_displacement_mode(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<DisplacementMode>,
    rhs: Ptr<DisplacementMode>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_flags_condition(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<FlagsCondition>,
    rhs: Ptr<FlagsCondition>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_flags_mode(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<FlagsMode>,
    rhs: Ptr<FlagsMode>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_instruction_operand_kind(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<InstructionOperandKind>,
    rhs: Ptr<InstructionOperandKind>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_ir_opcode_value_u16(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<IrOpcodeValue>,
    rhs: Ptr<u16>,
) {
    if *lhs as i32 == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_ir_opcode_value_ir_opcode_value(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<IrOpcodeValue>,
    rhs: Ptr<IrOpcodeValue>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_lane_size(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<LaneSize>,
    rhs: Ptr<LaneSize>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_const_iterator(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<InputsConstIterator>,
    rhs: Ptr<InputsConstIterator>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_const_iterator_2(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<UsesConstIterator>,
    rhs: Ptr<UsesConstIterator>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_number_operation_hint(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<NumberOperationHint>,
    rhs: Ptr<NumberOperationHint>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_operator_property(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<OperatorProperty>,
    rhs: Ptr<Flags<OperatorProperty, u8>>,
) {
    if (*rhs).eq_2(*lhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_record_write_mode(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<RecordWriteMode>,
    rhs: Ptr<RecordWriteMode>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_canonical_shuffle(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<CanonicalShuffle>,
    rhs: Ptr<CanonicalShuffle>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_vector_length(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<VectorLength>,
    rhs: Ptr<VectorLength>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_write_barrier_kind(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<WriteBarrierKind>,
    rhs: Ptr<WriteBarrierKind>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_block_index(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<BlockIndex>,
    rhs: Ptr<BlockIndex>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_comparison_op_kind(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<ComparisonOpKind>,
    rhs: Ptr<ComparisonOpKind>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_constant_op_kind(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<ConstantOpKind>,
    rhs: Ptr<ConstantOpKind>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_load_op_kind(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<LoadOpKind>,
    rhs: Ptr<LoadOpKind>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_op_index(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<OpIndex>,
    rhs: Ptr<OpIndex>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_operation_change_op(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<Operation>>,
    rhs: Ptr<Ptr<ChangeOp>>,
) {
    if *lhs == (*rhs).base.base.base.p() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptr_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_operation_load_op(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<Operation>>,
    rhs: Ptr<Ptr<LoadOp>>,
) {
    if *lhs == (*rhs).base.base.p() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptr_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_register_representation(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<RegisterRepresentation>,
    rhs: Ptr<RegisterRepresentation>,
) {
    if representations::eq(lhs.base, rhs.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_snapshot_table_snapshot(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<SnapshotTableSnapshot<i32>>,
    rhs: Ptr<SnapshotTableSnapshot<i32>>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_snapshot_table_key(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>,
    rhs: Ptr<SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_bytecode(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Bytecode>,
    rhs: Ptr<Bytecode>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_operand_scale(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<OperandScale>,
    rhs: Ptr<OperandScale>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_hamt_iterator(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<HAMTIterator<i32, i32>>,
    rhs: Ptr<HAMTIterator<i32, i32>>,
) {
    if (*lhs).eq(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_kna_map_iterator(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<KnaMapIteratorI32>,
    rhs: Ptr<KnaMapConstIteratorI32KnaMap>,
) {
    if (*lhs).eq(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_line_and_column(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<LineAndColumn>,
    rhs: Ptr<LineAndColumn>,
) {
    if (*lhs).eq(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_source_position(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<SourcePosition>,
    rhs: Ptr<SourcePosition>,
) {
    if (*lhs).eq(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_call_target(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<CallTarget>,
    rhs: Ptr<CallTarget>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_canonical_type_index(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<CanonicalTypeIndex>,
    rhs: Ptr<CanonicalTypeIndex>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_generic_kind(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<GenericKind>,
    rhs: Ptr<GenericKind>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_heap_type(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<HeapType>,
    rhs: Ptr<HeapType>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_independent_heap_type(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<IndependentHeapType>,
    rhs: Ptr<ValueType>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_independent_value_type(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<IndependentValueType>,
    rhs: Ptr<ValueType>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_liftoff_reg_list(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<LiftoffRegList>,
    rhs: Ptr<LiftoffRegList>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_value_type_independent_heap_type(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<ValueType>,
    rhs: Ptr<IndependentHeapType>,
) {
    if (*rhs).eq(*lhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_value_type_value_type(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<ValueType>,
    rhs: Ptr<ValueType>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_wasm_debug_symbols_type(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<WasmDebugSymbolsType>,
    rhs: Ptr<WasmDebugSymbolsType>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_dispatch_code(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<DispatchCode>,
    rhs: Ptr<DispatchCode>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_cbor_token_tag(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<CBORTokenTag>,
    rhs: Ptr<CBORTokenTag>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_fn(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    rhs: Ptr<Option<unsafe fn(*mut Visitor, *const rt::c_void)>>,
) {
    if rt::fn_address(lhs) == rt::fn_address(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_8::<_, Option<unsafe fn(*mut Visitor, *const rt::c_void)>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

impl EqHelper {
    /// This templatized version is for the general case.
    #[inline]
    pub unsafe fn compare_str_str(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<u8>>,
        rhs: Ptr<Ptr<u8>>,
    ) {
        cmp_helper_eq_str_str(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_str_u8(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<u8>>,
        rhs: Ptr<Ptr<u8>>,
    ) {
        cmp_helper_eq_str_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_load_op(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<LoadOp>>,
        rhs: Ptr<Ptr<Operation>>,
    ) {
        cmp_helper_eq_load_op(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_foo(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<Foo>>,
        rhs: Ptr<Ptr<rt::c_void>>,
    ) {
        cmp_helper_eq_foo(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_i32(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<i32>,
        rhs: Ptr<i8>,
    ) {
        cmp_helper_eq_i32_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_i8(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<i8>,
        rhs: Ptr<i8>,
    ) {
        cmp_helper_eq_i8_i8_2(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_usize(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<optional_2<usize>>,
        rhs: Ptr<usize>,
    ) {
        cmp_helper_eq_usize_optional(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_string(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<string>,
        rhs: Ptr<string>,
    ) {
        cmp_helper_eq_string_basic_string(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_u8_ptr_str(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<u8>>,
        rhs: Ptr<Ptr<u8>>,
    ) {
        cmp_helper_eq_u8_ptr_str(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_u8_ptr_ptrrtcvoid(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<u8>>,
        rhs: Ptr<Ptr<rt::c_void>>,
    ) {
        cmp_helper_eq_u8_ptr_ptrrtcvoid(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_u8_ptr_u8(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<u8>>,
        rhs: Ptr<Ptr<u8>>,
    ) {
        cmp_helper_eq_u8_ptr_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_u8_array(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<[u8; 17]>,
        rhs: Ptr<Ptr<u8>>,
    ) {
        cmp_helper_eq_u8_array(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_i32_vector(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Vector<i32>>,
        rhs: Ptr<Vector<i32>>,
    ) {
        cmp_helper_eq_i32_vector(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_atomic_memory_order(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<AtomicMemoryOrder>,
        rhs: Ptr<AtomicMemoryOrder>,
    ) {
        cmp_helper_eq_atomic_memory_order(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_dwarf_encoding_specifiers(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<DwarfEncodingSpecifiers>,
        rhs: Ptr<u8>,
    ) {
        cmp_helper_eq_dwarf_encoding_specifiers(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_handle_like(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<HandleLike>,
        rhs: Ptr<HandleLike>,
    ) {
        cmp_helper_eq_handle_like(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_instance_type(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<InstanceType>,
        rhs: Ptr<InstanceType>,
    ) {
        cmp_helper_eq_instance_type(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_operation_change_op(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<Operation>>,
        rhs: Ptr<Ptr<ChangeOp>>,
    ) {
        cmp_helper_eq_operation_change_op(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_operation_load_op(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<Operation>>,
        rhs: Ptr<Ptr<LoadOp>>,
    ) {
        cmp_helper_eq_operation_load_op(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_operand_scale(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<OperandScale>,
        rhs: Ptr<OperandScale>,
    ) {
        cmp_helper_eq_operand_scale(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_generic_kind(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<GenericKind>,
        rhs: Ptr<GenericKind>,
    ) {
        cmp_helper_eq_generic_kind(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_dispatch_code(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<DispatchCode>,
        rhs: Ptr<DispatchCode>,
    ) {
        cmp_helper_eq_dispatch_code(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_fn(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        rhs: Ptr<Option<unsafe fn(*mut Visitor, *const rt::c_void)>>,
    ) {
        cmp_helper_eq_fn(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_ptrrtcvoid_u8_const(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        p3: Ptr<rt::c_void>,
        rhs: Ptr<u8>,
    ) {
        // We already know that 'lhs' is a null pointer.
        cmp_helper_eq_str_str(ret, lhs_expression, rhs_expression, Ptr::to(&mut Ptr::null()), rhs.p());
    }

    #[inline]
    pub unsafe fn compare_ptrrtcvoid_u8(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        p3: Ptr<rt::c_void>,
        rhs: Ptr<u8>,
    ) {
        // We already know that 'lhs' is a null pointer.
        cmp_helper_eq_u8_ptr_u8(ret, lhs_expression, rhs_expression, Ptr::to(&mut Ptr::null()), rhs.p());
    }

    #[inline]
    pub unsafe fn compare_ptrrtcvoid_fn(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        p3: Ptr<rt::c_void>,
        rhs: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        // We already know that 'lhs' is a null pointer.
        gtest::cmp_helper_eq_fn(ret, lhs_expression, rhs_expression, Ptr::to(&mut None), rhs.p());
    }

    #[inline]
    pub unsafe fn compare_ptrrtcvoid_void(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        p3: Ptr<rt::c_void>,
        rhs: Ptr<rt::c_void>,
    ) {
        // We already know that 'lhs' is a null pointer.
        cmp_helper_eq_void_void(ret, lhs_expression, rhs_expression, Ptr::to(&mut Ptr::null()), rhs.p());
    }
}

/// Separate the error generating code from the code path to reduce the stack
/// frame size of CmpHelperOP. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_OP in a tight loop.
pub unsafe fn cmp_helper_op_failure_string(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<[i8; 15]>,
    val2: Ptr<string>,
    op: Ptr<i8>,
) {
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b") \0")))
            .shl_2(op.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b" (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 12]>(Ptr::new(rt::literal(b"), actual: \0")))
            .shl::<string>({
                format_for_comparison_failure_message_array::<_, _, _, FormatForComparisonStr>(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_string(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

pub unsafe fn cmp_helper_op_failure_compactable_g_ced(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<CompactableGCed>>,
    val2: Ptr<BasicMemberCompactableGCed>,
    op: Ptr<i8>,
) {
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b") \0")))
            .shl_2(op.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b" (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 12]>(Ptr::new(rt::literal(b"), actual: \0")))
            .shl::<string>({
                format_for_comparison_failure_message_ptr(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_3::<_, _, UniversalPrinter>(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

pub unsafe fn cmp_helper_op_failure_void(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<GCed>>,
    val2: Ptr<Ptr<rt::c_void>>,
    op: Ptr<i8>,
) {
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b") \0")))
            .shl_2(op.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b" (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 12]>(Ptr::new(rt::literal(b"), actual: \0")))
            .shl::<string>({
                format_for_comparison_failure_message_ptr(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message::<_, _, FormatForComparison, UniversalPrinter>(
                    t_3.p(),
                    val2,
                    val1,
                );
                t_3.live()
            }),
    );
}

pub unsafe fn cmp_helper_op_failure_i8_ptr(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<i8>>,
    op: Ptr<i8>,
) {
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b") \0")))
            .shl_2(op.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b" (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 12]>(Ptr::new(rt::literal(b"), actual: \0")))
            .shl::<string>({
                format_for_comparison_failure_message_ptrrtcvoid(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message::<_, _, FormatForComparisonPtrI8<Ptr<rt::c_void>>, _>(
                    t_3.p(),
                    *val2,
                    val1,
                );
                t_3.live()
            }),
    );
}

pub unsafe fn cmp_helper_op_failure_large_sampled_object(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<BasicPersistent<LargeSampledObject, StrongPersistentPolicy>>,
    op: Ptr<i8>,
) {
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b") \0")))
            .shl_2(op.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b" (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 12]>(Ptr::new(rt::literal(b"), actual: \0")))
            .shl::<string>({
                format_for_comparison_failure_message_ptrrtcvoid(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_3::<_, _, UniversalPrinter>(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

pub unsafe fn cmp_helper_op_failure_wasm_module(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<shared_ptr<WasmModule>>,
    op: Ptr<i8>,
) {
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b") \0")))
            .shl_2(op.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b" (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 12]>(Ptr::new(rt::literal(b"), actual: \0")))
            .shl::<string>({
                format_for_comparison_failure_message_ptrrtcvoid(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_wasm_module(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

pub unsafe fn cmp_helper_op_failure_u8_ptrrtcvoid(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<u8>>,
    op: Ptr<i8>,
) {
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b") \0")))
            .shl_2(op.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b" (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 12]>(Ptr::new(rt::literal(b"), actual: \0")))
            .shl::<string>({
                format_for_comparison_failure_message_ptrrtcvoid(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_u8_ptr(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

pub unsafe fn cmp_helper_op_failure_i8_array(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<string>,
    val2: Ptr<[i8; 3]>,
    op: Ptr<i8>,
) {
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b") \0")))
            .shl_2(op.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b" (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 12]>(Ptr::new(rt::literal(b"), actual: \0")))
            .shl::<string>({
                format_for_comparison_failure_message_string(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_array::<_, _, _, FormatForComparisonStr>(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

pub unsafe fn cmp_helper_op_failure_u8_u8(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<u8>>,
    val2: Ptr<Ptr<u8>>,
    op: Ptr<i8>,
) {
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b") \0")))
            .shl_2(op.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b" (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 12]>(Ptr::new(rt::literal(b"), actual: \0")))
            .shl::<string>({
                format_for_comparison_failure_message_u8_ptr(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_u8_ptr(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

pub unsafe fn cmp_helper_op_failure_i32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u8>,
    val2: Ptr<i32>,
    op: Ptr<i8>,
) {
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b") \0")))
            .shl_2(op.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b" (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 12]>(Ptr::new(rt::literal(b"), actual: \0")))
            .shl::<string>({
                format_for_comparison_failure_message_u8(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_2(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

pub unsafe fn cmp_helper_op_failure_f64(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<usize>,
    val2: Ptr<f64>,
    op: Ptr<i8>,
) {
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl::<[i8; 12]>(Ptr::new(rt::literal(b"Expected: (\0")))
            .shl_2(expr1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b") \0")))
            .shl_2(op.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b" (\0")))
            .shl_2(expr2.p())
            .shl::<[i8; 12]>(Ptr::new(rt::literal(b"), actual: \0")))
            .shl::<string>({
                format_for_comparison_failure_message_2(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message::<_, _, FormatForComparison, UniversalPrinter>(
                    t_3.p(),
                    val2,
                    val1,
                );
                t_3.live()
            }),
    );
}

// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

/// Implements the helper function for {ASSERT|EXPECT}_NE
pub unsafe fn cmp_helper_ne_bool(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<bool>,
    val2: Ptr<bool>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_string(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<[i8; 15]>,
    val2: Ptr<string>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_str(val2, val1.cast()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_string(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_compactable_g_ced_2(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<CompactableGCed>>,
    val2: Ptr<BasicMemberCompactableGCed>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if ne_compactable_g_ced(*val1, val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_compactable_g_ced(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_void(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<GCed>>,
    val2: Ptr<Ptr<rt::c_void>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).cast() != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_void(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_age_table_age(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<AgeTableAge>,
    val2: Ptr<AgeTableAge>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_i32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<i32>,
    val2: Ptr<i32>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_isize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<isize>,
    val2: Ptr<isize>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_memory_range(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<__wrap_iter<Ptr<MemoryRange>>>,
    val2: Ptr<__wrap_iter<Ptr<MemoryRange>>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_wrap_iter(*val1, *val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_job_state(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<AtomicJobState>,
    val2: Ptr<JobState>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if AtomicBaseFalse::<JobState, __cxx_atomic_base_impl<JobState>>::to_value(&*val1) != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_i8_ptr(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<i8>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_i8_ptr(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_large_sampled_object(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<BasicPersistent<LargeSampledObject, StrongPersistentPolicy>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !val2.to_ptr().is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_large_sampled_object(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_wasm_module(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<shared_ptr<WasmModule>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_value_ptrrtcvoid(*val2, Ptr::null()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_wasm_module(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_i32_unique_ptr(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<unique_ptr<i32, default_delete<i32>>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_unique_ptr(*val2, Ptr::null()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptrrtcvoid_unique_ptr(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_u8_ptrrtcvoid(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<u8>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_u8_ptrrtcvoid(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_stack_slot(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<StackSlot>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !platform::eq(*val2, Ptr::null()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptrrtcvoid(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_fn(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Option<unsafe fn(*mut rt::c_void)>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val2).is_some() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptrrtcvoid(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_void_ptrrtcvoid(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<rt::c_void>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptrrtcvoid(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_i8_array(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<string>,
    val2: Ptr<[i8; 3]>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_str(val1, val2.cast()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_i8_array(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_ptrrtcvoid(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<unique_ptr<PropertyIterator, default_delete<PropertyIterator>>>,
    val2: Ptr<Ptr<rt::c_void>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_unique_ptr(*val1, Ptr::null()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_unique_ptr(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_u8_u8(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<u8>>,
    val2: Ptr<Ptr<u8>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_u8_u8(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_u32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u32>,
    val2: Ptr<u32>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_usize_u32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u32>,
    val2: Ptr<usize>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 as usize != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_u32_2(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u32>,
    val2: Ptr<u32>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != rt::load_volatile(val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_5(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_u32_3(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<usize>,
    val2: Ptr<u32>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 as usize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_usize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<usize>,
    val2: Ptr<usize>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_usize_usize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<usize>,
    val2: Ptr<usize>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != rt::load_volatile(val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_5(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_u16(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u16>,
    val2: Ptr<u16>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_object(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<TracedReference<Object>>,
    val2: Ptr<Local<Object>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if ne(val1.base.base, val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_flags1(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Flags1>,
    val2: Ptr<Flags1>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).ne(*val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_time_delta(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<TimeDelta>,
    val2: Ptr<TimeDelta>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val1).eq(*val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_i32_unique_array(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<UniqueArray<i32>>,
    val2: Ptr<UniqueArray<i32>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !unique_array::eq(val1, val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_segment_base(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<SegmentedTableBaseSegmentBase>,
    val2: Ptr<SegmentedTableBaseSegmentBase>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).ne(*val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_heap_object(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<TaggedHeapObject>,
    val2: Ptr<TaggedHeapObject>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if val1.base.ne(val2.base) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_map(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Tagged<Map>>,
    val2: Ptr<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if val1.base.base.ne(val2.base.base.base) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_addressing_mode(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<AddressingMode>,
    val2: Ptr<AddressingMode>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_deoptimize_parameters(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<DeoptimizeParameters>,
    val2: Ptr<DeoptimizeParameters>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if common_operator::ne(*val1, *val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_frame_state_info(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<FrameStateInfo>,
    val2: Ptr<FrameStateInfo>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if frame_states::ne(val1, val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_instruction_operand_kind(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<InstructionOperandKind>,
    val2: Ptr<InstructionOperandKind>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_wasm_type_check_config(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<WasmTypeCheckConfig>,
    val2: Ptr<WasmTypeCheckConfig>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !wasm_compiler_definitions::eq(*val1, *val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_block_index(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<BlockIndex>,
    val2: Ptr<BlockIndex>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).ne(*val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_const_iterator(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<KnaMapIteratorI32>,
    val2: Ptr<KnaMapConstIteratorI32KnaMap>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).ne(val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_compactable_g_ced(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<unified_heap_snapshot_unittest::CompactableGCed>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != (*val2).cast() {
        assertion_success(ret);
    } else {
        gtest::cmp_helper_op_failure_void(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_void_void(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<rt::c_void>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_LE
pub unsafe fn cmp_helper_le_f64(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<f64>,
    val2: Ptr<f64>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

pub unsafe fn cmp_helper_le_i32_i32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<i32>,
    val2: Ptr<i32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

pub unsafe fn cmp_helper_le_i32_isize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<i32>,
    val2: Ptr<isize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 as isize <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

pub unsafe fn cmp_helper_le_u8(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u8>,
    val2: Ptr<i32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 as i32 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_i32(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

pub unsafe fn cmp_helper_le_u32_u32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u32>,
    val2: Ptr<u32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

pub unsafe fn cmp_helper_le_u32_usize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u32>,
    val2: Ptr<usize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 as usize <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

pub unsafe fn cmp_helper_le_usize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<usize>,
    val2: Ptr<usize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

pub unsafe fn cmp_helper_le_u16_usize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u16>,
    val2: Ptr<usize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 as usize <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

pub unsafe fn cmp_helper_le_u16_u16(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u16>,
    val2: Ptr<u16>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

pub unsafe fn cmp_helper_le_time_delta(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<TimeDelta>,
    val2: Ptr<TimeDelta>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if le_2(val1.cmp(*val2), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

pub unsafe fn cmp_helper_le_instance_type(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<InstanceType>,
    val2: Ptr<InstanceType>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

pub unsafe fn cmp_helper_le_void(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<StackSlot>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if le_cmp_unspecified_param(CmpUnspecifiedParam { _empty: 0 }, cmp(*val2, *val1)) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_LT
pub unsafe fn cmp_helper_lt_void(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<rt::c_void>>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_stack_slot(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<StackSlot>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < val2.to_void_ptr() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_gc_info(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<[GCInfo; 0]>,
    val2: Ptr<[GCInfo; 0]>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if val1.cast::<GCInfo>() < val2.cast() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_f64(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<f64>,
    val2: Ptr<f64>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_i32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<i32>,
    val2: Ptr<i32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_isize_i32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<i32>,
    val2: Ptr<isize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (*val1 as isize) < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_isize_isize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<isize>,
    val2: Ptr<isize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_isize_u32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u32>,
    val2: Ptr<isize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (*val1 as isize) < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_u32_u32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u32>,
    val2: Ptr<u32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_usize_u32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u32>,
    val2: Ptr<usize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (*val1 as usize) < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_u32_usize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<usize>,
    val2: Ptr<u32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 as usize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_usize_usize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<usize>,
    val2: Ptr<usize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_time_delta(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<TimeDelta>,
    val2: Ptr<TimeDelta>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if lt_strong_ordering_2(val1.cmp(*val2), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

pub unsafe fn cmp_helper_lt_segment_base(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<SegmentedTableBaseSegmentBase>,
    val2: Ptr<SegmentedTableBaseSegmentBase>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (*val1).lt(*val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"<".p());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_GE
pub unsafe fn cmp_helper_ge_f64(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<f64>,
    val2: Ptr<f64>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c">=".p());
    }
}

pub unsafe fn cmp_helper_ge_i32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<i32>,
    val2: Ptr<i32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">=".p());
    }
}

pub unsafe fn cmp_helper_ge_isize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<isize>,
    val2: Ptr<i32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 as isize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">=".p());
    }
}

pub unsafe fn cmp_helper_ge_u8(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u8>,
    val2: Ptr<i32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 as i32 >= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_i32(ret, expr1, expr2, val1, val2, c">=".p());
    }
}

pub unsafe fn cmp_helper_ge_u32_u32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u32>,
    val2: Ptr<u32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">=".p());
    }
}

pub unsafe fn cmp_helper_ge_u32_usize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u32>,
    val2: Ptr<usize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 as usize >= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">=".p());
    }
}

pub unsafe fn cmp_helper_ge_usize_u32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<usize>,
    val2: Ptr<u32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 as usize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">=".p());
    }
}

pub unsafe fn cmp_helper_ge_usize_usize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<usize>,
    val2: Ptr<usize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">=".p());
    }
}

pub unsafe fn cmp_helper_ge_time_delta(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<TimeDelta>,
    val2: Ptr<TimeDelta>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if ge(val1.cmp(*val2), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c">=".p());
    }
}

pub unsafe fn cmp_helper_ge_time_ticks(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<TimeTicks>,
    val2: Ptr<TimeTicks>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if ge(val1.cmp(val2.base), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c">=".p());
    }
}

pub unsafe fn cmp_helper_ge_void(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<StackSlot>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if ge_cmp_unspecified_param(CmpUnspecifiedParam { _empty: 0 }, cmp(*val2, *val1)) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c">=".p());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_GT
pub unsafe fn cmp_helper_gt_stack_slot(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<StackSlot>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > val2.to_void_ptr() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_f64(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<f64>,
    val2: Ptr<f64>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_i32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<i32>,
    val2: Ptr<i32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_isize_i32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<isize>,
    val2: Ptr<i32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 as isize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_isize_isize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<isize>,
    val2: Ptr<isize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_u32_2(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u32>,
    val2: Ptr<u32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_usize_f64(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<usize>,
    val2: Ptr<f64>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 as f64 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_f64(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_usize_u32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<usize>,
    val2: Ptr<u32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 as usize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_usize_usize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<usize>,
    val2: Ptr<usize>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_u32(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u16>,
    val2: Ptr<u32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 as u32 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_u16(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<u16>,
    val2: Ptr<u16>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_gc_epoch(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<GCEpoch>,
    val2: Ptr<GCEpoch>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if gt_strong_ordering_2(strong_alias::cmp(*val1, *val2), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_thread_ticks(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<ThreadTicks>,
    val2: Ptr<ThreadTicks>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if gt_strong_ordering_2(val1.cmp(val2.base), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_time(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Time>,
    val2: Ptr<Time>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if gt_strong_ordering_2(val1.cmp(val2.base), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4(ret, expr1, expr2, val1, val2, c">".p());
    }
}

pub unsafe fn cmp_helper_gt_time_delta(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<TimeDelta>,
    val2: Ptr<TimeDelta>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if gt_strong_ordering_2(val1.cmp(*val2), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c">".p());
    }
}

impl WithParamInterface<i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_I32_VTABLE)), _of: PhantomData }
    }

    /// The current parameter value. Is also available in the test fixture's
    /// constructor.
    #[inline]
    pub unsafe fn get_param() -> Ptr<i32> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_I32.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_I32.p()
    }

    /// Sets parameter value. The caller is responsible for making sure the value
    /// remains alive and unchanged throughout the current test.
    #[inline]
    pub unsafe fn set_param(parameter: Ptr<i32>) { *WITH_PARAM_INTERFACE_PARAMETER_I32.p().m() = parameter; }
}

impl WithParamInterface<path> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_PATH_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<path> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_PATH.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_PATH.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<path>) { *WITH_PARAM_INTERFACE_PARAMETER_PATH.p().m() = parameter; }
}

impl WithParamInterface<TupleBoolBool> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_BOOL_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<TupleBoolBool> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_BOOL.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_BOOL.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<TupleBoolBool>) { *WITH_PARAM_INTERFACE_PARAMETER_BOOL.p().m() = parameter; }
}

impl WithParamInterface<TupleI32TestCaseData> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_I32_TUPLE_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<TupleI32TestCaseData> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_I32_TUPLE.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_I32_TUPLE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<TupleI32TestCaseData>) {
        *WITH_PARAM_INTERFACE_PARAMETER_I32_TUPLE.p().m() = parameter;
    }
}

impl WithParamInterface<TupleMachineRepresentationMachineRepresentation> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_MACHINE_REPRESENTATION_MACHINE_REPRESENTATION_VTABLE)),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<TupleMachineRepresentationMachineRepresentation> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<TupleMachineRepresentationMachineRepresentation>) {
        *WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION.p().m() = parameter;
    }
}

impl WithParamInterface<TupleMachineRepresentationMachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_MACHINE_REPRESENTATION_MACHINE_TYPE_VTABLE)),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<TupleMachineRepresentationMachineType> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION_2.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION_2.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<TupleMachineRepresentationMachineType>) {
        *WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION_2.p().m() = parameter;
    }
}

impl WithParamInterface<TupleParameterType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_PARAMETER_TYPE_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<TupleParameterType> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_PARAMETER_TYPE.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_PARAMETER_TYPE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<TupleParameterType>) {
        *WITH_PARAM_INTERFACE_PARAMETER_PARAMETER_TYPE.p().m() = parameter;
    }
}

impl WithParamInterface<tuple<ValueType, bool, SharedFlag>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_VALUE_TYPE_BOOL_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<tuple<ValueType, bool, SharedFlag>> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<tuple<ValueType, bool, SharedFlag>>) {
        *WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE.p().m() = parameter;
    }
}

impl WithParamInterface<TupleValueTypeSharedFlagSharedFlagTag> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_VALUE_TYPE_SHARED_FLAG_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<TupleValueTypeSharedFlagSharedFlagTag> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE_2.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE_2.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<TupleValueTypeSharedFlagSharedFlagTag>) {
        *WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE_2.p().m() = parameter;
    }
}

impl WithParamInterface<FlagAndName> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_FLAG_AND_NAME_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<FlagAndName> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_FLAG_AND_NAME.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_FLAG_AND_NAME.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<FlagAndName>) {
        *WITH_PARAM_INTERFACE_PARAMETER_FLAG_AND_NAME.p().m() = parameter;
    }
}

impl WithParamInterface<MachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_MACHINE_TYPE_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<MachineType> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_MACHINE_TYPE.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_MACHINE_TYPE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<MachineType>) {
        *WITH_PARAM_INTERFACE_PARAMETER_MACHINE_TYPE.p().m() = parameter;
    }
}

impl WithParamInterface<MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_MICROTASK_QUEUE_TEST_CONFIG_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<MicrotaskQueueTestConfig> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_MICROTASK_QUEUE_TEST_CONFIG.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_MICROTASK_QUEUE_TEST_CONFIG.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<MicrotaskQueueTestConfig>) {
        *WITH_PARAM_INTERFACE_PARAMETER_MICROTASK_QUEUE_TEST_CONFIG.p().m() = parameter;
    }
}

impl WithParamInterface<FunctionId> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_FUNCTION_ID_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<FunctionId> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_FUNCTION_ID.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_FUNCTION_ID.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<FunctionId>) {
        *WITH_PARAM_INTERFACE_PARAMETER_FUNCTION_ID.p().m() = parameter;
    }
}

impl WithParamInterface<ElementAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_ELEMENT_ACCESS_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<ElementAccess> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_ELEMENT_ACCESS.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_ELEMENT_ACCESS.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<ElementAccess>) {
        *WITH_PARAM_INTERFACE_PARAMETER_ELEMENT_ACCESS.p().m() = parameter;
    }
}

impl WithParamInterface<SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_SHARED_OPERATOR_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<SharedOperator> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<SharedOperator>) {
        *WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR.p().m() = parameter;
    }
}

impl WithParamInterface<js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_SHARED_OPERATOR_2_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<js_operator_unittest::SharedOperator> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR_2.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR_2.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<js_operator_unittest::SharedOperator>) {
        *WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR_2.p().m() = parameter;
    }
}

impl WithParamInterface<PureOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_PURE_OPERATOR_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<PureOperator> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_PURE_OPERATOR.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_PURE_OPERATOR.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<PureOperator>) {
        *WITH_PARAM_INTERFACE_PARAMETER_PURE_OPERATOR.p().m() = parameter;
    }
}

impl WithParamInterface<BinaryOperation> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_BINARY_OPERATION_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<BinaryOperation> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_BINARY_OPERATION.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_BINARY_OPERATION.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<BinaryOperation>) {
        *WITH_PARAM_INTERFACE_PARAMETER_BINARY_OPERATION.p().m() = parameter;
    }
}

impl WithParamInterface<LoadWithToInt64Extension> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_LOAD_WITH_TO_INT64_EXTENSION_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<LoadWithToInt64Extension> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_LOAD_WITH_TO_INT64_EXTENSION.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_LOAD_WITH_TO_INT64_EXTENSION.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<LoadWithToInt64Extension>) {
        *WITH_PARAM_INTERFACE_PARAMETER_LOAD_WITH_TO_INT64_EXTENSION.p().m() = parameter;
    }
}

impl WithParamInterface<MachInst2> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_MACH_INST2_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<MachInst2> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_MACH_INST2.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_MACH_INST2.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<MachInst2>) {
        *WITH_PARAM_INTERFACE_PARAMETER_MACH_INST2.p().m() = parameter;
    }
}

impl WithParamInterface<MemoryAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_MEMORY_ACCESS_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<MemoryAccess> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_MEMORY_ACCESS.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_MEMORY_ACCESS.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<MemoryAccess>) {
        *WITH_PARAM_INTERFACE_PARAMETER_MEMORY_ACCESS.p().m() = parameter;
    }
}

impl WithParamInterface<AddOrSub128> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_ADD_OR_SUB128_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<AddOrSub128> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_ADD_OR_SUB128.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_ADD_OR_SUB128.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<AddOrSub128>) {
        *WITH_PARAM_INTERFACE_PARAMETER_ADD_OR_SUB128.p().m() = parameter;
    }
}

impl WithParamInterface<ArchShuffle> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_ARCH_SHUFFLE_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<ArchShuffle> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_ARCH_SHUFFLE.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_ARCH_SHUFFLE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<ArchShuffle>) {
        *WITH_PARAM_INTERFACE_PARAMETER_ARCH_SHUFFLE.p().m() = parameter;
    }
}

impl WithParamInterface<BoundedLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_BOUNDED_LOOP_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<BoundedLoop> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_LOOP.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_LOOP.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<BoundedLoop>) {
        *WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_LOOP.p().m() = parameter;
    }
}

impl WithParamInterface<BoundedPartialLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_BOUNDED_PARTIAL_LOOP_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<BoundedPartialLoop> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_PARTIAL_LOOP.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_PARTIAL_LOOP.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<BoundedPartialLoop>) {
        *WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_PARTIAL_LOOP.p().m() = parameter;
    }
}

impl WithParamInterface<OverflowBinopOp> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_OVERFLOW_BINOP_OP_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<OverflowBinopOp> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_OVERFLOW_BINOP_OP.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_OVERFLOW_BINOP_OP.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<OverflowBinopOp>) {
        *WITH_PARAM_INTERFACE_PARAMETER_OVERFLOW_BINOP_OP.p().m() = parameter;
    }
}

impl WithParamInterface<ShuffleWithZeroInput> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_SHUFFLE_WITH_ZERO_INPUT_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<ShuffleWithZeroInput> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_SHUFFLE_WITH_ZERO_INPUT.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_SHUFFLE_WITH_ZERO_INPUT.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<ShuffleWithZeroInput>) {
        *WITH_PARAM_INTERFACE_PARAMETER_SHUFFLE_WITH_ZERO_INPUT.p().m() = parameter;
    }
}

impl WithParamInterface<SwizzleConstants> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_SWIZZLE_CONSTANTS_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<SwizzleConstants> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_SWIZZLE_CONSTANTS.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_SWIZZLE_CONSTANTS.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<SwizzleConstants>) {
        *WITH_PARAM_INTERFACE_PARAMETER_SWIZZLE_CONSTANTS.p().m() = parameter;
    }
}

impl WithParamInterface<AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_ADDRESS_TYPE_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<AddressType> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_ADDRESS_TYPE.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_ADDRESS_TYPE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<AddressType>) {
        *WITH_PARAM_INTERFACE_PARAMETER_ADDRESS_TYPE.p().m() = parameter;
    }
}

impl WithParamInterface<CompileType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_COMPILE_TYPE_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<CompileType> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_COMPILE_TYPE.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_COMPILE_TYPE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<CompileType>) {
        *WITH_PARAM_INTERFACE_PARAMETER_COMPILE_TYPE.p().m() = parameter;
    }
}

impl WithParamInterface<TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(WITH_PARAM_INTERFACE_TRAP_HANDLER_STYLE_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn get_param() -> Ptr<TrapHandlerStyle> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_TRAP_HANDLER_STYLE.p()).is_null()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".p(),
                    1711
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition parameter_ != nullptr failed. ".p()),
                    c"GetParam() can only be called inside a value-parameterized test ".p(),
                ),
                c"-- did you intend to write TEST_P instead of TEST_F?".p(),
            );
        }
        *WITH_PARAM_INTERFACE_PARAMETER_TRAP_HANDLER_STYLE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: Ptr<TrapHandlerStyle>) {
        *WITH_PARAM_INTERFACE_PARAMETER_TRAP_HANDLER_STYLE.p().m() = parameter;
    }
}

// The pure interface class that all value-parameterized tests inherit from.
// A value-parameterized class must inherit from both ::testing::Test and
// ::testing::WithParamInterface. In most cases that just means inheriting
// from ::testing::TestWithParam, but more complicated test hierarchies
// may need to inherit from Test and WithParamInterface at different levels.
//
// This interface has support for accessing the test parameter value via
// the GetParam() method.
//
// Use it with one of the parameter generator defining functions, like Range(),
// Values(), ValuesIn(), bool(), Combine(), and ConvertGenerator<T>().
//
// class FooTest : public ::testing::TestWithParam<int> {
//  protected:
//   FooTest() {
//     // Can use GetParam() here.
//   }
//   ~FooTest() override {
//     // Can use GetParam() here.
//   }
//   void set_up() override {
//     // Can use GetParam() here.
//   }
//   void tear_down override {
//     // Can use GetParam() here.
//   }
// };
// TEST_P(FooTest, DoesBar) {
//   // Can use GetParam() method here.
//   Foo foo;
//   ASSERT_TRUE(foo.DoesBar(GetParam()));
// }
// INSTANTIATE_TEST_SUITE_P(OneToTenRange, FooTest, ::testing::Range(1, 10));

pub static WITH_PARAM_INTERFACE_I32_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_PATH_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<path>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<path> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_BOOL_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<TupleBoolBool>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleBoolBool> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_I32_TUPLE_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<TupleI32TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<TupleI32TestCaseData> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_MACHINE_REPRESENTATION_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineRepresentation> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_MACHINE_REPRESENTATION_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_PARAMETER_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<TupleParameterType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<TupleParameterType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_VALUE_TYPE_BOOL_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<tuple<ValueType, bool, SharedFlag>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<tuple<ValueType, bool, SharedFlag>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_VALUE_TYPE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<TupleValueTypeSharedFlagSharedFlagTag>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<TupleValueTypeSharedFlagSharedFlagTag> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_FLAG_AND_NAME_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<FlagAndName>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<FlagAndName> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_MACHINE_TYPE_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MachineType> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_MICROTASK_QUEUE_TEST_CONFIG_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_FUNCTION_ID_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<FunctionId>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<FunctionId> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_ELEMENT_ACCESS_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<ElementAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<ElementAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_SHARED_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_SHARED_OPERATOR_2_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<js_operator_unittest::SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<js_operator_unittest::SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_PURE_OPERATOR_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<PureOperator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<PureOperator> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_BINARY_OPERATION_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<BinaryOperation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<BinaryOperation> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_LOAD_WITH_TO_INT64_EXTENSION_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<LoadWithToInt64Extension>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<LoadWithToInt64Extension> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_MACH_INST2_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<MachInst2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MachInst2> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_MEMORY_ACCESS_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<MemoryAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MemoryAccess> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_ADD_OR_SUB128_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<AddOrSub128>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<AddOrSub128> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_ARCH_SHUFFLE_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<ArchShuffle>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<ArchShuffle> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_BOUNDED_LOOP_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<BoundedLoop>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedLoop> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_BOUNDED_PARTIAL_LOOP_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<BoundedPartialLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<BoundedPartialLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_OVERFLOW_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<OverflowBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<OverflowBinopOp> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_SHUFFLE_WITH_ZERO_INPUT_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<ShuffleWithZeroInput>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<ShuffleWithZeroInput> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_SWIZZLE_CONSTANTS_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<SwizzleConstants>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<SwizzleConstants> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_ADDRESS_TYPE_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<AddressType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<AddressType> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_COMPILE_TYPE_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<CompileType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_TRAP_HANDLER_STYLE_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<TrapHandlerStyle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithParamInterfaceVtable::<TrapHandlerStyle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_PARAMETER_I32: rt::Global<Ptr<i32>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_PATH: rt::Global<Ptr<path>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_BOOL: rt::Global<Ptr<TupleBoolBool>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_I32_TUPLE: rt::Global<Ptr<TupleI32TestCaseData>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION: rt::Global<
    Ptr<TupleMachineRepresentationMachineRepresentation>,
> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION_2: rt::Global<
    Ptr<TupleMachineRepresentationMachineType>,
> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_PARAMETER_TYPE: rt::Global<Ptr<TupleParameterType>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE: rt::Global<Ptr<tuple<ValueType, bool, SharedFlag>>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE_2: rt::Global<Ptr<TupleValueTypeSharedFlagSharedFlagTag>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_FLAG_AND_NAME: rt::Global<Ptr<FlagAndName>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_MACHINE_TYPE: rt::Global<Ptr<MachineType>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_MICROTASK_QUEUE_TEST_CONFIG: rt::Global<Ptr<MicrotaskQueueTestConfig>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_FUNCTION_ID: rt::Global<Ptr<FunctionId>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_ELEMENT_ACCESS: rt::Global<Ptr<ElementAccess>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR: rt::Global<Ptr<SharedOperator>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR_2: rt::Global<Ptr<js_operator_unittest::SharedOperator>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_PURE_OPERATOR: rt::Global<Ptr<PureOperator>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_BINARY_OPERATION: rt::Global<Ptr<BinaryOperation>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_LOAD_WITH_TO_INT64_EXTENSION: rt::Global<Ptr<LoadWithToInt64Extension>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_MACH_INST2: rt::Global<Ptr<MachInst2>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_MEMORY_ACCESS: rt::Global<Ptr<MemoryAccess>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_ADD_OR_SUB128: rt::Global<Ptr<AddOrSub128>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_ARCH_SHUFFLE: rt::Global<Ptr<ArchShuffle>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_LOOP: rt::Global<Ptr<BoundedLoop>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_PARTIAL_LOOP: rt::Global<Ptr<BoundedPartialLoop>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_OVERFLOW_BINOP_OP: rt::Global<Ptr<OverflowBinopOp>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_SHUFFLE_WITH_ZERO_INPUT: rt::Global<Ptr<ShuffleWithZeroInput>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_SWIZZLE_CONSTANTS: rt::Global<Ptr<SwizzleConstants>> =
    rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_ADDRESS_TYPE: rt::Global<Ptr<AddressType>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_COMPILE_TYPE: rt::Global<Ptr<CompileType>> = rt::Global::new(Ptr::null());

pub static WITH_PARAM_INTERFACE_PARAMETER_TRAP_HANDLER_STYLE: rt::Global<Ptr<TrapHandlerStyle>> =
    rt::Global::new(Ptr::null());

impl TestWithParam<i32> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().base_with_param_interface = WithParamInterface::<i32>::new();
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_PARAM_I32_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(TEST_WITH_PARAM_I32_VTABLE, 1));
    }
}

impl TestWithParam<tuple<ValueType, bool, SharedFlag>> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().base_with_param_interface = WithParamInterface::<tuple<ValueType, bool, SharedFlag>>::new();
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_PARAM_VALUE_TYPE_BOOL_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(TEST_WITH_PARAM_VALUE_TYPE_BOOL_VTABLE, 1));
    }
}

impl TestWithParam<TupleValueTypeSharedFlagSharedFlagTag> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().base_with_param_interface = WithParamInterface::<TupleValueTypeSharedFlagSharedFlagTag>::new();
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_PARAM_VALUE_TYPE_SHARED_FLAG_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TEST_WITH_PARAM_VALUE_TYPE_SHARED_FLAG_VTABLE, 1));
    }
}

impl TestWithParam<FlagAndName> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().base_with_param_interface = WithParamInterface::<FlagAndName>::new();
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_PARAM_FLAG_AND_NAME_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(TEST_WITH_PARAM_FLAG_AND_NAME_VTABLE, 1));
    }
}

impl TestWithParam<AddressType> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().base_with_param_interface = WithParamInterface::<AddressType>::new();
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_PARAM_ADDRESS_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(TEST_WITH_PARAM_ADDRESS_TYPE_VTABLE, 1));
    }
}

impl TestWithParam<CompileType> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().base_with_param_interface = WithParamInterface::<CompileType>::new();
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_PARAM_COMPILE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(TEST_WITH_PARAM_COMPILE_TYPE_VTABLE, 1));
    }
}

// Most value-parameterized classes can ignore the existence of
// WithParamInterface, and can just inherit from ::testing::TestWithParam.

pub static TEST_WITH_PARAM_I32_VTABLE: rt::Const<(
    rt::VTable<TestWithParamVtable<i32>>,
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestWithParamVtable::<i32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestWithParam<i32>, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TestWithParam<i32>, base_with_param_interface))
                    .cast::<TestWithParam<i32>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TestWithParam<i32>, base_with_param_interface))
                    .cast::<TestWithParam<i32>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TestWithParam<i32>, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static TEST_WITH_PARAM_VALUE_TYPE_BOOL_VTABLE: rt::Const<(
    rt::VTable<TestWithParamVtable<tuple<ValueType, bool, SharedFlag>>>,
    rt::VTable<WithParamInterfaceVtable<tuple<ValueType, bool, SharedFlag>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestWithParamVtable::<tuple<ValueType, bool, SharedFlag>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestWithParam<tuple<ValueType, bool, SharedFlag>>, base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<tuple<ValueType, bool, SharedFlag>> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TestWithParam<tuple<ValueType, bool, SharedFlag>>, base_with_param_interface))
                    .cast::<TestWithParam<tuple<ValueType, bool, SharedFlag>>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TestWithParam<tuple<ValueType, bool, SharedFlag>>, base_with_param_interface))
                    .cast::<TestWithParam<tuple<ValueType, bool, SharedFlag>>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TestWithParam<tuple<ValueType, bool, SharedFlag>>, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static TEST_WITH_PARAM_VALUE_TYPE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<TestWithParamVtable<TupleValueTypeSharedFlagSharedFlagTag>>,
    rt::VTable<WithParamInterfaceVtable<TupleValueTypeSharedFlagSharedFlagTag>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestWithParamVtable::<TupleValueTypeSharedFlagSharedFlagTag> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>, base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleValueTypeSharedFlagSharedFlagTag> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>, base_with_param_interface))
                    .cast::<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>, base_with_param_interface))
                    .cast::<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>,
                            base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static TEST_WITH_PARAM_FLAG_AND_NAME_VTABLE: rt::Const<(
    rt::VTable<TestWithParamVtable<FlagAndName>>,
    rt::VTable<WithParamInterfaceVtable<FlagAndName>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestWithParamVtable::<FlagAndName> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestWithParam<FlagAndName>, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<FlagAndName> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TestWithParam<FlagAndName>, base_with_param_interface))
                    .cast::<TestWithParam<FlagAndName>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TestWithParam<FlagAndName>, base_with_param_interface))
                    .cast::<TestWithParam<FlagAndName>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TestWithParam<FlagAndName>, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static TEST_WITH_PARAM_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<TestWithParamVtable<AddressType>>,
    rt::VTable<WithParamInterfaceVtable<AddressType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestWithParamVtable::<AddressType> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestWithParam<AddressType>, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<AddressType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TestWithParam<AddressType>, base_with_param_interface))
                    .cast::<TestWithParam<AddressType>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TestWithParam<AddressType>, base_with_param_interface))
                    .cast::<TestWithParam<AddressType>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TestWithParam<AddressType>, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static TEST_WITH_PARAM_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<TestWithParamVtable<CompileType>>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestWithParamVtable::<CompileType> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestWithParam<CompileType>, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TestWithParam<CompileType>, base_with_param_interface))
                    .cast::<TestWithParam<CompileType>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TestWithParam<CompileType>, base_with_param_interface))
                    .cast::<TestWithParam<CompileType>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TestWithParam<CompileType>, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

impl ScopedTrace {
    // The c'tor pushes the given source file location and message onto
    // a trace stack maintained by Google Test.

    /// Template version. Uses Message() to convert the values into strings.
    /// Slow, but flexible.
    #[inline]
    pub unsafe fn construct_i32(&self, file: Ptr<i8>, line: i32, message: Ptr<i32>) {
        rt::object!(t = Message::construct());
        rt::object!(string, t_2 = t.shl(*message).get_string());
        self.push_trace(file, line, t_2);
    }

    #[inline]
    pub unsafe fn construct_message(&self, file: Ptr<i8>, line: i32, message: Ptr<Message>) {
        rt::object!(t = Message::construct());
        rt::object!(string, t_2 = t.shl_2(message).get_string());
        self.push_trace(file, line, t_2);
    }
}

/// Dynamically registers a test with the framework.
///
/// This is an advanced API only to be used when the `TEST` macros are
/// insufficient. The macros should be preferred when possible, as they avoid
/// most of the complexity of calling this function.
///
/// The `factory` argument is a factory callable (move-constructible) object or
/// function pointer that creates a new instance of the Test object. It
/// handles ownership to the caller. The signature of the callable is
/// `Fixture*()`, where `Fixture` is the test fixture class for the test. All
/// tests registered with the same `test_suite_name` must return the same
/// fixture type. This is checked at runtime.
///
/// The framework will infer the fixture class from the factory and will call
/// the `set_up_test_suite` and `tear_down_test_suite` for it.
///
/// Must be called before `RUN_ALL_TESTS()` is invoked, otherwise behavior is
/// undefined.
///
/// Use case example:
///
/// class MyFixture : public ::testing::Test {
///  public:
///   // All of these optional, just like in regular macro usage.
///   static void set_up_test_suite() { ... }
///   static void tear_down_test_suite() { ... }
///   void set_up() override { ... }
///   void tear_down() override { ... }
/// };
///
/// class MyTest : public MyFixture {
///  public:
///   explicit MyTest(int data) : data(data) {}
///   void test_body() override { ... }
///
///  private:
///   int data;
/// };
///
/// void RegisterMyTests(const std::vector<int>& values) {
///   for (int v : values) {
///     ::testing::RegisterTest(
///         "MyFixture", ("Test" + std::to_string(v)).c_str(), nullptr,
///         std::to_string(v).c_str(),
///         __FILE__, __LINE__,
///         // Important to use the fixture type as the return type here.
///         [=]() -> MyFixture* { return new MyTest(v); });
///   }
/// }
/// ...
/// int main(int argc, char** argv) {
///   ::testing::InitGoogleTest(&argc, argv);
///   std::vector<int> values_to_test = LoadValuesFromConfig();
///   RegisterMyTests(values_to_test);
///   ...
///   return RUN_ALL_TESTS();
/// }
pub unsafe fn register_test(
    test_suite_name: Ptr<i8>,
    test_name: Ptr<i8>,
    type_param: Ptr<i8>,
    value_param: Ptr<i8>,
    file: Ptr<i8>,
    line: i32,
    factory: Ptr<RegisterFuzzTestAsGTestClosure<Test>>,
) -> Ptr<TestInfo> {
    rt::scoped!(string, t = string::with_value(test_suite_name, rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, t_3 = string::with_value(file, rt::zeroed!(allocator<i8>)));
    rt::scoped!(CodeLocation, t_4 = CodeLocation::new(t_3.p(), line));
    rt::temp!(t_2, RegisterFuzzTestAsGTestClosure<Test>);
    make_and_register_test_info(
        t.p(),
        test_name,
        type_param,
        value_param,
        t_4.p(),
        get_type_id_test(),
        SuiteApiResolver::<Test>::get_set_up_case_or_suite(file, line),
        SuiteApiResolver::<Test>::get_tear_down_case_or_suite(file, line),
        ({
            let p = rt::operator_new(size_of::<FactoryImpl<RegisterFuzzTestAsGTestClosure<Test>>>())
                .cast::<FactoryImpl<RegisterFuzzTestAsGTestClosure<Test>>>();
            t_2.p().construct_move(factory);
            p.construct(t_2.live());
            p
        })
        .cast(),
    )
}

pub unsafe fn register_test_2(
    test_suite_name: Ptr<i8>,
    test_name: Ptr<i8>,
    type_param: Ptr<i8>,
    value_param: Ptr<i8>,
    file: Ptr<i8>,
    line: i32,
    factory: Ptr<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>,
) -> Ptr<TestInfo> {
    rt::scoped!(string, t = string::with_value(test_suite_name, rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, t_3 = string::with_value(file, rt::zeroed!(allocator<i8>)));
    rt::scoped!(CodeLocation, t_4 = CodeLocation::new(t_3.p(), line));
    rt::temp!(t_2, RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>);
    make_and_register_test_info(
        t.p(),
        test_name,
        type_param,
        value_param,
        t_4.p(),
        get_type_id_g_test_test_adaptor(),
        SuiteApiResolver::<GTestTestAdaptor>::get_set_up_case_or_suite_g_test_test_adaptor(file, line),
        SuiteApiResolver::<GTestTestAdaptor>::get_tear_down_case_or_suite_g_test_test_adaptor(file, line),
        ({
            let p = rt::operator_new(size_of::<FactoryImpl<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>>())
                .cast::<FactoryImpl<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>>();
            t_2.p().construct_move(factory);
            p.construct(t_2.live());
            p
        })
        .cast(),
    )
}

impl FactoryImpl<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FACTORY_IMPL_2_VTABLE));
        self.factory.destroy();
        TestFactoryBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, f: Ptr<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>) {
        *self.p().cast::<TestFactoryBase>().m() = TestFactoryBase::new();
        self.m().vptr = Ptr::new(rt::table!(FACTORY_IMPL_2_VTABLE));
        self.factory.construct_move(f);
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> { self.factory.call().cast() }
}

impl FactoryImpl<RegisterFuzzTestAsGTestClosure<Test>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FACTORY_IMPL_VTABLE));
        self.factory.destroy();
        TestFactoryBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, f: Ptr<RegisterFuzzTestAsGTestClosure<Test>>) {
        *self.p().cast::<TestFactoryBase>().m() = TestFactoryBase::new();
        self.m().vptr = Ptr::new(rt::table!(FACTORY_IMPL_VTABLE));
        self.factory.construct_move(f);
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> { self.factory.call() }
}

pub static FACTORY_IMPL_VTABLE: rt::Const<(rt::VTable<FactoryImplVtable<RegisterFuzzTestAsGTestClosure<Test>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FactoryImplVtable::<RegisterFuzzTestAsGTestClosure<Test>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            create_test: |p0| unsafe {
                let p_ = (*p0).create_test();
                p_.raw()
            },
        },
    },));

pub static FACTORY_IMPL_2_VTABLE: rt::Const<(
    rt::VTable<FactoryImplVtable<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FactoryImplVtable::<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
    },
},));
