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

use crate::include::cppgc::heap_statistics::DetailLevel;
use crate::include::cppgc::internal::caged_heap_local_data::AgeTableAge;
use crate::include::cppgc::internal::gc_info::GCInfo;
use crate::include::cppgc::internal::member_storage::RawPointer;
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::internal::write_barrier::WriteBarrierType;
use crate::include::cppgc::member::{BasicMemberCompactableGCed, MemberWithCustomBarrier, eq_member};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_local_handle::Local;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_object::Object;
use crate::include::v8_platform::PagePermissions;
use crate::include::v8_promise::PromiseState;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::atomic::{AtomicBaseTrue, AtomicJobState, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::compare::{
    CmpUnspecifiedParam, ge, ge_cmp_unspecified_param, gt_strong_ordering_2, le_2, le_cmp_unspecified_param,
    lt_strong_ordering_2,
};
use crate::lib::filesystem::path;
use crate::lib::hash_table::{HashNodeI32String, __hash_iterator};
use crate::lib::ios::ios_base;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{MapI32I32Allocator, eq_map};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, eq_x_const, shared_ptr, unique_ptr};
use crate::lib::optional::{OptionalStringBasicString, eq_x, nullopt_t, optional};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::span::{span, span_2};
use crate::lib::sstream::stringstream;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::tree::TreeNodeI32I32ValueType;
use crate::lib::tuple::tuple;
use crate::lib::vector::vector;
use crate::opaque::StrongMemberTag;
use crate::src::base::unique_array;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::division_by_constant::MagicNumbersForDivision;
use crate::src::base::flags::{Flags, Flags1};
use crate::src::base::platform::platform;
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::platform::time::{ThreadTicks, Time, TimeDelta, TimeTicks};
use crate::src::base::small_map::SmallMapIteratorI8;
use crate::src::base::strong_alias::{GCEpoch, SharedFlag};
use crate::src::base::threaded_list::ThreadedListBaseIterator;
use crate::src::base::unique_array::{UniqueArray, eq_span};
use crate::src::base::vector::{ConstVector, Vector};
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
use crate::src::compiler::common_operator::{
    DeoptimizeParameters, IfValueParameters, eq_deoptimize_parameters, eq_if_value_parameters,
};
use crate::src::compiler::frame_states::{FrameStateInfo, eq_frame_state_info};
use crate::src::compiler::machine_operator::{StoreRepresentation, eq_store_representation};
use crate::src::compiler::node::{InputsConstIterator, UsesConstIterator};
use crate::src::compiler::node_matchers::DisplacementMode;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::{ElementAccess, NumberOperationHint, eq_element_access};
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOpKind, ConstantOpKind, LoadOp, LoadOpKind, Operation,
};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, eq_memory_representation,
};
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
use crate::test_::unittests::copies::lib::vector::eq_u8;
use crate::test_::unittests::copies::src::base::platform::platform::cmp;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    format_for_comparison_failure_message_dwarf_encoding_specifiers, format_for_comparison_failure_message_i32,
    format_for_comparison_failure_message_wasm_module,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_g_test_test_adaptor;
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::cppgc::allocation_unittest::LargeSampledObject;
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed;
use crate::test_::unittests::heap::cppgc::heap_unittest::Foo;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotSourceScopeData;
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
    cmp_helper_eq_failure_7, cmp_helper_eq_failure_8, cmp_helper_eq_failure_9, cmp_helper_eq_failure_array,
    cmp_helper_eq_failure_array_2, cmp_helper_eq_failure_sentinel_pointer, cmp_helper_eq_failure_u8,
    cmp_helper_eq_failure_u8_2, cmp_helper_op_failure, cmp_helper_op_failure_2, cmp_helper_op_failure_3,
    cmp_helper_op_failure_4, cmp_helper_op_failure_5, cmp_helper_op_failure_6, cmp_helper_op_failure_mutrtcvoid,
    cmp_helper_op_failure_unique_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    FormatForComparison, FormatForComparisonI8, FormatForComparisonPtr, FormatForComparisonPtrI8,
    FormatForComparisonStr, UniversalPrinterNulloptT, format_for_comparison_failure_message,
    format_for_comparison_failure_message_2, format_for_comparison_failure_message_3,
    format_for_comparison_failure_message_4, format_for_comparison_failure_message_f64,
    format_for_comparison_failure_message_i8, format_for_comparison_failure_message_i8_array,
    format_for_comparison_failure_message_mutrtcvoid, format_for_comparison_failure_message_optional,
    format_for_comparison_failure_message_str, format_for_comparison_failure_message_string_view,
    format_for_comparison_failure_message_u8, format_for_comparison_failure_message_u8_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, Float, SuiteApiResolver, TestFactoryBase, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{GTestLog, GTestLogSeverity};
use crate::third_party::googletest::src::googletest::src::gtest::{
    eq_failure, is_true, make_and_register_test_info, string_stream_to_string,
};
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{assertion_failure, assertion_success};
use crate::third_party::inspector_protocol::crdtp::cbor::CBORTokenTag;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchCode;
use rt::offset_of;

/// Separate the error generating code from the code path to reduce the stack
/// frame size of cmp_helper_eq. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_* in a tight loop.
pub unsafe fn cmp_helper_eq_failure_str_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [i8; 1],
    rhs: *const *const i8,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_i8_array::<1, *const i8, FormatForComparisonPtr<*const i8>>(
            t.p(),
            lhs,
            rhs,
        );
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message::<*const i8, *const [i8; 1], FormatForComparisonPtr<[i8; 1]>, ()>(
                    t_2.p(),
                    *rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_string(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i8,
    rhs: *const string,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message::<*const i8, *const string, FormatForComparisonStr, ()>(t.p(), *lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_3::<*const string, *const *const i8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_string_view(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i8,
    rhs: *const string_view,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message::<*const i8, *const string_view, FormatForComparisonPtr<string_view>, ()>(
            t.p(),
            *lhs,
            rhs,
        );
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_string_view::<*const i8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_str_str(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const u8,
    rhs: *const *const u8,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_str::<*const u8>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_str::<*const u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_u8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const u8,
    rhs: *const *mut u8,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_str::<*mut u8>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_u8_ptr::<*const u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_compactable_g_ced(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut CompactableGCed,
    rhs: *const BasicMemberCompactableGCed,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message::<
            *const *mut CompactableGCed,
            *const BasicMemberCompactableGCed,
            FormatForComparison,
            CompactableGCed,
        >(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_3::<*const BasicMemberCompactableGCed, *const *mut CompactableGCed>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_i8_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i8,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_4::<i32, i8>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_i8::<i32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i32,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_i8::<i32>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_4::<i32, i8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_i8_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i8,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_i8::<i8>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_i8::<i8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_usize_optional(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const nullopt_t,
    rhs: *const optional<usize>,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_2::<nullopt_t, optional<usize>, UniversalPrinterNulloptT>(
            t.p(),
            lhs,
            rhs,
        );
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_optional::<usize, nullopt_t>(t_2.p(), rhs, *lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_nullopt_t(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const optional<usize>,
    rhs: *const nullopt_t,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_optional::<usize, nullopt_t>(t.p(), lhs, *rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_2::<nullopt_t, optional<usize>, UniversalPrinterNulloptT>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const optional<usize>,
    rhs: *const usize,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_optional::<usize, *const usize>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_4::<usize, optional<usize>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_str_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut u8,
    rhs: *const *const u8,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_u8_ptr::<*const u8>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_str::<*mut u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_u8_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const u8,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_u8::<u8>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_u8::<u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_usize_atomic(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const atomic<usize, AtomicBaseTrue<usize>>,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_4::<u32, atomic<usize, AtomicBaseTrue<usize>>>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_3::<*const atomic<usize, AtomicBaseTrue<usize>>, *const u32>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_u8_dwarf_encoding_specifiers(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const DwarfEncodingSpecifiers,
    rhs: *const u8,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_dwarf_encoding_specifiers(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_u8::<DwarfEncodingSpecifiers>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

/// The helper function for {ASSERT|EXPECT}_EQ.
pub unsafe fn cmp_helper_eq_bool_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const bool,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<bool, i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_bool_source_location(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const bool,
    rhs: *const SourceLocation,
) {
    if *lhs == (*rhs).to_bool() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<bool, SourceLocation>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut i8,
    rhs: *const *mut i8,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_9::<*mut i8, FormatForComparisonPtrI8<*mut i8>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_i8_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i8,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<i8, i8>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i8_array(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [i8; 1],
    rhs: *const *const i8,
) {
    if lhs as *const i8 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_str_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_str_str(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i8,
    rhs: *const *const i8,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_9::<*const i8, FormatForComparisonPtr<*const i8>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_str_string(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i8,
    rhs: *const string,
) {
    if eq_str(rhs, *lhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_string(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_str_string_view(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i8,
    rhs: *const string_view,
) {
    if eq(*rhs, string_view::from_s(*lhs)) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_string_view(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i32,
    rhs: *const [i32; 3],
) {
    if *lhs == rhs as *const i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_array_2::<*const i32, i32, 3, ()>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_str_str_2(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const u8,
    rhs: *const *const u8,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_str_str(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_str_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const u8,
    rhs: *const *mut u8,
) {
    if *lhs == *rhs as *const u8 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_load_op(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const LoadOp,
    rhs: *const *mut Operation,
) {
    if &raw const (**lhs).base.base == *rhs as *const Operation {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<*const LoadOp, *mut Operation>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_void(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const rt::c_void,
    rhs: *const StackSlot,
) {
    if *lhs == (*rhs).to_void_ptr() as *const rt::c_void {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<*const rt::c_void, StackSlot>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_detail_level(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const DetailLevel,
    rhs: *const DetailLevel,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<DetailLevel, DetailLevel>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_compactable_g_ced_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut CompactableGCed,
    rhs: *const BasicMemberCompactableGCed,
) {
    if eq_compactable_g_ced(*lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_compactable_g_ced(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_foo(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut Foo,
    rhs: *const *const rt::c_void,
) {
    if rt::load_volatile::<*mut Foo>(lhs) as *const rt::c_void == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_7::<*const *mut Foo, *const rt::c_void>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_age_table_age(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AgeTableAge,
    rhs: *const AgeTableAge,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<AgeTableAge, AgeTableAge>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_compactable_g_ced_basic_member(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicMemberCompactableGCed,
    rhs: *const *mut CompactableGCed,
) {
    if eq_member::<CompactableGCed, StrongMemberTag, DijkstraWriteBarrierPolicy, RawPointer>(lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_7::<*const BasicMemberCompactableGCed, *mut CompactableGCed>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_sentinel_pointer(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const MemberWithCustomBarrier,
) {
    if eq_sentinel_pointer(*lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_sentinel_pointer::<MemberWithCustomBarrier>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_write_barrier_type(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const WriteBarrierType,
    rhs: *const WriteBarrierType,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<WriteBarrierType, WriteBarrierType>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_ptr_2(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut i32,
    rhs: *const [i32; 3],
) {
    if *lhs as *const i32 == rhs as *const i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_array_2::<*mut i32, i32, 3, ()>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const f64,
) {
    if *lhs as f64 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_6::<i32, f64>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_i16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i16,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<i32, i16>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i8,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_i8_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const u8,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_2::<i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_u16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const u16,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<i32, u16>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_memory_reducer_id(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const MemoryReducerId,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_6::<i32, MemoryReducerId>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_diagnostic_severity(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const DiagnosticSeverity,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_6::<i32, DiagnosticSeverity>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i64,
    rhs: *const i64,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<i64, i64>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_isize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const isize,
    rhs: *const u32,
) {
    if *lhs == *rhs as isize {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<isize, u32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i16_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i16,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<i16, i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i16_i16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i16,
    rhs: *const i16,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<i16, i16>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i8_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i8_i8_2(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i8,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_i8_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_job_state(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AtomicJobState,
    rhs: *const JobState,
) {
    if __atomic_base::<JobState, __cxx_atomic_base_impl<JobState>>::to_job_state(
        lhs as *const __atomic_base<JobState, __cxx_atomic_base_impl<JobState>>,
    ) == *rhs
    {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<AtomicJobState, JobState>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_map(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MapI32I32Allocator,
    rhs: *const MapI32I32Allocator,
) {
    if eq_map::<MapI32I32Allocator, i32, i32, TreeNodeI32I32ValueType>(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<MapI32I32Allocator, MapI32I32Allocator>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_string_optional(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const OptionalStringBasicString,
    rhs: *const nullopt_t,
) {
    if eq_x::<OptionalStringBasicString>(lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    gtest::cmp_helper_eq_failure_nullopt_t::<OptionalStringBasicString>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize_optional(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const optional<usize>,
    rhs: *const usize,
) {
    if eq_usize_2(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_span(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const span_2<i32, 3, *const i32>,
    rhs: *const UniqueArray<i32>,
) {
    if eq_span::<i32, *mut i32>(rhs, span::<i32, *const i32>::from_span_3(*lhs)) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<span_2<i32, 3, *const i32>, UniqueArray<i32>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_string_basic_string_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const string,
    rhs: *const *mut i8,
) {
    if eq_str(lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    gtest::cmp_helper_eq_failure_string::<*mut i8, FormatForComparisonI8>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_string_basic_string_str(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const string,
    rhs: *const *const i8,
) {
    if eq_str(lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    gtest::cmp_helper_eq_failure_string::<*const i8, FormatForComparisonStr>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_string_view(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const string_view,
    rhs: *const [i8; 16],
) {
    if eq(*lhs, string_view::from_s(rhs as *const i8)) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_array_2::<string_view, i8, 16, FormatForComparisonPtr<string_view>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_string_vector(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector<string, allocator<string>>,
    rhs: *const vector<string, allocator<string>>,
) {
    if crate::src::copies::lib::vector::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<vector<string, allocator<string>>, vector<string, allocator<string>>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_u8_vector_2(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector<u8, allocator<u8>>,
    rhs: *const vector<u8, allocator<u8>>,
) {
    if eq_u8(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_u8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut u8,
    rhs: *const *const u8,
) {
    if *lhs as *const u8 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_str_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8::<i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const u8,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const u32,
) {
    if *lhs as u32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8::<u32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const usize,
) {
    if *lhs as usize == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8::<usize>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_array(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [u8; 17],
    rhs: *const *mut u8,
) {
    if lhs as *const u8 == *rhs as *const u8 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_array::<u8, 17, *mut u8, ()>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const f64,
) {
    if *lhs as f64 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_6::<u32, f64>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_isize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const isize,
) {
    if *lhs as isize == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<u32, isize>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const atomic<usize, AtomicBaseTrue<usize>>,
) {
    if *lhs as usize
        == __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
            rhs as *const __atomic_base<usize, __cxx_atomic_base_impl<usize>>,
        )
    {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_usize_atomic(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const u8,
) {
    if *lhs == *rhs as u32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_2::<u32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u64,
    rhs: *const u64,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<u64, u64>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const u8,
) {
    if *lhs == *rhs as usize {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_2::<usize>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u16_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u16,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<u16, i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u16_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u16,
    rhs: *const u32,
) {
    if *lhs as u32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<u16, u32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u16_u16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u16,
    rhs: *const u16,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<u16, u16>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_crash_key_size(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const CrashKeySize,
    rhs: *const CrashKeySize,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<CrashKeySize, CrashKeySize>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_microtasks_policy(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MicrotasksPolicy,
    rhs: *const MicrotasksPolicy,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<MicrotasksPolicy, MicrotasksPolicy>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_page_permissions(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const PagePermissions,
    rhs: *const PagePermissions,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<PagePermissions, PagePermissions>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_promise_state(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const PromiseState,
    rhs: *const PromiseState,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<PromiseState, PromiseState>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_traced_reference_base(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TracedReferenceBase,
    rhs: *const Local<Object>,
) {
    if v8_traced_handle::eq(*lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<TracedReferenceBase, Local<Object>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_flag1(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Flag1,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<Flag1, i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_test_flag(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TestFlag,
    rhs: *const TestFlag,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<TestFlag, TestFlag>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_option(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Option_,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<Option_, i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_address_region(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AddressRegion,
    rhs: *const AddressRegion,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<AddressRegion, AddressRegion>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_operator_property_flags(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Flags<OperatorProperty, u8>,
    rhs: *const Flags<OperatorProperty, u8>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_u32_magic_numbers_for_division(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MagicNumbersForDivision<u32>,
    rhs: *const MagicNumbersForDivision<u32>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_usize_magic_numbers_for_division(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MagicNumbersForDivision<usize>,
    rhs: *const MagicNumbersForDivision<usize>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_small_map_iterator(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SmallMapIteratorI8,
    rhs: *const SmallMapIteratorI8,
) {
    if SmallMapIteratorI8::eq::<__hash_iterator<*mut HashNodeI32String>>(lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<SmallMapIteratorI8, SmallMapIteratorI8>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_stack_slot(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const StackSlot,
    rhs: *const *const rt::c_void,
) {
    if (*lhs).to_void_ptr() as *const rt::c_void == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<StackSlot, *const rt::c_void>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_threaded_list_base_iterator(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
    rhs: *const ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<
        ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
        ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
    >(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_time(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Time,
    rhs: *const Time,
) {
    if (*lhs).base.eq((*rhs).base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<Time, Time>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u8_vector(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ConstVector<u8>,
    rhs: *const UniqueArray<u8, *const u8>,
) {
    if eq_span::<u8, *const u8>(rhs, span::<u8, *const u8>::from_r_2(*lhs)) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_8::<ConstVector<u8>, UniqueArray<u8, *const u8>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_i32_vector(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Vector<i32>,
    rhs: *const ConstVector<i32>,
) {
    if (*lhs).eq_as(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<Vector<i32>, ConstVector<i32>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_vector_2(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Vector<i32>,
    rhs: *const Vector<i32>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<Vector<i32>, Vector<i32>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_allocation_space(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AllocationSpace,
    rhs: *const AllocationSpace,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<AllocationSpace, AllocationSpace>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_atomic_memory_order(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AtomicMemoryOrder,
    rhs: *const AtomicMemoryOrder,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<AtomicMemoryOrder, AtomicMemoryOrder>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_branch_hint(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BranchHint,
    rhs: *const BranchHint,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<BranchHint, BranchHint>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_dwarf_encoding_specifiers(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const DwarfEncodingSpecifiers,
    rhs: *const u8,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_u8_dwarf_encoding_specifiers(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_dwarf_opcodes(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const DwarfOpcodes,
    rhs: *const DwarfOpcodes,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<DwarfOpcodes, DwarfOpcodes>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_elements_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ElementsKind,
    rhs: *const ElementsKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<ElementsKind, ElementsKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_extended_map_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ExtendedMapKind,
    rhs: *const ExtendedMapKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<ExtendedMapKind, ExtendedMapKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_flag_value(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FlagValue<u32>,
    rhs: *const f64,
) {
    if (*lhs).to_u32() as f64 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<FlagValue<u32>, f64>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_function_syntax_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FunctionSyntaxKind,
    rhs: *const FunctionSyntaxKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<FunctionSyntaxKind, FunctionSyntaxKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_handle_like(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const HandleLike,
    rhs: *const HandleLike,
) {
    if zone_compact_set_unittest::eq(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<HandleLike, HandleLike>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_heap_entry_type(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const HeapEntryType,
    rhs: *const HeapEntryType,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<HeapEntryType, HeapEntryType>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_heap_graph_edge_type(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const HeapGraphEdgeType,
    rhs: *const HeapGraphEdgeType,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<HeapGraphEdgeType, HeapGraphEdgeType>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_inline_cache_state(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const InlineCacheState,
    rhs: *const InlineCacheState,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<InlineCacheState, InlineCacheState>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_instance_type(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const InstanceType,
    rhs: *const InstanceType,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<InstanceType, InstanceType>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_language_mode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const LanguageMode,
    rhs: *const LanguageMode,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<LanguageMode, LanguageMode>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_machine_representation(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MachineRepresentation,
    rhs: *const MachineRepresentation,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<MachineRepresentation, MachineRepresentation>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_machine_type(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MachineType,
    rhs: *const MachineType,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<MachineType, MachineType>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_memory_reducer_id(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MemoryReducerId,
    rhs: *const MemoryReducerId,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<MemoryReducerId, MemoryReducerId>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_parse_restriction(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ParseRestriction,
    rhs: *const ParseRestriction,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<ParseRestriction, ParseRestriction>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_rounding_mode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const RoundingMode,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<RoundingMode, i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_function_id(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FunctionId,
    rhs: *const FunctionId,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<FunctionId, FunctionId>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_scope_info_flags(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ScopeInfoFlags,
    rhs: *const ScopeInfoFlags,
) {
    if (*lhs).base.to_u32() == (*rhs).base.to_u32() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<ScopeInfoFlags, ScopeInfoFlags>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_scope_type_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ScopeType,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<ScopeType, i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_scope_type_scope_type(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ScopeType,
    rhs: *const ScopeType,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<ScopeType, ScopeType>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_compilation_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const CompilationKind,
    rhs: *const CompilationKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<CompilationKind, CompilationKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_segment_base(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SegmentedTableBaseSegmentBase,
    rhs: *const SegmentedTableBaseSegmentBase,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<SegmentedTableBaseSegmentBase, SegmentedTableBaseSegmentBase>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_heap_object(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TaggedHeapObject,
    rhs: *const TaggedHeapObject,
) {
    if (*lhs).base.eq((*rhs).base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<TaggedHeapObject, TaggedHeapObject>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_map(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged<Map>,
    rhs: *const TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>,
) {
    if (*lhs).base.base.eq((*rhs).base.base.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<Tagged<Map>, TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_object_object(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TaggedObject,
    rhs: *const TaggedObject,
) {
    if (*lhs).base.eq((*rhs).base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<TaggedObject, TaggedObject>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_object_smi(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TaggedObject,
    rhs: *const TaggedSmi,
) {
    if (*lhs).base.eq((*rhs).base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<TaggedObject, TaggedSmi>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_weak_array_list(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>>,
    rhs: *const TaggedObject,
) {
    if (*lhs).base.base.base.eq((*rhs).base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>>, TaggedObject>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_smi_smi(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TaggedSmi,
    rhs: *const TaggedSmi,
) {
    if (*lhs).base.eq((*rhs).base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<TaggedSmi, TaggedSmi>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_smi_number(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TaggedSmi,
    rhs: *const TaggedUnion<Number, TaggedObject>,
) {
    if (*lhs).base.eq((*rhs).base.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<TaggedSmi, TaggedUnion<Number, TaggedObject>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_maybe_object(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    rhs: *const TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) {
    if (*lhs).base.eq((*rhs).base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    >(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_try_abort_result(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TryAbortResult,
    rhs: *const TryAbortResult,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<TryAbortResult, TryAbortResult>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_variable_allocation_info(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const VariableAllocationInfo,
    rhs: *const VariableAllocationInfo,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<VariableAllocationInfo, VariableAllocationInfo>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_variable_location(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const VariableLocation,
    rhs: *const VariableLocation,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<VariableLocation, VariableLocation>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_variable_mode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const VariableMode,
    rhs: *const VariableMode,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<VariableMode, VariableMode>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_addressing_mode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AddressingMode,
    rhs: *const AddressingMode,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<AddressingMode, AddressingMode>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_arch_opcode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ArchOpcode,
    rhs: *const ArchOpcode,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<ArchOpcode, ArchOpcode>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_deoptimize_parameters(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const DeoptimizeParameters,
    rhs: *const DeoptimizeParameters,
) {
    if eq_deoptimize_parameters(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<DeoptimizeParameters, DeoptimizeParameters>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_displacement_mode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const DisplacementMode,
    rhs: *const DisplacementMode,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<DisplacementMode, DisplacementMode>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_element_access(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ElementAccess,
    rhs: *const ElementAccess,
) {
    if eq_element_access(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<ElementAccess, ElementAccess>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_flags_condition(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FlagsCondition,
    rhs: *const FlagsCondition,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<FlagsCondition, FlagsCondition>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_flags_mode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FlagsMode,
    rhs: *const FlagsMode,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<FlagsMode, FlagsMode>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_frame_state_info(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FrameStateInfo,
    rhs: *const FrameStateInfo,
) {
    if eq_frame_state_info(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<FrameStateInfo, FrameStateInfo>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_if_value_parameters(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IfValueParameters,
    rhs: *const IfValueParameters,
) {
    if eq_if_value_parameters(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<IfValueParameters, IfValueParameters>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_instruction_operand_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const InstructionOperandKind,
    rhs: *const InstructionOperandKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<InstructionOperandKind, InstructionOperandKind>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_ir_opcode_value_u16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IrOpcodeValue,
    rhs: *const u16,
) {
    if *lhs as i32 == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<IrOpcodeValue, u16>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_ir_opcode_value_ir_opcode_value(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IrOpcodeValue,
    rhs: *const IrOpcodeValue,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<IrOpcodeValue, IrOpcodeValue>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_lane_size(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const LaneSize,
    rhs: *const LaneSize,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<LaneSize, LaneSize>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_const_iterator(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const InputsConstIterator,
    rhs: *const InputsConstIterator,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<InputsConstIterator, InputsConstIterator>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_const_iterator_2(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const UsesConstIterator,
    rhs: *const UsesConstIterator,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<UsesConstIterator, UsesConstIterator>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_number_operation_hint(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const NumberOperationHint,
    rhs: *const NumberOperationHint,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<NumberOperationHint, NumberOperationHint>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_operator_property(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const OperatorProperty,
    rhs: *const Flags<OperatorProperty, u8>,
) {
    if (*rhs).eq_2(*lhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<OperatorProperty, Flags<OperatorProperty, u8>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_record_write_mode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const RecordWriteMode,
    rhs: *const RecordWriteMode,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<RecordWriteMode, RecordWriteMode>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_canonical_shuffle(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const CanonicalShuffle,
    rhs: *const CanonicalShuffle,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<CanonicalShuffle, CanonicalShuffle>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_store_representation(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const StoreRepresentation,
    rhs: *const StoreRepresentation,
) {
    if eq_store_representation(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<StoreRepresentation, StoreRepresentation>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_vector_length(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const VectorLength,
    rhs: *const VectorLength,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<VectorLength, VectorLength>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_wasm_type_check_config(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const WasmTypeCheckConfig,
    rhs: *const WasmTypeCheckConfig,
) {
    if wasm_compiler_definitions::eq(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<WasmTypeCheckConfig, WasmTypeCheckConfig>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_write_barrier_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const WriteBarrierKind,
    rhs: *const WriteBarrierKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<WriteBarrierKind, WriteBarrierKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_block_index(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BlockIndex,
    rhs: *const BlockIndex,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<BlockIndex, BlockIndex>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_comparison_op_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ComparisonOpKind,
    rhs: *const ComparisonOpKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<ComparisonOpKind, ComparisonOpKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_constant_op_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ConstantOpKind,
    rhs: *const ConstantOpKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<ConstantOpKind, ConstantOpKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_load_op_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const LoadOpKind,
    rhs: *const LoadOpKind,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<LoadOpKind, LoadOpKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_memory_representation(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MemoryRepresentation,
    rhs: *const MemoryRepresentation,
) {
    if eq_memory_representation(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<MemoryRepresentation, MemoryRepresentation>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_op_index(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const OpIndex,
    rhs: *const OpIndex,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<OpIndex, OpIndex>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_operation_change_op(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut Operation,
    rhs: *const *const ChangeOp,
) {
    if *lhs as *const Operation == &raw const (**rhs).base.base.base {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<*mut Operation, *const ChangeOp>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_operation_load_op(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut Operation,
    rhs: *const *const LoadOp,
) {
    if *lhs as *const Operation == &raw const (**rhs).base.base {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<*mut Operation, *const LoadOp>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_register_representation(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const RegisterRepresentation,
    rhs: *const RegisterRepresentation,
) {
    if representations::eq((*lhs).base, (*rhs).base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<RegisterRepresentation, RegisterRepresentation>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_snapshot_table_snapshot(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SnapshotTableSnapshot<i32>,
    rhs: *const SnapshotTableSnapshot<i32>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<SnapshotTableSnapshot<i32>, SnapshotTableSnapshot<i32>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_i32_snapshot_table_key(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
    rhs: *const SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<
        SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
        SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
    >(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_bytecode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Bytecode,
    rhs: *const Bytecode,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<Bytecode, Bytecode>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_operand_scale(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const OperandScale,
    rhs: *const OperandScale,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<OperandScale, OperandScale>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_kna_map_iterator(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const KnaMapIteratorI32,
    rhs: *const KnaMapConstIteratorI32KnaMap,
) {
    if (*lhs).eq::<5>(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<KnaMapIteratorI32, KnaMapConstIteratorI32KnaMap>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_line_and_column(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const LineAndColumn,
    rhs: *const LineAndColumn,
) {
    if (*lhs).eq(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<LineAndColumn, LineAndColumn>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_source_position(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SourcePosition,
    rhs: *const SourcePosition,
) {
    if SourcePosition::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<SourcePosition, SourcePosition>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_call_target(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const CallTarget,
    rhs: *const CallTarget,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<CallTarget, CallTarget>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_canonical_type_index(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const CanonicalTypeIndex,
    rhs: *const CanonicalTypeIndex,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<CanonicalTypeIndex, CanonicalTypeIndex>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_generic_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const GenericKind,
    rhs: *const GenericKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<GenericKind, GenericKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_heap_type(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const HeapType,
    rhs: *const HeapType,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<HeapType, HeapType>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_independent_heap_type(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IndependentHeapType,
    rhs: *const ValueType,
) {
    if (*lhs).base.eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<IndependentHeapType, ValueType>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_independent_value_type(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IndependentValueType,
    rhs: *const ValueType,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<IndependentValueType, ValueType>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_liftoff_reg_list(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const LiftoffRegList,
    rhs: *const LiftoffRegList,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<LiftoffRegList, LiftoffRegList>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_value_type_independent_heap_type(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ValueType,
    rhs: *const IndependentHeapType,
) {
    if (*rhs).base.eq(*lhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<ValueType, IndependentHeapType>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_value_type_value_type(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ValueType,
    rhs: *const ValueType,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<ValueType, ValueType>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_wasm_debug_symbols_type(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const WasmDebugSymbolsType,
    rhs: *const WasmDebugSymbolsType,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<WasmDebugSymbolsType, WasmDebugSymbolsType>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_dispatch_code(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const DispatchCode,
    rhs: *const DispatchCode,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<DispatchCode, DispatchCode>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_cbor_token_tag(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const CBORTokenTag,
    rhs: *const CBORTokenTag,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<CBORTokenTag, CBORTokenTag>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_fn(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    rhs: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
) {
    if rt::fn_address(lhs) == rt::fn_address(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_7::<
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    >(ret, lhs_expression, rhs_expression, lhs, rhs);
}

impl EqHelper {
    /// This templatized version is for the general case.
    #[inline]
    pub unsafe fn compare_i8_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut i8,
        rhs: *const *mut i8,
    ) {
        cmp_helper_eq_i8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_str_str(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const i8,
        rhs: *const *const i8,
    ) {
        cmp_helper_eq_str_str(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_str_str_2(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const u8,
        rhs: *const *const u8,
    ) {
        cmp_helper_eq_str_str_2(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_str_u8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const u8,
        rhs: *const *mut u8,
    ) {
        cmp_helper_eq_str_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_load_op(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const LoadOp,
        rhs: *const *mut Operation,
    ) {
        cmp_helper_eq_load_op(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_foo(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut Foo,
        rhs: *const *const rt::c_void,
    ) {
        cmp_helper_eq_foo(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const i8,
    ) {
        cmp_helper_eq_i32_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_i8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i8,
        rhs: *const i8,
    ) {
        cmp_helper_eq_i8_i8_2(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_usize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const optional<usize>,
        rhs: *const usize,
    ) {
        cmp_helper_eq_usize_optional(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_string(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const vector<string, allocator<string>>,
        rhs: *const vector<string, allocator<string>>,
    ) {
        cmp_helper_eq_string_vector(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_u8_vector(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const vector<u8, allocator<u8>>,
        rhs: *const vector<u8, allocator<u8>>,
    ) {
        cmp_helper_eq_u8_vector_2(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_u8_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut u8,
        rhs: *const *const u8,
    ) {
        cmp_helper_eq_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_atomic_memory_order(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const AtomicMemoryOrder,
        rhs: *const AtomicMemoryOrder,
    ) {
        cmp_helper_eq_atomic_memory_order(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_dwarf_encoding_specifiers(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const DwarfEncodingSpecifiers,
        rhs: *const u8,
    ) {
        cmp_helper_eq_dwarf_encoding_specifiers(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_handle_like(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const HandleLike,
        rhs: *const HandleLike,
    ) {
        cmp_helper_eq_handle_like(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_instance_type(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const InstanceType,
        rhs: *const InstanceType,
    ) {
        cmp_helper_eq_instance_type(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_deoptimize_parameters(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const DeoptimizeParameters,
        rhs: *const DeoptimizeParameters,
    ) {
        cmp_helper_eq_deoptimize_parameters(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_element_access(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ElementAccess,
        rhs: *const ElementAccess,
    ) {
        cmp_helper_eq_element_access(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_frame_state_info(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const FrameStateInfo,
        rhs: *const FrameStateInfo,
    ) {
        cmp_helper_eq_frame_state_info(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_if_value_parameters(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const IfValueParameters,
        rhs: *const IfValueParameters,
    ) {
        cmp_helper_eq_if_value_parameters(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_store_representation(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const StoreRepresentation,
        rhs: *const StoreRepresentation,
    ) {
        cmp_helper_eq_store_representation(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_wasm_type_check_config(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const WasmTypeCheckConfig,
        rhs: *const WasmTypeCheckConfig,
    ) {
        cmp_helper_eq_wasm_type_check_config(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_memory_representation(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MemoryRepresentation,
        rhs: *const MemoryRepresentation,
    ) {
        cmp_helper_eq_memory_representation(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_operation_change_op(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut Operation,
        rhs: *const *const ChangeOp,
    ) {
        cmp_helper_eq_operation_change_op(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_operation_load_op(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut Operation,
        rhs: *const *const LoadOp,
    ) {
        cmp_helper_eq_operation_load_op(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_operand_scale(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const OperandScale,
        rhs: *const OperandScale,
    ) {
        cmp_helper_eq_operand_scale(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_source_position(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SourcePosition,
        rhs: *const SourcePosition,
    ) {
        cmp_helper_eq_source_position(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_generic_kind(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const GenericKind,
        rhs: *const GenericKind,
    ) {
        cmp_helper_eq_generic_kind(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_dispatch_code(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const DispatchCode,
        rhs: *const DispatchCode,
    ) {
        cmp_helper_eq_dispatch_code(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_fn(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        rhs: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    ) {
        cmp_helper_eq_fn(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_mutrtcvoid_u8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: *const u8,
    ) {
        // We already know that 'lhs' is a null pointer.
        cmp_helper_eq_str_str_2(ret, lhs_expression, rhs_expression, &std::ptr::null::<u8>(), &raw const rhs);
    }

    #[inline]
    pub unsafe fn compare_mutrtcvoid_fn(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        // We already know that 'lhs' is a null pointer.
        gtest::cmp_helper_eq_fn::<unsafe fn(*mut rt::c_void)>(
            ret,
            lhs_expression,
            rhs_expression,
            &None,
            &raw const rhs,
        );
    }
}

/// Separate the error generating code from the code path to reduce the stack
/// frame size of CmpHelperOP. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_OP in a tight loop.
pub unsafe fn cmp_helper_op_failure_string(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const [i8; 15],
    val2: *const string,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<string>(
                        AssertionResult::shl::<[i8; 12]>(
                            AssertionResult::shl_str(
                                AssertionResult::shl::<[i8; 3]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 3]>(
                                            AssertionResult::shl_str(
                                                AssertionResult::shl::<[i8; 12]>(
                                                    t.live(),
                                                    rt::literal(b"Expected: (\0"),
                                                ),
                                                &raw const expr1,
                                            ),
                                            rt::literal(b") \0"),
                                        ),
                                        &raw const op,
                                    ),
                                    rt::literal(b" (\0"),
                                ),
                                &raw const expr2,
                            ),
                            rt::literal(b"), actual: \0"),
                        ),
                        {
                            format_for_comparison_failure_message_i8_array::<15, string, FormatForComparisonStr>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_3::<*const string, *const [i8; 15]>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_compactable_g_ced(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut CompactableGCed,
    val2: *const BasicMemberCompactableGCed,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<string>(
                        AssertionResult::shl::<[i8; 12]>(
                            AssertionResult::shl_str(
                                AssertionResult::shl::<[i8; 3]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 3]>(
                                            AssertionResult::shl_str(
                                                AssertionResult::shl::<[i8; 12]>(
                                                    t.live(),
                                                    rt::literal(b"Expected: (\0"),
                                                ),
                                                &raw const expr1,
                                            ),
                                            rt::literal(b") \0"),
                                        ),
                                        &raw const op,
                                    ),
                                    rt::literal(b" (\0"),
                                ),
                                &raw const expr2,
                            ),
                            rt::literal(b"), actual: \0"),
                        ),
                        {
                            format_for_comparison_failure_message::<
                                *const *mut CompactableGCed,
                                *const BasicMemberCompactableGCed,
                                FormatForComparison,
                                CompactableGCed,
                            >(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_3::<
                        *const BasicMemberCompactableGCed,
                        *const *mut CompactableGCed,
                    >(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_i8_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut i8,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<string>(
                        AssertionResult::shl::<[i8; 12]>(
                            AssertionResult::shl_str(
                                AssertionResult::shl::<[i8; 3]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 3]>(
                                            AssertionResult::shl_str(
                                                AssertionResult::shl::<[i8; 12]>(
                                                    t.live(),
                                                    rt::literal(b"Expected: (\0"),
                                                ),
                                                &raw const expr1,
                                            ),
                                            rt::literal(b") \0"),
                                        ),
                                        &raw const op,
                                    ),
                                    rt::literal(b" (\0"),
                                ),
                                &raw const expr2,
                            ),
                            rt::literal(b"), actual: \0"),
                        ),
                        {
                            format_for_comparison_failure_message_mutrtcvoid::<*mut i8>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message::<
                        *mut i8,
                        *const *mut rt::c_void,
                        FormatForComparisonPtrI8<*mut rt::c_void>,
                        (),
                    >(t_3.p(), *val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_large_sampled_object(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<string>(
                        AssertionResult::shl::<[i8; 12]>(
                            AssertionResult::shl_str(
                                AssertionResult::shl::<[i8; 3]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 3]>(
                                            AssertionResult::shl_str(
                                                AssertionResult::shl::<[i8; 12]>(
                                                    t.live(),
                                                    rt::literal(b"Expected: (\0"),
                                                ),
                                                &raw const expr1,
                                            ),
                                            rt::literal(b") \0"),
                                        ),
                                        &raw const op,
                                    ),
                                    rt::literal(b" (\0"),
                                ),
                                &raw const expr2,
                            ),
                            rt::literal(b"), actual: \0"),
                        ),
                        {
                            format_for_comparison_failure_message_mutrtcvoid::<
                                BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
                            >(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_3::<
                        *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
                        *const *mut rt::c_void,
                    >(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_wasm_module(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const shared_ptr<WasmModule, *const WasmModule>,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<string>(
                        AssertionResult::shl::<[i8; 12]>(
                            AssertionResult::shl_str(
                                AssertionResult::shl::<[i8; 3]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 3]>(
                                            AssertionResult::shl_str(
                                                AssertionResult::shl::<[i8; 12]>(
                                                    t.live(),
                                                    rt::literal(b"Expected: (\0"),
                                                ),
                                                &raw const expr1,
                                            ),
                                            rt::literal(b") \0"),
                                        ),
                                        &raw const op,
                                    ),
                                    rt::literal(b" (\0"),
                                ),
                                &raw const expr2,
                            ),
                            rt::literal(b"), actual: \0"),
                        ),
                        {
                            format_for_comparison_failure_message_mutrtcvoid::<shared_ptr<WasmModule, *const WasmModule>>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_wasm_module(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_i32_unique_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const unique_ptr<i32, default_delete<i32>>,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<string>(
                        AssertionResult::shl::<[i8; 12]>(
                            AssertionResult::shl_str(
                                AssertionResult::shl::<[i8; 3]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 3]>(
                                            AssertionResult::shl_str(
                                                AssertionResult::shl::<[i8; 12]>(
                                                    t.live(),
                                                    rt::literal(b"Expected: (\0"),
                                                ),
                                                &raw const expr1,
                                            ),
                                            rt::literal(b") \0"),
                                        ),
                                        &raw const op,
                                    ),
                                    rt::literal(b" (\0"),
                                ),
                                &raw const expr2,
                            ),
                            rt::literal(b"), actual: \0"),
                        ),
                        {
                            format_for_comparison_failure_message_mutrtcvoid::<unique_ptr<i32, default_delete<i32>>>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_i32(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_i8_array(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const string,
    val2: *const [i8; 3],
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<string>(
                        AssertionResult::shl::<[i8; 12]>(
                            AssertionResult::shl_str(
                                AssertionResult::shl::<[i8; 3]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 3]>(
                                            AssertionResult::shl_str(
                                                AssertionResult::shl::<[i8; 12]>(
                                                    t.live(),
                                                    rt::literal(b"Expected: (\0"),
                                                ),
                                                &raw const expr1,
                                            ),
                                            rt::literal(b") \0"),
                                        ),
                                        &raw const op,
                                    ),
                                    rt::literal(b" (\0"),
                                ),
                                &raw const expr2,
                            ),
                            rt::literal(b"), actual: \0"),
                        ),
                        {
                            format_for_comparison_failure_message_3::<*const string, *const [i8; 3]>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_i8_array::<3, string, FormatForComparisonStr>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u8,
    val2: *const i32,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<string>(
                        AssertionResult::shl::<[i8; 12]>(
                            AssertionResult::shl_str(
                                AssertionResult::shl::<[i8; 3]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 3]>(
                                            AssertionResult::shl_str(
                                                AssertionResult::shl::<[i8; 12]>(
                                                    t.live(),
                                                    rt::literal(b"Expected: (\0"),
                                                ),
                                                &raw const expr1,
                                            ),
                                            rt::literal(b") \0"),
                                        ),
                                        &raw const op,
                                    ),
                                    rt::literal(b" (\0"),
                                ),
                                &raw const expr2,
                            ),
                            rt::literal(b"), actual: \0"),
                        ),
                        {
                            format_for_comparison_failure_message_u8::<i32>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_4::<i32, u8>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const f64,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<string>(
                        AssertionResult::shl::<[i8; 12]>(
                            AssertionResult::shl_str(
                                AssertionResult::shl::<[i8; 3]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 3]>(
                                            AssertionResult::shl_str(
                                                AssertionResult::shl::<[i8; 12]>(
                                                    t.live(),
                                                    rt::literal(b"Expected: (\0"),
                                                ),
                                                &raw const expr1,
                                            ),
                                            rt::literal(b") \0"),
                                        ),
                                        &raw const op,
                                    ),
                                    rt::literal(b" (\0"),
                                ),
                                &raw const expr2,
                            ),
                            rt::literal(b"), actual: \0"),
                        ),
                        {
                            format_for_comparison_failure_message_4::<usize, f64>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_f64::<usize>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

/// Implements the helper function for {ASSERT|EXPECT}_NE
pub unsafe fn cmp_helper_ne_bool(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const bool,
    val2: *const bool,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<bool, bool>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_i8_ptr_i8(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut i8,
    val2: *const *mut i8,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_5::<*mut i8, FormatForComparisonPtrI8<*mut i8>>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_string(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const [i8; 15],
    val2: *const string,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_str(val2, val1 as *const i8) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_string(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_str(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const i8,
    val2: *const *const i8,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_5::<*const i8, FormatForComparisonPtr<*const i8>>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_snapshot_source_scope_data(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const SnapshotSourceScopeData,
    val2: *const *const SnapshotSourceScopeData,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<*const SnapshotSourceScopeData, *const SnapshotSourceScopeData>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_compactable_g_ced_2(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut CompactableGCed,
    val2: *const BasicMemberCompactableGCed,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if ne_compactable_g_ced(*val1, val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_compactable_g_ced(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_void(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut GCed,
    val2: *const *const rt::c_void,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 as *const rt::c_void != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<*mut GCed, *const rt::c_void>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_age_table_age(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const AgeTableAge,
    val2: *const AgeTableAge,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<AgeTableAge, AgeTableAge>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const i32,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<i32, i32>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const isize,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<isize, isize>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_memory_range(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const __wrap_iter<*mut MemoryRange>,
    val2: *const __wrap_iter<*mut MemoryRange>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_wrap_iter::<MemoryRange>(*val1, *val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<__wrap_iter<*mut MemoryRange>, __wrap_iter<*mut MemoryRange>>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_job_state(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const AtomicJobState,
    val2: *const JobState,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if __atomic_base::<JobState, __cxx_atomic_base_impl<JobState>>::to_job_state(
        val1 as *const __atomic_base<JobState, __cxx_atomic_base_impl<JobState>>,
    ) != *val2
    {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<AtomicJobState, JobState>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_i8_ptr_mutrtcvoid(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut i8,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_i8_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_large_sampled_object(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::to_large_sampled_object_ptr(val2).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_large_sampled_object(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_wasm_module(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const shared_ptr<WasmModule, *const WasmModule>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_x_const::<WasmModule>(*val2, std::ptr::null_mut::<rt::c_void>()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_wasm_module(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_i32_unique_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const unique_ptr<i32, default_delete<i32>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_unique_ptr::<i32, default_delete<i32>>(*val2, std::ptr::null_mut::<rt::c_void>()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_i32_unique_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_stack_slot(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const StackSlot,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !platform::eq(*val2, std::ptr::null_mut::<rt::c_void>()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_mutrtcvoid::<StackSlot>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_fn(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const Option<unsafe fn(*mut rt::c_void)>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val2).is_some() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_mutrtcvoid::<Option<unsafe fn(*mut rt::c_void)>>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_i8_array(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const string,
    val2: *const [i8; 3],
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_str(val1, val2 as *const i8) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_i8_array(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_mutrtcvoid(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const unique_ptr<PropertyIterator, default_delete<PropertyIterator>>,
    val2: *const *mut rt::c_void,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_unique_ptr::<PropertyIterator, default_delete<PropertyIterator>>(*val1, std::ptr::null_mut::<rt::c_void>()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_unique_ptr::<PropertyIterator, default_delete<PropertyIterator>>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u32, u32>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_usize_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const usize,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 as usize != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u32, usize>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_u32_2(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != rt::load_volatile(val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_6::<u32>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_u32_3(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const u32,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 as usize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<usize, u32>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<usize, usize>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_usize_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != rt::load_volatile(val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_6::<usize>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_u16(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const u16,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u16, u16>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_object(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TracedReference<Object>,
    val2: *const Local<Object>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if ne((*val1).base.base, val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<TracedReference<Object>, Local<Object>>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_flags1(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Flags1,
    val2: *const Flags1,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).ne(*val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<Flags1, Flags1>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_time_delta(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TimeDelta,
    val2: *const TimeDelta,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val1).eq(*val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<TimeDelta, TimeDelta>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_i32_unique_array(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const UniqueArray<i32>,
    val2: *const UniqueArray<i32>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !unique_array::eq::<i32>(val1, val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<UniqueArray<i32>, UniqueArray<i32>>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_segment_base(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const SegmentedTableBaseSegmentBase,
    val2: *const SegmentedTableBaseSegmentBase,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).ne(*val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<SegmentedTableBaseSegmentBase, SegmentedTableBaseSegmentBase>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_heap_object(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TaggedHeapObject,
    val2: *const TaggedHeapObject,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).base.ne((*val2).base) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<TaggedHeapObject, TaggedHeapObject>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_map(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Tagged<Map>,
    val2: *const TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).base.base.ne((*val2).base.base.base) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<Tagged<Map>, TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_addressing_mode(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const AddressingMode,
    val2: *const AddressingMode,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4::<AddressingMode, AddressingMode>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_deoptimize_parameters(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const DeoptimizeParameters,
    val2: *const DeoptimizeParameters,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if common_operator::ne(*val1, *val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4::<DeoptimizeParameters, DeoptimizeParameters>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_frame_state_info(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const FrameStateInfo,
    val2: *const FrameStateInfo,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if frame_states::ne(val1, val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4::<FrameStateInfo, FrameStateInfo>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_instruction_operand_kind(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const InstructionOperandKind,
    val2: *const InstructionOperandKind,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<InstructionOperandKind, InstructionOperandKind>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_wasm_type_check_config(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const WasmTypeCheckConfig,
    val2: *const WasmTypeCheckConfig,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !wasm_compiler_definitions::eq(*val1, *val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4::<WasmTypeCheckConfig, WasmTypeCheckConfig>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_block_index(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const BlockIndex,
    val2: *const BlockIndex,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).ne(*val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<BlockIndex, BlockIndex>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_const_iterator(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const KnaMapIteratorI32,
    val2: *const KnaMapConstIteratorI32KnaMap,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).ne::<5>(val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<KnaMapIteratorI32, KnaMapConstIteratorI32KnaMap>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_compactable_g_ced(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut unified_heap_snapshot_unittest::CompactableGCed,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 as *mut rt::c_void {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<*mut rt::c_void, *mut unified_heap_snapshot_unittest::CompactableGCed>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_LE
pub unsafe fn cmp_helper_le_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const f64,
    val2: *const f64,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<f64, f64>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn cmp_helper_le_i32_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<i32, i32>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn cmp_helper_le_i32_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const isize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 as isize <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<i32, isize>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn cmp_helper_le_u8(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u8,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 as i32 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_i32(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn cmp_helper_le_u32_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u32, u32>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn cmp_helper_le_u32_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 as usize <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u32, usize>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn cmp_helper_le_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<usize, usize>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn cmp_helper_le_u16_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 as usize <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u16, usize>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn cmp_helper_le_u16_u16(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const u16,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u16, u16>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn cmp_helper_le_time_delta(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TimeDelta,
    val2: *const TimeDelta,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if le_2((*val1).cmp(*val2), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<TimeDelta, TimeDelta>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn cmp_helper_le_instance_type(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const InstanceType,
    val2: *const InstanceType,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<InstanceType, InstanceType>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn cmp_helper_le_void(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const StackSlot,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if le_cmp_unspecified_param(CmpUnspecifiedParam { _empty: 0 }, cmp(*val2, *val1)) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<*mut rt::c_void, StackSlot>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_LT
pub unsafe fn cmp_helper_lt_void(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const rt::c_void,
    val2: *const *const rt::c_void,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<*const rt::c_void, *const rt::c_void>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_stack_slot(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const rt::c_void,
    val2: *const StackSlot,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < (*val2).to_void_ptr() as *const rt::c_void {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<*const rt::c_void, StackSlot>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_gc_info(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const [GCInfo; 0],
    val2: *const [GCInfo; 0],
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (val1 as *const GCInfo) < val2 as *const GCInfo {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4::<[GCInfo; 0], [GCInfo; 0]>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const f64,
    val2: *const f64,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<f64, f64>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<i32, i32>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_isize_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const isize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (*val1 as isize) < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<i32, isize>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_isize_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const isize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<isize, isize>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_isize_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const isize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (*val1 as isize) < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u32, isize>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_u32_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u32, u32>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_usize_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (*val1 as usize) < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u32, usize>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_u32_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 as usize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<usize, u32>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_usize_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<usize, usize>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_time_delta(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TimeDelta,
    val2: *const TimeDelta,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if lt_strong_ordering_2((*val1).cmp(*val2), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<TimeDelta, TimeDelta>(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn cmp_helper_lt_segment_base(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const SegmentedTableBaseSegmentBase,
    val2: *const SegmentedTableBaseSegmentBase,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (*val1).lt(*val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<SegmentedTableBaseSegmentBase, SegmentedTableBaseSegmentBase>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"<".as_ptr(),
        );
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_GE
pub unsafe fn cmp_helper_ge_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const f64,
    val2: *const f64,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<f64, f64>(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ge_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<i32, i32>(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ge_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 as isize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<isize, i32>(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ge_u8(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u8,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 as i32 >= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_i32(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ge_u32_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u32, u32>(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ge_u32_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 as usize >= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u32, usize>(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ge_usize_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 as usize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<usize, u32>(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ge_usize_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<usize, usize>(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ge_time_delta(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TimeDelta,
    val2: *const TimeDelta,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if ge((*val1).cmp(*val2), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<TimeDelta, TimeDelta>(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ge_time_ticks(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TimeTicks,
    val2: *const TimeTicks,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if ge((*val1).base.cmp((*val2).base), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<TimeTicks, TimeTicks>(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ge_void(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const StackSlot,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if ge_cmp_unspecified_param(CmpUnspecifiedParam { _empty: 0 }, cmp(*val2, *val1)) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<*mut rt::c_void, StackSlot>(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_GT
pub unsafe fn cmp_helper_gt_stack_slot(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const rt::c_void,
    val2: *const StackSlot,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > (*val2).to_void_ptr() as *const rt::c_void {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<*const rt::c_void, StackSlot>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const f64,
    val2: *const f64,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2::<f64, f64>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<i32, i32>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_isize_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 as isize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<isize, i32>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_isize_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const isize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<isize, isize>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_u32_2(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u32, u32>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_usize_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const f64,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 as f64 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_f64(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_usize_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 as usize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<usize, u32>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_usize_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<usize, usize>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 as u32 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u16, u32>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_u16(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const u16,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<u16, u16>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_gc_epoch(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const GCEpoch,
    val2: *const GCEpoch,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if gt_strong_ordering_2(strong_alias::cmp(*val1, *val2), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4::<GCEpoch, GCEpoch>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_thread_ticks(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const ThreadTicks,
    val2: *const ThreadTicks,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if gt_strong_ordering_2((*val1).base.cmp((*val2).base), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<ThreadTicks, ThreadTicks>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_time(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Time,
    val2: *const Time,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if gt_strong_ordering_2((*val1).base.cmp((*val2).base), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4::<Time, Time>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn cmp_helper_gt_time_delta(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TimeDelta,
    val2: *const TimeDelta,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if gt_strong_ordering_2((*val1).cmp(*val2), CmpUnspecifiedParam { _empty: 0 }) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<TimeDelta, TimeDelta>(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

/// Helper template function for comparing floating-points.
///
/// Template parameter:
///
///   RawType: the raw floating-point type (either float or double)
///
/// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
pub unsafe fn cmp_helper_floating_point_eq(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs_value: f32,
    rhs_value: f32,
) {
    let lhs = Float::new(lhs_value);
    let rhs = Float::new(rhs_value);
    if lhs.almost_equals(&raw const rhs) {
        assertion_success(ret);
        return;
    }
    rt::object!(lhs_ss = stringstream::construct());
    ios_base::precision_with_prec(rt::virtual_base::<stringstream, ios_base>(lhs_ss, -3), (6i32 + 2) as isize);
    ostream::shl_f32((lhs_ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, lhs_value);
    rt::object!(rhs_ss = stringstream::construct());
    ios_base::precision_with_prec(rt::virtual_base::<stringstream, ios_base>(rhs_ss, -3), (6i32 + 2) as isize);
    ostream::shl_f32((rhs_ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, rhs_value);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        string_stream_to_string(t.p(), lhs_ss);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                string_stream_to_string(t_2.p(), rhs_ss);
                t_2.live()
            },
            false,
        );
    }
}

impl WithParamInterface<i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_I32_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// The current parameter value. Is also available in the test fixture's
    /// constructor.
    #[inline]
    pub unsafe fn get_param() -> *const i32 {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_I32.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_I32.p()
    }

    /// Sets parameter value. The caller is responsible for making sure the value
    /// remains alive and unchanged throughout the current test.
    #[inline]
    pub unsafe fn set_param(parameter: *const i32) { *WITH_PARAM_INTERFACE_PARAMETER_I32.p() = parameter; }
}

impl WithParamInterface<path> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_PATH_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const path {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_PATH.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_PATH.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const path) { *WITH_PARAM_INTERFACE_PARAMETER_PATH.p() = parameter; }
}

impl WithParamInterface<TupleBoolBool> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_BOOL_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const TupleBoolBool {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_BOOL.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_BOOL.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const TupleBoolBool) { *WITH_PARAM_INTERFACE_PARAMETER_BOOL.p() = parameter; }
}

impl WithParamInterface<TupleI32TestCaseData> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_I32_TUPLE_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const TupleI32TestCaseData {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_I32_TUPLE.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_I32_TUPLE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const TupleI32TestCaseData) {
        *WITH_PARAM_INTERFACE_PARAMETER_I32_TUPLE.p() = parameter;
    }
}

impl WithParamInterface<TupleMachineRepresentationMachineRepresentation> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: rt::table!(WITH_PARAM_INTERFACE_MACHINE_REPRESENTATION_MACHINE_REPRESENTATION_VTABLE),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const TupleMachineRepresentationMachineRepresentation {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const TupleMachineRepresentationMachineRepresentation) {
        *WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION.p() = parameter;
    }
}

impl WithParamInterface<TupleMachineRepresentationMachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: rt::table!(WITH_PARAM_INTERFACE_MACHINE_REPRESENTATION_MACHINE_TYPE_VTABLE),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const TupleMachineRepresentationMachineType {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION_2.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION_2.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const TupleMachineRepresentationMachineType) {
        *WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION_2.p() = parameter;
    }
}

impl WithParamInterface<TupleParameterType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_PARAMETER_TYPE_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const TupleParameterType {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_PARAMETER_TYPE.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_PARAMETER_TYPE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const TupleParameterType) {
        *WITH_PARAM_INTERFACE_PARAMETER_PARAMETER_TYPE.p() = parameter;
    }
}

impl WithParamInterface<tuple<ValueType, bool, SharedFlag>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_VALUE_TYPE_BOOL_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const tuple<ValueType, bool, SharedFlag> {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const tuple<ValueType, bool, SharedFlag>) {
        *WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE.p() = parameter;
    }
}

impl WithParamInterface<TupleValueTypeSharedFlagSharedFlagTag> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_VALUE_TYPE_SHARED_FLAG_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const TupleValueTypeSharedFlagSharedFlagTag {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE_2.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE_2.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const TupleValueTypeSharedFlagSharedFlagTag) {
        *WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE_2.p() = parameter;
    }
}

impl WithParamInterface<FlagAndName> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_FLAG_AND_NAME_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const FlagAndName {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_FLAG_AND_NAME.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_FLAG_AND_NAME.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const FlagAndName) {
        *WITH_PARAM_INTERFACE_PARAMETER_FLAG_AND_NAME.p() = parameter;
    }
}

impl WithParamInterface<MachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_MACHINE_TYPE_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const MachineType {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_MACHINE_TYPE.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_MACHINE_TYPE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const MachineType) {
        *WITH_PARAM_INTERFACE_PARAMETER_MACHINE_TYPE.p() = parameter;
    }
}

impl WithParamInterface<MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: rt::table!(WITH_PARAM_INTERFACE_MICROTASK_QUEUE_TEST_CONFIG_VTABLE),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const MicrotaskQueueTestConfig {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_MICROTASK_QUEUE_TEST_CONFIG.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_MICROTASK_QUEUE_TEST_CONFIG.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const MicrotaskQueueTestConfig) {
        *WITH_PARAM_INTERFACE_PARAMETER_MICROTASK_QUEUE_TEST_CONFIG.p() = parameter;
    }
}

impl WithParamInterface<FunctionId> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_FUNCTION_ID_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const FunctionId {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_FUNCTION_ID.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_FUNCTION_ID.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const FunctionId) {
        *WITH_PARAM_INTERFACE_PARAMETER_FUNCTION_ID.p() = parameter;
    }
}

impl WithParamInterface<ElementAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_ELEMENT_ACCESS_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const ElementAccess {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_ELEMENT_ACCESS.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_ELEMENT_ACCESS.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const ElementAccess) {
        *WITH_PARAM_INTERFACE_PARAMETER_ELEMENT_ACCESS.p() = parameter;
    }
}

impl WithParamInterface<SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_SHARED_OPERATOR_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const SharedOperator {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const SharedOperator) {
        *WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR.p() = parameter;
    }
}

impl WithParamInterface<js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_SHARED_OPERATOR_2_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const js_operator_unittest::SharedOperator {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR_2.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR_2.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const js_operator_unittest::SharedOperator) {
        *WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR_2.p() = parameter;
    }
}

impl WithParamInterface<PureOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_PURE_OPERATOR_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const PureOperator {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_PURE_OPERATOR.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_PURE_OPERATOR.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const PureOperator) {
        *WITH_PARAM_INTERFACE_PARAMETER_PURE_OPERATOR.p() = parameter;
    }
}

impl WithParamInterface<BinaryOperation> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_BINARY_OPERATION_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const BinaryOperation {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_BINARY_OPERATION.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_BINARY_OPERATION.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const BinaryOperation) {
        *WITH_PARAM_INTERFACE_PARAMETER_BINARY_OPERATION.p() = parameter;
    }
}

impl WithParamInterface<LoadWithToInt64Extension> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: rt::table!(WITH_PARAM_INTERFACE_LOAD_WITH_TO_INT64_EXTENSION_VTABLE),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const LoadWithToInt64Extension {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_LOAD_WITH_TO_INT64_EXTENSION.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_LOAD_WITH_TO_INT64_EXTENSION.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const LoadWithToInt64Extension) {
        *WITH_PARAM_INTERFACE_PARAMETER_LOAD_WITH_TO_INT64_EXTENSION.p() = parameter;
    }
}

impl WithParamInterface<MachInst2> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_MACH_INST2_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const MachInst2 {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_MACH_INST2.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_MACH_INST2.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const MachInst2) { *WITH_PARAM_INTERFACE_PARAMETER_MACH_INST2.p() = parameter; }
}

impl WithParamInterface<MemoryAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_MEMORY_ACCESS_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const MemoryAccess {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_MEMORY_ACCESS.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_MEMORY_ACCESS.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const MemoryAccess) {
        *WITH_PARAM_INTERFACE_PARAMETER_MEMORY_ACCESS.p() = parameter;
    }
}

impl WithParamInterface<AddOrSub128> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_ADD_OR_SUB128_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const AddOrSub128 {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_ADD_OR_SUB128.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_ADD_OR_SUB128.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const AddOrSub128) {
        *WITH_PARAM_INTERFACE_PARAMETER_ADD_OR_SUB128.p() = parameter;
    }
}

impl WithParamInterface<ArchShuffle> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_ARCH_SHUFFLE_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const ArchShuffle {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_ARCH_SHUFFLE.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_ARCH_SHUFFLE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const ArchShuffle) {
        *WITH_PARAM_INTERFACE_PARAMETER_ARCH_SHUFFLE.p() = parameter;
    }
}

impl WithParamInterface<BoundedLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_BOUNDED_LOOP_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const BoundedLoop {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_LOOP.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_LOOP.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const BoundedLoop) {
        *WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_LOOP.p() = parameter;
    }
}

impl WithParamInterface<BoundedPartialLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_BOUNDED_PARTIAL_LOOP_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const BoundedPartialLoop {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_PARTIAL_LOOP.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_PARTIAL_LOOP.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const BoundedPartialLoop) {
        *WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_PARTIAL_LOOP.p() = parameter;
    }
}

impl WithParamInterface<OverflowBinopOp> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_OVERFLOW_BINOP_OP_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const OverflowBinopOp {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_OVERFLOW_BINOP_OP.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_OVERFLOW_BINOP_OP.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const OverflowBinopOp) {
        *WITH_PARAM_INTERFACE_PARAMETER_OVERFLOW_BINOP_OP.p() = parameter;
    }
}

impl WithParamInterface<ShuffleWithZeroInput> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_SHUFFLE_WITH_ZERO_INPUT_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const ShuffleWithZeroInput {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_SHUFFLE_WITH_ZERO_INPUT.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_SHUFFLE_WITH_ZERO_INPUT.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const ShuffleWithZeroInput) {
        *WITH_PARAM_INTERFACE_PARAMETER_SHUFFLE_WITH_ZERO_INPUT.p() = parameter;
    }
}

impl WithParamInterface<SwizzleConstants> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_SWIZZLE_CONSTANTS_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const SwizzleConstants {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_SWIZZLE_CONSTANTS.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_SWIZZLE_CONSTANTS.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const SwizzleConstants) {
        *WITH_PARAM_INTERFACE_PARAMETER_SWIZZLE_CONSTANTS.p() = parameter;
    }
}

impl WithParamInterface<AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_ADDRESS_TYPE_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const AddressType {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_ADDRESS_TYPE.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_ADDRESS_TYPE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const AddressType) {
        *WITH_PARAM_INTERFACE_PARAMETER_ADDRESS_TYPE.p() = parameter;
    }
}

impl WithParamInterface<CompileType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_COMPILE_TYPE_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const CompileType {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_COMPILE_TYPE.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_COMPILE_TYPE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const CompileType) {
        *WITH_PARAM_INTERFACE_PARAMETER_COMPILE_TYPE.p() = parameter;
    }
}

impl WithParamInterface<TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(WITH_PARAM_INTERFACE_TRAP_HANDLER_STYLE_VTABLE), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_param() -> *const TrapHandlerStyle {
        if !is_true(!(*WITH_PARAM_INTERFACE_PARAMETER_TRAP_HANDLER_STYLE.p()).is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                print_str(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"Condition parameter_ != nullptr failed. ".as_ptr()),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WITH_PARAM_INTERFACE_PARAMETER_TRAP_HANDLER_STYLE.p()
    }

    #[inline]
    pub unsafe fn set_param(parameter: *const TrapHandlerStyle) {
        *WITH_PARAM_INTERFACE_PARAMETER_TRAP_HANDLER_STYLE.p() = parameter;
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
// Values(), values_in(), bool(), Combine(), and ConvertGenerator<T>().
//
// class FooTest : public ::testing::TestWithParam<int> {
//  protected:
//   FooTest() {
//     // Can use GetParam() here.
//   }
//   ~FooTest() override {
//     // Can use GetParam() here.
//   }
//   void SetUp() override {
//     // Can use GetParam() here.
//   }
//   void TearDown override {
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
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: WithParamInterface::<i32>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_PATH_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<path>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<path> {
            destroy: WithParamInterface::<path>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<path>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_BOOL_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<TupleBoolBool>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<TupleBoolBool> {
            destroy: WithParamInterface::<TupleBoolBool>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<TupleBoolBool>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_I32_TUPLE_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<TupleI32TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<TupleI32TestCaseData> {
        destroy: WithParamInterface::<TupleI32TestCaseData>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<TupleI32TestCaseData>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_MACHINE_REPRESENTATION_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineRepresentation> {
        destroy: WithParamInterface::<TupleMachineRepresentationMachineRepresentation>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<TupleMachineRepresentationMachineRepresentation>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_MACHINE_REPRESENTATION_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineType> {
        destroy: WithParamInterface::<TupleMachineRepresentationMachineType>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<TupleMachineRepresentationMachineType>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_PARAMETER_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<TupleParameterType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<TupleParameterType> {
        destroy: WithParamInterface::<TupleParameterType>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<TupleParameterType>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_VALUE_TYPE_BOOL_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<tuple<ValueType, bool, SharedFlag>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<tuple<ValueType, bool, SharedFlag>> {
        destroy: WithParamInterface::<tuple<ValueType, bool, SharedFlag>>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<tuple<ValueType, bool, SharedFlag>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_VALUE_TYPE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<TupleValueTypeSharedFlagSharedFlagTag>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<TupleValueTypeSharedFlagSharedFlagTag> {
        destroy: WithParamInterface::<TupleValueTypeSharedFlagSharedFlagTag>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<TupleValueTypeSharedFlagSharedFlagTag>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_FLAG_AND_NAME_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<FlagAndName>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<FlagAndName> {
            destroy: WithParamInterface::<FlagAndName>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<FlagAndName>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_MACHINE_TYPE_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<MachineType> {
            destroy: WithParamInterface::<MachineType>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<MachineType>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_MICROTASK_QUEUE_TEST_CONFIG_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
        destroy: WithParamInterface::<MicrotaskQueueTestConfig>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<MicrotaskQueueTestConfig>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_FUNCTION_ID_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<FunctionId>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<FunctionId> {
            destroy: WithParamInterface::<FunctionId>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<FunctionId>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_ELEMENT_ACCESS_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<ElementAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<ElementAccess> {
        destroy: WithParamInterface::<ElementAccess>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<ElementAccess>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_SHARED_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<SharedOperator> {
        destroy: WithParamInterface::<SharedOperator>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<SharedOperator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_SHARED_OPERATOR_2_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<js_operator_unittest::SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<js_operator_unittest::SharedOperator> {
        destroy: WithParamInterface::<js_operator_unittest::SharedOperator>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<js_operator_unittest::SharedOperator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_PURE_OPERATOR_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<PureOperator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<PureOperator> {
            destroy: WithParamInterface::<PureOperator>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<PureOperator>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_BINARY_OPERATION_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<BinaryOperation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<BinaryOperation> {
        destroy: WithParamInterface::<BinaryOperation>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<BinaryOperation>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_LOAD_WITH_TO_INT64_EXTENSION_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<LoadWithToInt64Extension>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<LoadWithToInt64Extension> {
        destroy: WithParamInterface::<LoadWithToInt64Extension>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<LoadWithToInt64Extension>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_MACH_INST2_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<MachInst2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<MachInst2> {
            destroy: WithParamInterface::<MachInst2>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<MachInst2>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_MEMORY_ACCESS_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<MemoryAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<MemoryAccess> {
            destroy: WithParamInterface::<MemoryAccess>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<MemoryAccess>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_ADD_OR_SUB128_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<AddOrSub128>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<AddOrSub128> {
            destroy: WithParamInterface::<AddOrSub128>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<AddOrSub128>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_ARCH_SHUFFLE_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<ArchShuffle>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<ArchShuffle> {
            destroy: WithParamInterface::<ArchShuffle>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<ArchShuffle>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_BOUNDED_LOOP_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<BoundedLoop>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedLoop> {
            destroy: WithParamInterface::<BoundedLoop>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<BoundedLoop>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_BOUNDED_PARTIAL_LOOP_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<BoundedPartialLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<BoundedPartialLoop> {
        destroy: WithParamInterface::<BoundedPartialLoop>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<BoundedPartialLoop>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_OVERFLOW_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<OverflowBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<OverflowBinopOp> {
        destroy: WithParamInterface::<OverflowBinopOp>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<OverflowBinopOp>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_SHUFFLE_WITH_ZERO_INPUT_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<ShuffleWithZeroInput>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<ShuffleWithZeroInput> {
        destroy: WithParamInterface::<ShuffleWithZeroInput>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<ShuffleWithZeroInput>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_SWIZZLE_CONSTANTS_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<SwizzleConstants>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<SwizzleConstants> {
        destroy: WithParamInterface::<SwizzleConstants>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<SwizzleConstants>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_ADDRESS_TYPE_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<AddressType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<AddressType> {
            destroy: WithParamInterface::<AddressType>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<AddressType>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_COMPILE_TYPE_VTABLE: rt::Const<(rt::VTable<WithParamInterfaceVtable<CompileType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: WithParamInterface::<CompileType>::destroy,
            delete: |p0| unsafe {
                WithParamInterface::<CompileType>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WITH_PARAM_INTERFACE_TRAP_HANDLER_STYLE_VTABLE: rt::Const<(
    rt::VTable<WithParamInterfaceVtable<TrapHandlerStyle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterfaceVtable::<TrapHandlerStyle> {
        destroy: WithParamInterface::<TrapHandlerStyle>::destroy,
        delete: |p0| unsafe {
            WithParamInterface::<TrapHandlerStyle>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static WITH_PARAM_INTERFACE_PARAMETER_I32: rt::Global<*const i32> = rt::Global::new(std::ptr::null::<i32>());

pub static WITH_PARAM_INTERFACE_PARAMETER_PATH: rt::Global<*const path> = rt::Global::new(std::ptr::null::<path>());

pub static WITH_PARAM_INTERFACE_PARAMETER_BOOL: rt::Global<*const TupleBoolBool> =
    rt::Global::new(std::ptr::null::<TupleBoolBool>());

pub static WITH_PARAM_INTERFACE_PARAMETER_I32_TUPLE: rt::Global<*const TupleI32TestCaseData> =
    rt::Global::new(std::ptr::null::<TupleI32TestCaseData>());

pub static WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION: rt::Global<
    *const TupleMachineRepresentationMachineRepresentation,
> = rt::Global::new(std::ptr::null::<TupleMachineRepresentationMachineRepresentation>());

pub static WITH_PARAM_INTERFACE_PARAMETER_MACHINE_REPRESENTATION_2: rt::Global<
    *const TupleMachineRepresentationMachineType,
> = rt::Global::new(std::ptr::null::<TupleMachineRepresentationMachineType>());

pub static WITH_PARAM_INTERFACE_PARAMETER_PARAMETER_TYPE: rt::Global<*const TupleParameterType> =
    rt::Global::new(std::ptr::null::<TupleParameterType>());

pub static WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE: rt::Global<*const tuple<ValueType, bool, SharedFlag>> =
    rt::Global::new(std::ptr::null::<tuple<ValueType, bool, SharedFlag>>());

pub static WITH_PARAM_INTERFACE_PARAMETER_VALUE_TYPE_2: rt::Global<*const TupleValueTypeSharedFlagSharedFlagTag> =
    rt::Global::new(std::ptr::null::<TupleValueTypeSharedFlagSharedFlagTag>());

pub static WITH_PARAM_INTERFACE_PARAMETER_FLAG_AND_NAME: rt::Global<*const FlagAndName> =
    rt::Global::new(std::ptr::null::<FlagAndName>());

pub static WITH_PARAM_INTERFACE_PARAMETER_MACHINE_TYPE: rt::Global<*const MachineType> =
    rt::Global::new(std::ptr::null::<MachineType>());

pub static WITH_PARAM_INTERFACE_PARAMETER_MICROTASK_QUEUE_TEST_CONFIG: rt::Global<*const MicrotaskQueueTestConfig> =
    rt::Global::new(std::ptr::null::<MicrotaskQueueTestConfig>());

pub static WITH_PARAM_INTERFACE_PARAMETER_FUNCTION_ID: rt::Global<*const FunctionId> =
    rt::Global::new(std::ptr::null::<FunctionId>());

pub static WITH_PARAM_INTERFACE_PARAMETER_ELEMENT_ACCESS: rt::Global<*const ElementAccess> =
    rt::Global::new(std::ptr::null::<ElementAccess>());

pub static WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR: rt::Global<*const SharedOperator> =
    rt::Global::new(std::ptr::null::<SharedOperator>());

pub static WITH_PARAM_INTERFACE_PARAMETER_SHARED_OPERATOR_2: rt::Global<*const js_operator_unittest::SharedOperator> =
    rt::Global::new(std::ptr::null::<js_operator_unittest::SharedOperator>());

pub static WITH_PARAM_INTERFACE_PARAMETER_PURE_OPERATOR: rt::Global<*const PureOperator> =
    rt::Global::new(std::ptr::null::<PureOperator>());

pub static WITH_PARAM_INTERFACE_PARAMETER_BINARY_OPERATION: rt::Global<*const BinaryOperation> =
    rt::Global::new(std::ptr::null::<BinaryOperation>());

pub static WITH_PARAM_INTERFACE_PARAMETER_LOAD_WITH_TO_INT64_EXTENSION: rt::Global<*const LoadWithToInt64Extension> =
    rt::Global::new(std::ptr::null::<LoadWithToInt64Extension>());

pub static WITH_PARAM_INTERFACE_PARAMETER_MACH_INST2: rt::Global<*const MachInst2> =
    rt::Global::new(std::ptr::null::<MachInst2>());

pub static WITH_PARAM_INTERFACE_PARAMETER_MEMORY_ACCESS: rt::Global<*const MemoryAccess> =
    rt::Global::new(std::ptr::null::<MemoryAccess>());

pub static WITH_PARAM_INTERFACE_PARAMETER_ADD_OR_SUB128: rt::Global<*const AddOrSub128> =
    rt::Global::new(std::ptr::null::<AddOrSub128>());

pub static WITH_PARAM_INTERFACE_PARAMETER_ARCH_SHUFFLE: rt::Global<*const ArchShuffle> =
    rt::Global::new(std::ptr::null::<ArchShuffle>());

pub static WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_LOOP: rt::Global<*const BoundedLoop> =
    rt::Global::new(std::ptr::null::<BoundedLoop>());

pub static WITH_PARAM_INTERFACE_PARAMETER_BOUNDED_PARTIAL_LOOP: rt::Global<*const BoundedPartialLoop> =
    rt::Global::new(std::ptr::null::<BoundedPartialLoop>());

pub static WITH_PARAM_INTERFACE_PARAMETER_OVERFLOW_BINOP_OP: rt::Global<*const OverflowBinopOp> =
    rt::Global::new(std::ptr::null::<OverflowBinopOp>());

pub static WITH_PARAM_INTERFACE_PARAMETER_SHUFFLE_WITH_ZERO_INPUT: rt::Global<*const ShuffleWithZeroInput> =
    rt::Global::new(std::ptr::null::<ShuffleWithZeroInput>());

pub static WITH_PARAM_INTERFACE_PARAMETER_SWIZZLE_CONSTANTS: rt::Global<*const SwizzleConstants> =
    rt::Global::new(std::ptr::null::<SwizzleConstants>());

pub static WITH_PARAM_INTERFACE_PARAMETER_ADDRESS_TYPE: rt::Global<*const AddressType> =
    rt::Global::new(std::ptr::null::<AddressType>());

pub static WITH_PARAM_INTERFACE_PARAMETER_COMPILE_TYPE: rt::Global<*const CompileType> =
    rt::Global::new(std::ptr::null::<CompileType>());

pub static WITH_PARAM_INTERFACE_PARAMETER_TRAP_HANDLER_STYLE: rt::Global<*const TrapHandlerStyle> =
    rt::Global::new(std::ptr::null::<TrapHandlerStyle>());

impl TestWithParam<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base_with_param_interface = WithParamInterface::<i32>::new();
        (*this).base_test.vptr = rt::table!(TEST_WITH_PARAM_I32_VTABLE);
        (*this).base_with_param_interface.vptr = rt::table!(TEST_WITH_PARAM_I32_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface::<i32>::destroy(&raw mut (*this).base_with_param_interface);
        Test::destroy(this as *mut Test);
    }
}

impl TestWithParam<tuple<ValueType, bool, SharedFlag>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base_with_param_interface = WithParamInterface::<tuple<ValueType, bool, SharedFlag>>::new();
        (*this).base_test.vptr = rt::table!(TEST_WITH_PARAM_VALUE_TYPE_BOOL_VTABLE);
        (*this).base_with_param_interface.vptr = rt::table!(TEST_WITH_PARAM_VALUE_TYPE_BOOL_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface::<tuple<ValueType, bool, SharedFlag>>::destroy(&raw mut (*this).base_with_param_interface);
        Test::destroy(this as *mut Test);
    }
}

impl TestWithParam<TupleValueTypeSharedFlagSharedFlagTag> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base_with_param_interface = WithParamInterface::<TupleValueTypeSharedFlagSharedFlagTag>::new();
        (*this).base_test.vptr = rt::table!(TEST_WITH_PARAM_VALUE_TYPE_SHARED_FLAG_VTABLE);
        (*this).base_with_param_interface.vptr = rt::table!(TEST_WITH_PARAM_VALUE_TYPE_SHARED_FLAG_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface::<TupleValueTypeSharedFlagSharedFlagTag>::destroy(
            &raw mut (*this).base_with_param_interface,
        );
        Test::destroy(this as *mut Test);
    }
}

impl TestWithParam<FlagAndName> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base_with_param_interface = WithParamInterface::<FlagAndName>::new();
        (*this).base_test.vptr = rt::table!(TEST_WITH_PARAM_FLAG_AND_NAME_VTABLE);
        (*this).base_with_param_interface.vptr = rt::table!(TEST_WITH_PARAM_FLAG_AND_NAME_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface::<FlagAndName>::destroy(&raw mut (*this).base_with_param_interface);
        Test::destroy(this as *mut Test);
    }
}

impl TestWithParam<AddressType> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base_with_param_interface = WithParamInterface::<AddressType>::new();
        (*this).base_test.vptr = rt::table!(TEST_WITH_PARAM_ADDRESS_TYPE_VTABLE);
        (*this).base_with_param_interface.vptr = rt::table!(TEST_WITH_PARAM_ADDRESS_TYPE_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface::<AddressType>::destroy(&raw mut (*this).base_with_param_interface);
        Test::destroy(this as *mut Test);
    }
}

impl TestWithParam<CompileType> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base_with_param_interface = WithParamInterface::<CompileType>::new();
        (*this).base_test.vptr = rt::table!(TEST_WITH_PARAM_COMPILE_TYPE_VTABLE);
        (*this).base_with_param_interface.vptr = rt::table!(TEST_WITH_PARAM_COMPILE_TYPE_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface::<CompileType>::destroy(&raw mut (*this).base_with_param_interface);
        Test::destroy(this as *mut Test);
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
        type_info: std::ptr::null(),
        slots: TestWithParamVtable::<i32> {
            destroy: TestWithParam::<i32>::destroy,
            delete: |p0| unsafe {
                TestWithParam::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestWithParam<i32>, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                TestWithParam::<i32>::destroy(
                    (p0 as *mut u8).sub(offset_of!(TestWithParam<i32>, base_with_param_interface))
                        as *mut TestWithParam<i32>,
                )
            },
            delete: |p0| unsafe {
                TestWithParam::<i32>::destroy(
                    (p0 as *mut u8).sub(offset_of!(TestWithParam<i32>, base_with_param_interface))
                        as *mut TestWithParam<i32>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(TestWithParam<i32>, base_with_param_interface)) as *mut rt::c_void
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TEST_WITH_PARAM_VALUE_TYPE_BOOL_VTABLE: rt::Const<(
    rt::VTable<TestWithParamVtable<tuple<ValueType, bool, SharedFlag>>>,
    rt::VTable<WithParamInterfaceVtable<tuple<ValueType, bool, SharedFlag>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithParamVtable::<tuple<ValueType, bool, SharedFlag>> {
            destroy: TestWithParam::<tuple<ValueType, bool, SharedFlag>>::destroy,
            delete: |p0| unsafe {
                TestWithParam::<tuple<ValueType, bool, SharedFlag>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestWithParam<tuple<ValueType, bool, SharedFlag>>, base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<tuple<ValueType, bool, SharedFlag>> {
            destroy: |p0| unsafe {
                TestWithParam::<tuple<ValueType, bool, SharedFlag>>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(TestWithParam<tuple<ValueType, bool, SharedFlag>>, base_with_param_interface))
                        as *mut TestWithParam<tuple<ValueType, bool, SharedFlag>>,
                )
            },
            delete: |p0| unsafe {
                TestWithParam::<tuple<ValueType, bool, SharedFlag>>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(TestWithParam<tuple<ValueType, bool, SharedFlag>>, base_with_param_interface))
                        as *mut TestWithParam<tuple<ValueType, bool, SharedFlag>>,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(TestWithParam<tuple<ValueType, bool, SharedFlag>>, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TEST_WITH_PARAM_VALUE_TYPE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<TestWithParamVtable<TupleValueTypeSharedFlagSharedFlagTag>>,
    rt::VTable<WithParamInterfaceVtable<TupleValueTypeSharedFlagSharedFlagTag>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: TestWithParamVtable::<TupleValueTypeSharedFlagSharedFlagTag> {
                destroy: TestWithParam::<TupleValueTypeSharedFlagSharedFlagTag>::destroy,
                delete: |p0| unsafe {
                    TestWithParam::<TupleValueTypeSharedFlagSharedFlagTag>::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: |p0| rt::pure_virtual(),
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
                _of: std::marker::PhantomData,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>, base_with_param_interface)
                as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterfaceVtable::<TupleValueTypeSharedFlagSharedFlagTag> {
                destroy: |p0| unsafe {
                    TestWithParam::<TupleValueTypeSharedFlagSharedFlagTag>::destroy((p0 as *mut u8).sub(offset_of!(
                        TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>,
                        base_with_param_interface
                    ))
                        as *mut TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>)
                },
                delete: |p0| unsafe {
                    TestWithParam::<TupleValueTypeSharedFlagSharedFlagTag>::destroy((p0 as *mut u8).sub(offset_of!(
                        TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>,
                        base_with_param_interface
                    ))
                        as *mut TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>,
                        base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

pub static TEST_WITH_PARAM_FLAG_AND_NAME_VTABLE: rt::Const<(
    rt::VTable<TestWithParamVtable<FlagAndName>>,
    rt::VTable<WithParamInterfaceVtable<FlagAndName>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithParamVtable::<FlagAndName> {
            destroy: TestWithParam::<FlagAndName>::destroy,
            delete: |p0| unsafe {
                TestWithParam::<FlagAndName>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestWithParam<FlagAndName>, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<FlagAndName> {
            destroy: |p0| unsafe {
                TestWithParam::<FlagAndName>::destroy(
                    (p0 as *mut u8).sub(offset_of!(TestWithParam<FlagAndName>, base_with_param_interface))
                        as *mut TestWithParam<FlagAndName>,
                )
            },
            delete: |p0| unsafe {
                TestWithParam::<FlagAndName>::destroy(
                    (p0 as *mut u8).sub(offset_of!(TestWithParam<FlagAndName>, base_with_param_interface))
                        as *mut TestWithParam<FlagAndName>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(TestWithParam<FlagAndName>, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TEST_WITH_PARAM_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<TestWithParamVtable<AddressType>>,
    rt::VTable<WithParamInterfaceVtable<AddressType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithParamVtable::<AddressType> {
            destroy: TestWithParam::<AddressType>::destroy,
            delete: |p0| unsafe {
                TestWithParam::<AddressType>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestWithParam<AddressType>, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<AddressType> {
            destroy: |p0| unsafe {
                TestWithParam::<AddressType>::destroy(
                    (p0 as *mut u8).sub(offset_of!(TestWithParam<AddressType>, base_with_param_interface))
                        as *mut TestWithParam<AddressType>,
                )
            },
            delete: |p0| unsafe {
                TestWithParam::<AddressType>::destroy(
                    (p0 as *mut u8).sub(offset_of!(TestWithParam<AddressType>, base_with_param_interface))
                        as *mut TestWithParam<AddressType>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(TestWithParam<AddressType>, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TEST_WITH_PARAM_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<TestWithParamVtable<CompileType>>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithParamVtable::<CompileType> {
            destroy: TestWithParam::<CompileType>::destroy,
            delete: |p0| unsafe {
                TestWithParam::<CompileType>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestWithParam<CompileType>, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                TestWithParam::<CompileType>::destroy(
                    (p0 as *mut u8).sub(offset_of!(TestWithParam<CompileType>, base_with_param_interface))
                        as *mut TestWithParam<CompileType>,
                )
            },
            delete: |p0| unsafe {
                TestWithParam::<CompileType>::destroy(
                    (p0 as *mut u8).sub(offset_of!(TestWithParam<CompileType>, base_with_param_interface))
                        as *mut TestWithParam<CompileType>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(TestWithParam<CompileType>, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl ScopedTrace {
    // The c'tor pushes the given source file location and message onto
    // a trace stack maintained by Google Test.

    /// Template version. Uses Message() to convert the values into strings.
    /// Slow, but flexible.
    #[inline]
    pub unsafe fn construct_i32(this: *mut Self, file: *const i8, line: i32, message: *const i32) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, string);
            Message::get_string(
                t_2.p(),
                Message::shl::<i32>(
                    {
                        Message::construct(t.p());
                        t.live()
                    },
                    *message,
                ),
            );
            Self::push_trace(this, file, line, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn construct_message(this: *mut Self, file: *const i8, line: i32, message: *const Message) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, string);
            Message::get_string(
                t_2.p(),
                Message::shl_2::<*const Message>(
                    {
                        Message::construct(t.p());
                        t.live()
                    },
                    message,
                ),
            );
            Self::push_trace(this, file, line, t_2.live());
        }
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
///   void SetUp() override { ... }
///   void TearDown() override { ... }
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
    test_suite_name: *const i8,
    test_name: *const i8,
    type_param: *const i8,
    value_param: *const i8,
    file: *const i8,
    line: i32,
    factory: *mut RegisterFuzzTestAsGTestClosure<Test>,
) -> *mut TestInfo {
    rt::temp!(t, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, CodeLocation);
    rt::temp!(t_2, RegisterFuzzTestAsGTestClosure<Test>);
    *t.p() = string::with_s(test_suite_name, rt::zeroed!(allocator<i8>));
    make_and_register_test_info(
        t.live(),
        test_name,
        type_param,
        value_param,
        {
            *t_3.p() = string::with_s(file, rt::zeroed!(allocator<i8>));
            *t_4.p() = CodeLocation::new(t_3.live(), line);
            t_4.live()
        },
        get_type_id_test(),
        SuiteApiResolver::<Test>::get_set_up_case_or_suite(file, line),
        SuiteApiResolver::<Test>::get_tear_down_case_or_suite(file, line),
        {
            let p = rt::operator_new(size_of::<FactoryImpl<RegisterFuzzTestAsGTestClosure<Test>>>())
                as *mut FactoryImpl<RegisterFuzzTestAsGTestClosure<Test>>;
            RegisterFuzzTestAsGTestClosure::<Test>::construct_move(t_2.p(), factory);
            FactoryImpl::<RegisterFuzzTestAsGTestClosure<Test>>::construct(p, t_2.live());
            p
        } as *mut TestFactoryBase,
    )
}

pub unsafe fn register_test_2(
    test_suite_name: *const i8,
    test_name: *const i8,
    type_param: *const i8,
    value_param: *const i8,
    file: *const i8,
    line: i32,
    factory: *mut RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>,
) -> *mut TestInfo {
    rt::temp!(t, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, CodeLocation);
    rt::temp!(t_2, RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>);
    *t.p() = string::with_s(test_suite_name, rt::zeroed!(allocator<i8>));
    make_and_register_test_info(
        t.live(),
        test_name,
        type_param,
        value_param,
        {
            *t_3.p() = string::with_s(file, rt::zeroed!(allocator<i8>));
            *t_4.p() = CodeLocation::new(t_3.live(), line);
            t_4.live()
        },
        get_type_id_g_test_test_adaptor(),
        SuiteApiResolver::<GTestTestAdaptor>::get_set_up_case_or_suite_g_test_test_adaptor(file, line),
        SuiteApiResolver::<GTestTestAdaptor>::get_tear_down_case_or_suite_g_test_test_adaptor(file, line),
        {
            let p = rt::operator_new(size_of::<FactoryImpl<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>>())
                as *mut FactoryImpl<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>;
            RegisterFuzzTestAsGTestClosure::<GTestTestAdaptor>::construct_move(t_2.p(), factory);
            FactoryImpl::<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>::construct(p, t_2.live());
            p
        } as *mut TestFactoryBase,
    )
}

impl FactoryImpl<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(FACTORY_IMPL_2_VTABLE);
        RegisterFuzzTestAsGTestClosure::<GTestTestAdaptor>::destroy(&raw mut (*this).factory);
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, f: *mut RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>) {
        *(this as *mut TestFactoryBase) = TestFactoryBase::new();
        (*this).base.vptr = rt::table!(FACTORY_IMPL_2_VTABLE);
        RegisterFuzzTestAsGTestClosure::<GTestTestAdaptor>::construct_move(&raw mut (*this).factory, f);
    }

    #[inline]
    pub unsafe fn create_test(this: *mut Self) -> *mut Test {
        RegisterFuzzTestAsGTestClosure::<GTestTestAdaptor>::call(&raw mut (*this).factory) as *mut Test
    }
}

impl FactoryImpl<RegisterFuzzTestAsGTestClosure<Test>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(FACTORY_IMPL_VTABLE);
        RegisterFuzzTestAsGTestClosure::<Test>::destroy(&raw mut (*this).factory);
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, f: *mut RegisterFuzzTestAsGTestClosure<Test>) {
        *(this as *mut TestFactoryBase) = TestFactoryBase::new();
        (*this).base.vptr = rt::table!(FACTORY_IMPL_VTABLE);
        RegisterFuzzTestAsGTestClosure::<Test>::construct_move(&raw mut (*this).factory, f);
    }

    #[inline]
    pub unsafe fn create_test(this: *mut Self) -> *mut Test {
        RegisterFuzzTestAsGTestClosure::<Test>::call(&raw mut (*this).factory)
    }
}

pub static FACTORY_IMPL_VTABLE: rt::Const<(rt::VTable<FactoryImplVtable<RegisterFuzzTestAsGTestClosure<Test>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FactoryImplVtable::<RegisterFuzzTestAsGTestClosure<Test>> {
            destroy: FactoryImpl::<RegisterFuzzTestAsGTestClosure<Test>>::destroy,
            delete: |p0| unsafe {
                FactoryImpl::<RegisterFuzzTestAsGTestClosure<Test>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            create_test: FactoryImpl::<RegisterFuzzTestAsGTestClosure<Test>>::create_test,
        },
    },));

pub static FACTORY_IMPL_2_VTABLE: rt::Const<(
    rt::VTable<FactoryImplVtable<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FactoryImplVtable::<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>> {
        destroy: FactoryImpl::<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>::destroy,
        delete: |p0| unsafe {
            FactoryImpl::<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: FactoryImpl::<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>::create_test,
    },
},));
