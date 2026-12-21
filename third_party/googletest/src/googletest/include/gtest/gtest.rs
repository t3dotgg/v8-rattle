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

use crate::include::v8_maybe::NewWithZone;
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::ostream::ostream;
use crate::lib::set::set;
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::pair;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "testing")]
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest;
#[cfg(feature = "testing")]
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_eq_bool, cmp_helper_eq_f32, cmp_helper_eq_f64_f64, cmp_helper_eq_f64_usize, cmp_helper_eq_i32_f64,
    cmp_helper_eq_i32_i32, cmp_helper_eq_i32_isize, cmp_helper_eq_i8, cmp_helper_eq_isize_i32,
    cmp_helper_eq_isize_isize, cmp_helper_eq_time_delta, cmp_helper_eq_usize_f64, cmp_helper_eq_usize_u32,
    cmp_helper_eq_usize_usize,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Print;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    format_for_comparison_failure_message_4, format_for_comparison_failure_message_ptrrtcvoid,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{TestPartResult, TestPartResultType};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, FloatingPoint, SuiteApiResolver, TestFactoryBase, get_type_id_failure_test,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::Mutex;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::{
    CheckForInstantiationsClosure, FailureTest, InsertSyntheticTestCaseClosure, TestEventRepeater, eq_failure,
    make_and_register_test_info, string_stream_to_string,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{assertion_failure, assertion_success};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_internal::{GTestFlagSaver, UnitTestImpl};
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::message::DiagnosticSeverity;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{LineAndColumn, SourcePosition};
#[cfg(feature = "unittests")]
use crate::include::cppgc::member::{BasicMemberCompactableGCed, MemberWithCustomBarrier};
#[cfg(feature = "unittests")]
use crate::include::cppgc::persistent::eq_g_ced;
#[cfg(feature = "unittests")]
use crate::include::v8_traced_handle::ne;
#[cfg(feature = "unittests")]
use crate::src::maglev::maglev_kna_map::{KnaMapConstIteratorI32KnaMap, KnaMapIteratorI32};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::doubly_threaded_list_unittest::{
    DoublyThreadedListTestBasicTestTestTestBodyElem, DoublyThreadedListTestIteratorTestTestTestBodyElem,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::flags_unittest::{Flag1, Option_};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::threaded_list_unittest::{OtherTraits, ThreadedListTestNode};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::GetParam;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::v8_traced_handle;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleMachineRepresentationMachineRepresentation, TupleMachineRepresentationMachineType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_eq_address_region, cmp_helper_eq_addressing_mode, cmp_helper_eq_age_table_age,
    cmp_helper_eq_allocation_space, cmp_helper_eq_arch_opcode, cmp_helper_eq_block_index, cmp_helper_eq_bool_i32,
    cmp_helper_eq_bool_maybe, cmp_helper_eq_bool_source_location, cmp_helper_eq_branch_hint, cmp_helper_eq_bytecode,
    cmp_helper_eq_call_target, cmp_helper_eq_canonical_shuffle, cmp_helper_eq_canonical_type_index,
    cmp_helper_eq_cbor_token_tag, cmp_helper_eq_compactable_g_ced_basic_member, cmp_helper_eq_compactable_g_ced_ptr,
    cmp_helper_eq_comparison_op_kind, cmp_helper_eq_compilation_kind, cmp_helper_eq_const_iterator_2,
    cmp_helper_eq_constant_op_kind, cmp_helper_eq_crash_key_size, cmp_helper_eq_detail_level,
    cmp_helper_eq_displacement_mode, cmp_helper_eq_dwarf_opcodes, cmp_helper_eq_elements_kind,
    cmp_helper_eq_extended_map_kind, cmp_helper_eq_failure_usize_optional, cmp_helper_eq_flag1,
    cmp_helper_eq_flags_condition, cmp_helper_eq_flags_mode, cmp_helper_eq_function_id,
    cmp_helper_eq_function_syntax_kind, cmp_helper_eq_hamt_iterator, cmp_helper_eq_heap_entry_type,
    cmp_helper_eq_heap_graph_edge_type, cmp_helper_eq_heap_object, cmp_helper_eq_heap_type, cmp_helper_eq_i16_i16,
    cmp_helper_eq_i16_i32, cmp_helper_eq_i32_diagnostic_severity, cmp_helper_eq_i32_i16,
    cmp_helper_eq_i32_memory_reducer_id, cmp_helper_eq_i32_snapshot_table_key, cmp_helper_eq_i32_span,
    cmp_helper_eq_i32_u16, cmp_helper_eq_i32_u8, cmp_helper_eq_i64, cmp_helper_eq_i8_array, cmp_helper_eq_i8_i32,
    cmp_helper_eq_i8_i8, cmp_helper_eq_independent_heap_type, cmp_helper_eq_independent_value_type,
    cmp_helper_eq_inline_cache_state, cmp_helper_eq_instruction_operand_kind,
    cmp_helper_eq_ir_opcode_value_ir_opcode_value, cmp_helper_eq_ir_opcode_value_u16, cmp_helper_eq_isize,
    cmp_helper_eq_job_state, cmp_helper_eq_kna_map_iterator, cmp_helper_eq_lane_size, cmp_helper_eq_language_mode,
    cmp_helper_eq_liftoff_reg_list, cmp_helper_eq_line_and_column, cmp_helper_eq_load_op_kind,
    cmp_helper_eq_machine_representation, cmp_helper_eq_machine_type, cmp_helper_eq_map, cmp_helper_eq_maybe_object,
    cmp_helper_eq_memory_protection_key_permission, cmp_helper_eq_memory_reducer_id, cmp_helper_eq_microtasks_policy,
    cmp_helper_eq_number_operation_hint, cmp_helper_eq_object_object, cmp_helper_eq_object_smi, cmp_helper_eq_op_index,
    cmp_helper_eq_operator_property, cmp_helper_eq_option, cmp_helper_eq_page_permissions,
    cmp_helper_eq_parse_restriction, cmp_helper_eq_promise_state, cmp_helper_eq_record_write_mode,
    cmp_helper_eq_register_representation, cmp_helper_eq_rounding_mode, cmp_helper_eq_scope_info_flags,
    cmp_helper_eq_scope_type_i32, cmp_helper_eq_scope_type_scope_type, cmp_helper_eq_segment_base,
    cmp_helper_eq_sentinel_pointer, cmp_helper_eq_small_map_iterator, cmp_helper_eq_smi_number, cmp_helper_eq_smi_smi,
    cmp_helper_eq_snapshot_table_snapshot, cmp_helper_eq_source_position, cmp_helper_eq_stack_slot,
    cmp_helper_eq_str_string, cmp_helper_eq_str_string_view, cmp_helper_eq_string_optional, cmp_helper_eq_string_view,
    cmp_helper_eq_test_body_elem, cmp_helper_eq_test_body_elem_2, cmp_helper_eq_test_flag,
    cmp_helper_eq_threaded_list_base_iterator, cmp_helper_eq_time, cmp_helper_eq_traced_reference_base,
    cmp_helper_eq_try_abort_result, cmp_helper_eq_u16_i32, cmp_helper_eq_u16_u16, cmp_helper_eq_u16_u32,
    cmp_helper_eq_u32_f64, cmp_helper_eq_u32_flag_value, cmp_helper_eq_u32_isize, cmp_helper_eq_u32_u8,
    cmp_helper_eq_u32_usize, cmp_helper_eq_u64, cmp_helper_eq_u8_i32, cmp_helper_eq_u8_u32, cmp_helper_eq_u8_u8,
    cmp_helper_eq_u8_usize, cmp_helper_eq_u8_vector, cmp_helper_eq_usize,
    cmp_helper_eq_value_type_independent_heap_type, cmp_helper_eq_value_type_value_type,
    cmp_helper_eq_variable_allocation_info, cmp_helper_eq_variable_location, cmp_helper_eq_variable_mode,
    cmp_helper_eq_vector_length, cmp_helper_eq_void, cmp_helper_eq_wasm_debug_symbols_type,
    cmp_helper_eq_weak_array_list, cmp_helper_eq_write_barrier_kind, cmp_helper_eq_write_barrier_type, register_test_2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{DerivedGCed, GCed};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::{
    GTestTestAdaptor, RegisterFuzzTestAsGTestClosure, RegisterTest,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    format_for_comparison_failure_message_3, format_for_comparison_failure_message_optional,
    format_for_comparison_failure_message_str, format_for_comparison_failure_message_string,
    format_for_comparison_failure_message_u8,
};
#[cfg(feature = "wasm_api_tests")]
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_eq_extern_kind, cmp_helper_eq_mutability, cmp_helper_eq_val_kind,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::Maybe;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::PagePermissions;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::{CallWithValue, EqualIterImpl, __equal_to};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::array;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::atomic::{__atomic_base, atomic};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{__identity, less};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ios::ios_base;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::{__wrap_iter, eq_reverse_iterator_ptr, eq_wrap_iter, reverse_iterator};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::{eq_map, map};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{default_delete, eq_unique_ptr, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{OptionalStringBasicString, eq_value, nullopt_t};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::span::{span, span_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::sstream::stringstream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::eq_str;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::{__tree, __tree_const_iterator, __tree_node_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::{eq_2, vector};
#[cfg(not(feature = "libv8.so"))]
use crate::opaque::__value_type;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::address_region::AddressRegion;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::division_by_constant::MagicNumbersForDivision;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{EqUsize, Shl};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::platform::memory_protection_key::MemoryProtectionKeyPermission;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::platform::platform::StackSlot;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::platform::time::{Time, TimeDelta};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_map::SmallMapIteratorI8;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::string_format::OpShl;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{
    AllocationSpace, BranchHint, ExtendedMapKind, HeapObjectReferenceType, InlineCacheState, LanguageMode,
    ParseRestriction, ScopeType, VariableAllocationInfo, VariableLocation, VariableMode,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::interpreter::bytecodes::Bytecode;
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_kna_map::LeafNode_2;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    Begin, Begin_2, ContainerPrinter, Deref, End, End_2, Format, FormatForComparison, FormatForComparisonPtr,
    FormatForComparisonStr, FunctionPointerPrinter, PrintSmartPointer, PrintTo, PrintValue, PrintValueWithValue,
    StreamPrinter, UniversalPrinter, UniversalPrinterNulloptT, UniversalPrinterOptional,
    format_for_comparison_failure_message, format_for_comparison_failure_message_2,
    format_for_comparison_failure_message_5, format_for_comparison_failure_message_6,
    format_for_comparison_failure_message_7, format_for_comparison_failure_message_array,
    format_for_comparison_failure_message_ptr,
};
#[cfg(not(feature = "libv8.so"))]
use rt::offset_of;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::heap_statistics::DetailLevel;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::caged_heap_local_data::AgeTableAge;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::write_barrier::WriteBarrierType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::member::BasicMember;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_callbacks::CrashKeySize;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_microtask::MicrotasksPolicy;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_promise::PromiseState;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_source_location::SourceLocation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::atomic::AtomicJobState;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::threaded_list::ThreadedListBaseIterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::unique_array::{UniqueArray, eq_span};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::x64::assembler_x64::RoundingMode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::InstructionOperandKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, FlagsCondition, FlagsMode, LaneSize, RecordWriteMode, VectorLength,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::simd_shuffle::CanonicalShuffle;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node::{InputsConstIterator, UsesConstIterator};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node_matchers::DisplacementMode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::opcodes::IrOpcodeValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::operator::OperatorProperty;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::simplified_operator::NumberOperationHint;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::operations::{ComparisonOpKind, ConstantOpKind, EqWithLhs, LoadOpKind};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::snapshot_table::{
    NoKeyData, SnapshotTableEntryNoKeyData, SnapshotTableKey, SnapshotTableSnapshot,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::JobState;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::diagnostics::eh_frame::DwarfOpcodes;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::FlagValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::memory_reducer::MemoryReducerId;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::hamt::HAMTIterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_kna_map::KnaMapConstIterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array::WeakArrayList;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::scope_info::ScopeInfoFlags;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::script::CompilationKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::{MaybeObject, Number};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::profiler::heap_snapshot_generator::{HeapEntryType, HeapGraphEdgeType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::runtime::runtime::FunctionId;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::sandbox::segmented_table::SegmentedTableBaseSegmentBase;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::tasks::cancelable_task::TryAbortResult;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::bit_vector::IteratorBase;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::baseline::liftoff_register::LiftoffRegList;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{CanonicalTypeIndex, HeapType, IndependentHeapType, IndependentValueType, ValueType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_module::{CallTarget, WasmDebugSymbolsType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::{IsSubtypeOf, Slices, le, le_slices};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::inspector_protocol::crdtp::cbor::CBORTokenTag;
#[cfg(feature = "wasm_api")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::wasm_api::wasm::{ExternKind, Mutability, ValKind, destroyer};

/// The upper limit for valid stack trace depths.
pub const MAX_STACK_TRACE_DEPTH: i32 = 100;

/// The abstract class that all tests inherit from.
///
/// In Google Test, a unit test program contains one or many TestSuites, and
/// each TestSuite contains one or many Tests.
///
/// When you define a test using the TEST macro, you don't need to
/// explicitly derive from Test - the TEST macro automatically does
/// this for you.
///
/// The only time you derive from Test is when defining a test fixture
/// to be used in a TEST_F.  For example:
///
///   class FooTest : public testing::Test {
///    protected:
///     void set_up() override { ... }
///     void tear_down() override { ... }
///     ...
///   };
///
///   TEST_F(FooTest, Bar) { ... }
///   TEST_F(FooTest, Baz) { ... }
///
/// Test is not copyable.
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Test {
    pub vptr: Ptr<rt::Table>,
    pub gtest_flag_saver: unique_ptr<GTestFlagSaver, default_delete<GTestFlagSaver>>,
}

/// Often a user misspells set_up() as setup() and spends a long time
/// wondering why it is never called by Google Test.  The declaration of
/// the following method is solely for catching such an error at
/// compile time:
///
///   - The return type is deliberately chosen to be not void, so it
///   will be a conflict if void setup() is declared in the user's
///   test fixture.
///
///   - This method is private, so it will be another compiler error
///   if the method is called from the user's test fixture.
///
/// DO NOT OVERRIDE THIS FUNCTION.
///
/// If you see an error about overriding the following function or
/// about it being private, you have mis-spelled set_up() as setup().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSetupShouldBeSpelledSetUp {
    pub _empty: u8,
}

#[cfg(feature = "testing")]
impl Test {
    /// Sets up the stuff shared by all tests in this test suite.
    ///
    /// Google Test will call Foo::set_up_test_suite() before running the first
    /// test in test suite Foo.  Hence a sub-class can define its own
    /// set_up_test_suite() method to shadow the one defined in the super
    /// class.
    #[inline]
    pub unsafe fn set_up_test_suite() {}

    /// Tears down the stuff shared by all tests in this test suite.
    ///
    /// Google Test will call Foo::tear_down_test_suite() after running the last
    /// test in test suite Foo.  Hence a sub-class can define its own
    /// tear_down_test_suite() method to shadow the one defined in the super
    /// class.
    #[inline]
    pub unsafe fn tear_down_test_suite() {}

    // Legacy API is deprecated but still available. Use set_up_test_suite and
    // tear_down_test_suite instead.

    #[inline]
    pub unsafe fn tear_down_test_case() {}

    #[inline]
    pub unsafe fn set_up_test_case() {}

    pub unsafe fn set_up_by_pointer(p0: *mut Self) { ((*Ptr::new(p0 as *mut Ptr<TestVtable>)).set_up)(p0) }

    pub unsafe fn tear_down_by_pointer(p0: *mut Self) { ((*Ptr::new(p0 as *mut Ptr<TestVtable>)).tear_down)(p0) }

    pub unsafe fn test_body_by_pointer(p0: *mut Self) { ((*Ptr::new(p0 as *mut Ptr<TestVtable>)).test_body)(p0) }

    /// Deletes self.  We deliberately pick an unusual name for this
    /// internal method to avoid clashing with names used in user TESTs.
    #[inline]
    pub unsafe fn delete_self_(&self) {
        if !self.p().is_null() {
            self.delete();
        }
    }

    pub unsafe fn delete_self_plain(p0: *mut Self) { (*p0).delete_self_() }

    #[inline]
    pub unsafe fn setup(&self) -> Ptr<TestSetupShouldBeSpelledSetUp> { Ptr::null() }
}

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestVtable {
    pub destroy: unsafe fn(*mut Test),
    pub delete: unsafe fn(*mut Test),
    pub set_up: unsafe fn(*mut Test),
    pub tear_down: unsafe fn(*mut Test),
    pub test_body: unsafe fn(*mut Test),
    pub setup: unsafe fn(*mut Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "testing")]
pub static TEST_VTABLE: rt::Const<(rt::VTable<TestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { (*p0).set_up() },
        tear_down: |p0| unsafe { (*p0).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = (*p0).setup();
            p_.raw()
        },
    },
},));

/// A copyable object representing a user specified test property which can be
/// output as a key/value string pair.
///
/// Don't inherit from TestProperty as its destructor is not virtual.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestProperty {
    /// The key supplied by the user.
    pub key: string,
    /// The value supplied by the user.
    pub value: string,
}

impl TestProperty {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { key: string::new_copy(other.key.p()), value: string::new_copy(other.value.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { key: string::new_move(other.key.p()), value: string::new_move(other.value.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.value.destroy();
        self.key.destroy();
    }
}

rt::forward!(TestProperty as NewWithZone<Ptr<TestProperty>, false, (), (), (), false>: new(other: Ptr<TestProperty>) -> Self = Self::new_copy);

impl TestProperty {
    /// C'tor.  TestProperty does NOT have a default constructor.
    /// Always use this constructor (with parameters) to create a
    /// TestProperty object.
    #[inline]
    pub unsafe fn new(a_key: string_view, a_value: string_view) -> Self {
        Self {
            key: string::with_string_view(a_key, rt::zeroed!(allocator<i8>)),
            value: string::with_string_view(a_value, rt::zeroed!(allocator<i8>)),
        }
    }

    /// Gets the user supplied key.
    #[inline]
    pub unsafe fn key(&self) -> Ptr<i8> { self.key.c_str() }

    /// Gets the user supplied value.
    #[inline]
    pub unsafe fn value(&self) -> Ptr<i8> { self.value.c_str() }

    /// Sets a new value, overriding the one supplied in the constructor.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn set_value(&self, new_value: string_view) { self.value.assign_2(new_value); }
}

impl rt::Destroy for TestProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestProperty) { TestProperty::destroy(&*this) }
}

/// The result of a single Test.  This includes a list of
/// TestPartResults, a list of TestProperties, a count of how many
/// death tests there are in the Test, and how much time it took to run
/// the Test.
///
/// TestResult is not copyable.
/// class TestResult
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResult {
    /// Protects mutable state of the property vector and of owned
    /// properties, whose values may be updated.
    pub test_properties_mutex: Mutex,
    /// The vector of TestPartResults
    pub test_part_results: vector<TestPartResult, allocator<TestPartResult>>,
    /// The vector of TestProperties
    pub test_properties: vector<TestProperty, allocator<TestProperty>>,
    /// Running count of death tests.
    pub death_test_count: i32,
    /// The start time, in milliseconds since UNIX Epoch.
    pub start_timestamp: isize,
    /// The elapsed time, in milliseconds.
    pub elapsed_time: isize,
}

#[cfg(feature = "testing")]
impl TestResult {
    /// Returns true if and only if the test passed (i.e. no test part failed).
    #[inline]
    pub unsafe fn passed(&self) -> bool { !self.skipped() && !self.failed() }

    /// Returns the elapsed time, in milliseconds.
    #[inline]
    pub unsafe fn elapsed_time(&self) -> isize { self.elapsed_time }

    /// Gets the time of the test case start, in ms from the start of the
    /// UNIX epoch.
    #[inline]
    pub unsafe fn start_timestamp(&self) -> isize { self.start_timestamp }

    /// Sets the start time.
    #[inline]
    pub unsafe fn set_start_timestamp(&self, start: isize) { self.m().start_timestamp = start; }

    /// Sets the elapsed time.
    #[inline]
    pub unsafe fn set_elapsed_time(&self, elapsed: isize) { self.m().elapsed_time = elapsed; }

    /// Returns the death test count.
    #[inline]
    pub unsafe fn death_test_count(&self) -> i32 { self.death_test_count }

    /// Increments the death test count, returning the new count.
    #[inline]
    pub unsafe fn increment_death_test_count(&self) -> i32 {
        self.m().death_test_count = self.death_test_count.wrapping_add(1);
        self.death_test_count
    }
}

/// A TestInfo object stores the following information about a test:
///
///   Test suite name
///   Test name
///   Whether the test should be run
///   A function pointer that creates the test object when invoked
///   Test result
///
/// The constructor of TestInfo registers itself with the UnitTest
/// singleton such that the RUN_ALL_TESTS() macro knows which tests to
/// run.
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInfo {
    /// These fields are immutable properties of the test.
    /// test suite name
    pub test_suite_name: string,
    /// Test name
    pub name: string,
    /// Name of the parameter type, or NULL if this is not a typed or a
    /// type-parameterized test.
    pub type_param: unique_ptr<string, default_delete<string>>,
    /// Text representation of the value parameter, or NULL if this is not a
    /// value-parameterized test.
    pub value_param: unique_ptr<string, default_delete<string>>,
    pub location: CodeLocation,
    /// ID of the test fixture class
    pub fixture_class_id: Ptr<rt::c_void>,
    /// True if and only if this test should run
    pub should_run: bool,
    /// True if and only if this test is disabled
    pub is_disabled: bool,
    /// True if this test matches the
    /// user-specified filter.
    pub matches_filter: bool,
    /// Will be run in another shard.
    pub is_in_another_shard: bool,
    /// The factory that creates
    /// the test object
    pub factory: Ptr<TestFactoryBase>,
    /// This field is mutable and needs to be reset before running the
    /// test for the second time.
    pub result: TestResult,
}

#[cfg(feature = "testing")]
impl TestInfo {
    /// Returns the test suite name.
    #[inline]
    pub unsafe fn test_suite_name(&self) -> Ptr<i8> { self.test_suite_name.c_str() }

    /// Returns the test name.
    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name.c_str() }

    /// Returns the name of the parameter type, or NULL if this is not a typed
    /// or a type-parameterized test.
    #[inline]
    pub unsafe fn type_param(&self) -> Ptr<i8> {
        if !eq_unique_ptr(self.type_param, Ptr::null()) {
            return self.type_param.c_str();
        }
        Ptr::null()
    }

    /// Returns the text representation of the value parameter, or NULL if this
    /// is not a value-parameterized test.
    #[inline]
    pub unsafe fn value_param(&self) -> Ptr<i8> {
        if !eq_unique_ptr(self.value_param, Ptr::null()) {
            return self.value_param.c_str();
        }
        Ptr::null()
    }

    /// Returns the file name where this test is defined.
    #[inline]
    pub unsafe fn file(&self) -> Ptr<i8> { self.location.file.c_str() }

    /// Returns the line where this test is defined.
    #[inline]
    pub unsafe fn line(&self) -> i32 { self.location.line }

    /// Return true if this test should not be run because it's in another shard.
    #[inline]
    pub unsafe fn is_in_another_shard(&self) -> bool { self.is_in_another_shard }

    /// Returns true if this test should run, that is if the test is not
    /// disabled (or it is disabled but the also_run_disabled_tests flag has
    /// been specified) and its full name matches the user-specified filter.
    ///
    /// Google Test allows the user to filter the tests by their full names.
    /// The full name of a test Bar in test suite Foo is defined as
    /// "Foo.bar".  Only the tests that match the filter will run.
    ///
    /// A filter is a colon-separated list of glob (not regex) patterns,
    /// optionally followed by a '-' and a colon-separated list of
    /// negative patterns (tests to exclude).  A test is run if it
    /// matches one of the positive patterns and does not match any of
    /// the negative patterns.
    ///
    /// For example, *A*:Foo.* is a filter that matches any string that
    /// contains the character 'A' or starts with "Foo.".
    #[inline]
    pub unsafe fn should_run(&self) -> bool { self.should_run }

    /// Returns true if and only if this test will appear in the XML report.
    #[inline]
    pub unsafe fn is_reportable(&self) -> bool {
        // The XML report includes tests matching the filter, excluding those
        // run in other shards.
        self.matches_filter && !self.is_in_another_shard
    }

    /// Returns the result of the test.
    #[inline]
    pub unsafe fn result(&self) -> Ptr<TestResult> { self.result.p() }

    /// Increments the number of death tests encountered in this test so
    /// far.
    #[inline]
    pub unsafe fn increment_death_test_count(&self) -> i32 { self.result.increment_death_test_count() }

    #[inline]
    pub unsafe fn clear_test_result(test_info: Ptr<Self>) { test_info.result.clear(); }

    pub unsafe fn clear_test_result_plain(p0: *mut Self) { Self::clear_test_result(Ptr::new(p0)) }
}

/// A test suite, which consists of a vector of TestInfos.
///
/// TestSuite is not copyable.
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSuite {
    pub vptr: Ptr<rt::Table>,
    /// Name of the test suite.
    pub name: string,
    /// Name of the parameter type, or NULL if this is not a typed or a
    /// type-parameterized test.
    pub type_param: unique_ptr<string, default_delete<string>>,
    /// The vector of TestInfos in their original order.  It owns the
    /// elements in the vector.
    pub test_info_list: vector<Ptr<TestInfo>, allocator<Ptr<TestInfo>>>,
    /// Provides a level of indirection for the test list to allow easy
    /// shuffling and restoring the test order.  The i-th element in this
    /// vector is the index of the i-th test in the shuffled test list.
    pub test_indices: vector<i32, allocator<i32>>,
    /// Pointer to the function that sets up the test suite.
    pub set_up_tc: Option<unsafe fn()>,
    /// Pointer to the function that tears down the test suite.
    pub tear_down_tc: Option<unsafe fn()>,
    /// True if and only if any test in this test suite should run.
    pub should_run: bool,
    /// The start time, in milliseconds since UNIX Epoch.
    pub start_timestamp: isize,
    /// Elapsed time, in milliseconds.
    pub elapsed_time: isize,
    /// Holds test properties recorded during execution of set_up_test_suite and
    /// tear_down_test_suite.
    pub ad_hoc_test_result: TestResult,
}

#[cfg(feature = "testing")]
impl TestSuite {
    /// Gets the name of the TestSuite.
    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name.c_str() }

    /// Returns the name of the parameter type, or NULL if this is not a
    /// type-parameterized test suite.
    #[inline]
    pub unsafe fn type_param(&self) -> Ptr<i8> {
        if !eq_unique_ptr(self.type_param, Ptr::null()) {
            return self.type_param.c_str();
        }
        Ptr::null()
    }

    /// Returns true if any test in this test suite should run.
    #[inline]
    pub unsafe fn should_run(&self) -> bool { self.should_run }

    pub unsafe fn successful_test_count_plain(p0: *const Self) -> i32 { (*p0).successful_test_count() }

    pub unsafe fn skipped_test_count_plain(p0: *const Self) -> i32 { (*p0).skipped_test_count() }

    pub unsafe fn failed_test_count_plain(p0: *const Self) -> i32 { (*p0).failed_test_count() }

    pub unsafe fn reportable_disabled_test_count_plain(p0: *const Self) -> i32 {
        (*p0).reportable_disabled_test_count()
    }

    pub unsafe fn disabled_test_count_plain(p0: *const Self) -> i32 { (*p0).disabled_test_count() }

    pub unsafe fn reportable_test_count_plain(p0: *const Self) -> i32 { (*p0).reportable_test_count() }

    pub unsafe fn test_to_run_count_plain(p0: *const Self) -> i32 { (*p0).test_to_run_count() }

    pub unsafe fn total_test_count_plain(p0: *const Self) -> i32 { (*p0).total_test_count() }

    /// Returns true if and only if the test suite passed.
    #[inline]
    pub unsafe fn passed(&self) -> bool { !self.failed() }

    /// Returns true if and only if the test suite failed.
    #[inline]
    pub unsafe fn failed(&self) -> bool { self.failed_test_count() > 0 || self.ad_hoc_test_result().failed() }

    /// Returns the elapsed time, in milliseconds.
    #[inline]
    pub unsafe fn elapsed_time(&self) -> isize { self.elapsed_time }

    /// Gets the time of the test suite start, in ms from the start of the
    /// UNIX epoch.
    #[inline]
    pub unsafe fn start_timestamp(&self) -> isize { self.start_timestamp }

    /// Returns the TestResult that holds test properties recorded during
    /// execution of set_up_test_suite and tear_down_test_suite.
    #[inline]
    pub unsafe fn ad_hoc_test_result(&self) -> Ptr<TestResult> { self.ad_hoc_test_result.p() }

    /// Gets the (mutable) vector of TestInfos in this TestSuite.
    #[inline]
    pub unsafe fn test_info_list_mut(&self) -> Ptr<vector<Ptr<TestInfo>, allocator<Ptr<TestInfo>>>> {
        self.test_info_list.p()
    }

    /// Gets the (immutable) vector of TestInfos in this TestSuite.
    #[inline]
    pub unsafe fn test_info_list(&self) -> Ptr<vector<Ptr<TestInfo>, allocator<Ptr<TestInfo>>>> {
        self.test_info_list.p()
    }

    /// Sets the should_run member.
    #[inline]
    pub unsafe fn set_should_run(&self, should: bool) { self.m().should_run = should; }

    /// Clears the results of all tests in the given test suite.
    #[inline]
    pub unsafe fn clear_test_suite_result(test_suite: Ptr<Self>) { test_suite.clear_result(); }

    pub unsafe fn clear_test_suite_result_plain(p0: *mut Self) { Self::clear_test_suite_result(Ptr::new(p0)) }

    /// Runs set_up_test_suite() for this TestSuite.  This wrapper is needed
    /// for catching exceptions thrown from set_up_test_suite().
    #[inline]
    pub unsafe fn run_set_up_test_suite(&self) {
        if self.set_up_tc.is_some() {
            rt::known(self.set_up_tc)();
        }
    }

    pub unsafe fn run_set_up_test_suite_plain(p0: *mut Self) { (*p0).run_set_up_test_suite() }

    /// Runs tear_down_test_suite() for this TestSuite.  This wrapper is
    /// needed for catching exceptions thrown from tear_down_test_suite().
    #[inline]
    pub unsafe fn run_tear_down_test_suite(&self) {
        if self.tear_down_tc.is_some() {
            rt::known(self.tear_down_tc)();
        }
    }

    pub unsafe fn run_tear_down_test_suite_plain(p0: *mut Self) { (*p0).run_tear_down_test_suite() }

    /// Returns true if and only if test passed.
    #[inline]
    pub unsafe fn test_passed(test_info: Ptr<TestInfo>) -> bool {
        test_info.should_run() && test_info.result().passed()
    }

    pub unsafe fn test_passed_plain(p0: *const TestInfo) -> bool { Self::test_passed(Ptr::new(p0)) }

    /// Returns true if and only if test skipped.
    #[inline]
    pub unsafe fn test_skipped(test_info: Ptr<TestInfo>) -> bool {
        test_info.should_run() && test_info.result().skipped()
    }

    pub unsafe fn test_skipped_plain(p0: *const TestInfo) -> bool { Self::test_skipped(Ptr::new(p0)) }

    /// Returns true if and only if test failed.
    #[inline]
    pub unsafe fn test_failed(test_info: Ptr<TestInfo>) -> bool {
        test_info.should_run() && test_info.result().failed()
    }

    pub unsafe fn test_failed_plain(p0: *const TestInfo) -> bool { Self::test_failed(Ptr::new(p0)) }

    /// Returns true if and only if the test is disabled and will be reported in
    /// the XML report.
    #[inline]
    pub unsafe fn test_reportable_disabled(test_info: Ptr<TestInfo>) -> bool {
        test_info.is_reportable() && test_info.is_disabled
    }

    pub unsafe fn test_reportable_disabled_plain(p0: *const TestInfo) -> bool {
        Self::test_reportable_disabled(Ptr::new(p0))
    }

    /// Returns true if and only if test is disabled.
    #[inline]
    pub unsafe fn test_disabled(test_info: Ptr<TestInfo>) -> bool { test_info.is_disabled }

    pub unsafe fn test_disabled_plain(p0: *const TestInfo) -> bool { Self::test_disabled(Ptr::new(p0)) }

    /// Returns true if and only if this test will appear in the XML report.
    #[inline]
    pub unsafe fn test_reportable(test_info: Ptr<TestInfo>) -> bool { test_info.is_reportable() }

    pub unsafe fn test_reportable_plain(p0: *const TestInfo) -> bool { Self::test_reportable(Ptr::new(p0)) }

    /// Returns true if the given test should run.
    #[inline]
    pub unsafe fn should_run_test(test_info: Ptr<TestInfo>) -> bool { test_info.should_run() }

    pub unsafe fn should_run_test_plain(p0: *const TestInfo) -> bool { Self::should_run_test(Ptr::new(p0)) }
}

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSuiteVtable {
    pub destroy: unsafe fn(*mut TestSuite),
    pub delete: unsafe fn(*mut TestSuite),
}

#[cfg(feature = "testing")]
pub static TEST_SUITE_VTABLE: rt::Const<(rt::VTable<TestSuiteVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestSuiteVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// An Environment object is capable of setting up and tearing down an
/// environment.  You should subclass this to define your own
/// environment(s).
///
/// An Environment object does the set-up and tear-down in virtual
/// methods set_up() and tear_down() instead of the constructor and the
/// destructor, as:
///
///   1. You cannot safely throw from a destructor.  This is a problem
///      as in some cases Google Test is used where exceptions are enabled, and
///      we may want to implement ASSERT_* using exceptions where they are
///      available.
///   2. You cannot use ASSERT_* directly in a constructor or
///      destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment {
    pub vptr: Ptr<rt::Table>,
}

impl Environment {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(ENVIRONMENT_VTABLE)) } }
}

/// If you see an error about overriding the following function or
/// about it being private, you have mis-spelled set_up() as setup().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentSetupShouldBeSpelledSetUp {
    pub _empty: u8,
}

impl Environment {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<EnvironmentVtable>>()).delete)(self.p().raw()) }

    /// The d'tor is virtual as we need to subclass Environment.
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn dyn_set_up(&self) { ((*self.p().cast::<Ptr<EnvironmentVtable>>()).set_up)(self.p().raw()) }

    /// Override this to define how to set up the environment.
    #[inline]
    pub unsafe fn set_up(&self) {}

    #[inline(always)]
    pub unsafe fn dyn_tear_down(&self) { ((*self.p().cast::<Ptr<EnvironmentVtable>>()).tear_down)(self.p().raw()) }

    /// Override this to define how to tear down the environment.
    #[inline]
    pub unsafe fn tear_down(&self) {}

    #[inline]
    pub unsafe fn setup(&self) -> Ptr<EnvironmentSetupShouldBeSpelledSetUp> { Ptr::null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentVtable {
    pub destroy: unsafe fn(*mut Environment),
    pub delete: unsafe fn(*mut Environment),
    pub set_up: unsafe fn(*mut Environment),
    pub tear_down: unsafe fn(*mut Environment),
    pub setup: unsafe fn(*mut Environment) -> *mut EnvironmentSetupShouldBeSpelledSetUp,
}

pub static ENVIRONMENT_VTABLE: rt::Const<(rt::VTable<EnvironmentVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EnvironmentVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { (*p0).set_up() },
        tear_down: |p0| unsafe { (*p0).tear_down() },
        setup: |p0| unsafe {
            let p_ = (*p0).setup();
            p_.raw()
        },
    },
},));

/// The interface for tracing execution of tests. The methods are organized in
/// the order the corresponding events are fired.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEventListener {
    pub vptr: Ptr<rt::Table>,
}

impl TestEventListener {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TEST_EVENT_LISTENER_VTABLE)) } }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Fired before any test activity starts.
    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn on_test_program_start(&self, unit_test: Ptr<UnitTest>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_test_program_start)(self.p().raw(), unit_test.raw())
    }

    /// Fired before each iteration of tests starts.  There may be more than
    /// one iteration if GTEST_FLAG(repeat) is set. iteration is the iteration
    /// index, starting from 0.
    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn on_test_iteration_start(&self, unit_test: Ptr<UnitTest>, iteration: i32) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_test_iteration_start)(
            self.p().raw(),
            unit_test.raw(),
            iteration,
        )
    }

    /// Fired before environment set-up for each iteration of tests starts.
    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn on_environments_set_up_start(&self, unit_test: Ptr<UnitTest>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_environments_set_up_start)(
            self.p().raw(),
            unit_test.raw(),
        )
    }

    /// Fired after environment set-up for each iteration of tests ends.
    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn on_environments_set_up_end(&self, unit_test: Ptr<UnitTest>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_environments_set_up_end)(self.p().raw(), unit_test.raw())
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn dyn_on_test_suite_start(&self, p1: Ptr<TestSuite>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_test_suite_start)(self.p().raw(), p1.raw())
    }

    /// Fired before the test suite starts.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_suite_start(&self, p1: Ptr<TestSuite>) {}

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn dyn_on_test_case_start(&self, p1: Ptr<TestSuite>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_test_case_start)(self.p().raw(), p1.raw())
    }

    //  Legacy API is deprecated but still available

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_case_start(&self, p1: Ptr<TestSuite>) {}

    /// Fired before the test starts.
    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn on_test_start(&self, test_info: Ptr<TestInfo>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_test_start)(self.p().raw(), test_info.raw())
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn dyn_on_test_disabled(&self, p1: Ptr<TestInfo>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_test_disabled)(self.p().raw(), p1.raw())
    }

    /// Fired when a test is disabled
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_disabled(&self, p1: Ptr<TestInfo>) {}

    /// Fired after a failed assertion or a SUCCEED() invocation.
    /// If you want to throw an exception from this function to skip to the next
    /// TEST, it must be AssertionException defined above, or inherited from it.
    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn on_test_part_result(&self, test_part_result: Ptr<TestPartResult>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_test_part_result)(self.p().raw(), test_part_result.raw())
    }

    /// Fired after the test ends.
    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn on_test_end(&self, test_info: Ptr<TestInfo>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_test_end)(self.p().raw(), test_info.raw())
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn dyn_on_test_suite_end(&self, p1: Ptr<TestSuite>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_test_suite_end)(self.p().raw(), p1.raw())
    }

    /// Fired after the test suite ends.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_suite_end(&self, p1: Ptr<TestSuite>) {}

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn dyn_on_test_case_end(&self, p1: Ptr<TestSuite>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_test_case_end)(self.p().raw(), p1.raw())
    }

    //  Legacy API is deprecated but still available

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_case_end(&self, p1: Ptr<TestSuite>) {}

    /// Fired before environment tear-down for each iteration of tests starts.
    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn on_environments_tear_down_start(&self, unit_test: Ptr<UnitTest>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_environments_tear_down_start)(
            self.p().raw(),
            unit_test.raw(),
        )
    }

    /// Fired after environment tear-down for each iteration of tests ends.
    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn on_environments_tear_down_end(&self, unit_test: Ptr<UnitTest>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_environments_tear_down_end)(
            self.p().raw(),
            unit_test.raw(),
        )
    }

    /// Fired after each iteration of tests finishes.
    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn on_test_iteration_end(&self, unit_test: Ptr<UnitTest>, iteration: i32) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_test_iteration_end)(
            self.p().raw(),
            unit_test.raw(),
            iteration,
        )
    }

    /// Fired after all test activities have ended.
    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn on_test_program_end(&self, unit_test: Ptr<UnitTest>) {
        ((*self.p().cast::<Ptr<TestEventListenerVtable>>()).on_test_program_end)(self.p().raw(), unit_test.raw())
    }
}

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEventListenerVtable {
    pub destroy: unsafe fn(*mut TestEventListener),
    pub delete: unsafe fn(*mut TestEventListener),
    pub on_test_program_start: unsafe fn(*mut TestEventListener, *const UnitTest),
    pub on_test_iteration_start: unsafe fn(*mut TestEventListener, *const UnitTest, i32),
    pub on_environments_set_up_start: unsafe fn(*mut TestEventListener, *const UnitTest),
    pub on_environments_set_up_end: unsafe fn(*mut TestEventListener, *const UnitTest),
    pub on_test_suite_start: unsafe fn(*mut TestEventListener, *const TestSuite),
    pub on_test_case_start: unsafe fn(*mut TestEventListener, *const TestSuite),
    pub on_test_start: unsafe fn(*mut TestEventListener, *const TestInfo),
    pub on_test_disabled: unsafe fn(*mut TestEventListener, *const TestInfo),
    pub on_test_part_result: unsafe fn(*mut TestEventListener, *const TestPartResult),
    pub on_test_end: unsafe fn(*mut TestEventListener, *const TestInfo),
    pub on_test_suite_end: unsafe fn(*mut TestEventListener, *const TestSuite),
    pub on_test_case_end: unsafe fn(*mut TestEventListener, *const TestSuite),
    pub on_environments_tear_down_start: unsafe fn(*mut TestEventListener, *const UnitTest),
    pub on_environments_tear_down_end: unsafe fn(*mut TestEventListener, *const UnitTest),
    pub on_test_iteration_end: unsafe fn(*mut TestEventListener, *const UnitTest, i32),
    pub on_test_program_end: unsafe fn(*mut TestEventListener, *const UnitTest),
}

#[cfg(feature = "testing")]
pub static TEST_EVENT_LISTENER_VTABLE: rt::Const<(rt::VTable<TestEventListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestEventListenerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_test_program_start: |p0, p1| rt::pure_virtual(),
            on_test_iteration_start: |p0, p1, p2| rt::pure_virtual(),
            on_environments_set_up_start: |p0, p1| rt::pure_virtual(),
            on_environments_set_up_end: |p0, p1| rt::pure_virtual(),
            on_test_suite_start: |p0, p1| unsafe { (*p0).on_test_suite_start(Ptr::new(p1)) },
            on_test_case_start: |p0, p1| unsafe { (*p0).on_test_case_start(Ptr::new(p1)) },
            on_test_start: |p0, p1| rt::pure_virtual(),
            on_test_disabled: |p0, p1| unsafe { (*p0).on_test_disabled(Ptr::new(p1)) },
            on_test_part_result: |p0, p1| rt::pure_virtual(),
            on_test_end: |p0, p1| rt::pure_virtual(),
            on_test_suite_end: |p0, p1| unsafe { (*p0).on_test_suite_end(Ptr::new(p1)) },
            on_test_case_end: |p0, p1| unsafe { (*p0).on_test_case_end(Ptr::new(p1)) },
            on_environments_tear_down_start: |p0, p1| rt::pure_virtual(),
            on_environments_tear_down_end: |p0, p1| rt::pure_virtual(),
            on_test_iteration_end: |p0, p1, p2| rt::pure_virtual(),
            on_test_program_end: |p0, p1| rt::pure_virtual(),
        },
    },));

/// The convenience class for users who need to override just one or two
/// methods and are not concerned that a possible change to a signature of
/// the methods they override will not be caught during the build.  For
/// comments about each method please see the definition of TestEventListener
/// above.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyTestEventListener {
    pub base: TestEventListener,
}

rt::derives!(EmptyTestEventListener, base: TestEventListener);

impl EmptyTestEventListener {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestEventListener::new() };
        this.vptr = Ptr::new(rt::table!(EMPTY_TEST_EVENT_LISTENER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestEventListener::destroy(self); }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_program_start(&self, p1: Ptr<UnitTest>) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_iteration_start(&self, p1: Ptr<UnitTest>, p2: i32) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_environments_set_up_start(&self, p1: Ptr<UnitTest>) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_environments_set_up_end(&self, p1: Ptr<UnitTest>) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_suite_start(&self, p1: Ptr<TestSuite>) {}

    //  Legacy API is deprecated but still available

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_case_start(&self, p1: Ptr<TestSuite>) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_start(&self, p1: Ptr<TestInfo>) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_disabled(&self, p1: Ptr<TestInfo>) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_part_result(&self, p1: Ptr<TestPartResult>) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_end(&self, p1: Ptr<TestInfo>) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_suite_end(&self, p1: Ptr<TestSuite>) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_case_end(&self, p1: Ptr<TestSuite>) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_environments_tear_down_start(&self, p1: Ptr<UnitTest>) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_environments_tear_down_end(&self, p1: Ptr<UnitTest>) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_iteration_end(&self, p1: Ptr<UnitTest>, p2: i32) {}

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn on_test_program_end(&self, p1: Ptr<UnitTest>) {}
}

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyTestEventListenerVtable {
    pub destroy: unsafe fn(*mut EmptyTestEventListener),
    pub delete: unsafe fn(*mut EmptyTestEventListener),
    pub on_test_program_start: unsafe fn(*mut EmptyTestEventListener, *const UnitTest),
    pub on_test_iteration_start: unsafe fn(*mut EmptyTestEventListener, *const UnitTest, i32),
    pub on_environments_set_up_start: unsafe fn(*mut EmptyTestEventListener, *const UnitTest),
    pub on_environments_set_up_end: unsafe fn(*mut EmptyTestEventListener, *const UnitTest),
    pub on_test_suite_start: unsafe fn(*mut EmptyTestEventListener, *const TestSuite),
    pub on_test_case_start: unsafe fn(*mut EmptyTestEventListener, *const TestSuite),
    pub on_test_start: unsafe fn(*mut EmptyTestEventListener, *const TestInfo),
    pub on_test_disabled: unsafe fn(*mut EmptyTestEventListener, *const TestInfo),
    pub on_test_part_result: unsafe fn(*mut EmptyTestEventListener, *const TestPartResult),
    pub on_test_end: unsafe fn(*mut EmptyTestEventListener, *const TestInfo),
    pub on_test_suite_end: unsafe fn(*mut EmptyTestEventListener, *const TestSuite),
    pub on_test_case_end: unsafe fn(*mut EmptyTestEventListener, *const TestSuite),
    pub on_environments_tear_down_start: unsafe fn(*mut EmptyTestEventListener, *const UnitTest),
    pub on_environments_tear_down_end: unsafe fn(*mut EmptyTestEventListener, *const UnitTest),
    pub on_test_iteration_end: unsafe fn(*mut EmptyTestEventListener, *const UnitTest, i32),
    pub on_test_program_end: unsafe fn(*mut EmptyTestEventListener, *const UnitTest),
}

#[cfg(feature = "testing")]
pub static EMPTY_TEST_EVENT_LISTENER_VTABLE: rt::Const<(rt::VTable<EmptyTestEventListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmptyTestEventListenerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_test_program_start: |p0, p1| unsafe { (*p0).on_test_program_start(Ptr::new(p1)) },
            on_test_iteration_start: |p0, p1, p2| unsafe { (*p0).on_test_iteration_start(Ptr::new(p1), p2) },
            on_environments_set_up_start: |p0, p1| unsafe { (*p0).on_environments_set_up_start(Ptr::new(p1)) },
            on_environments_set_up_end: |p0, p1| unsafe { (*p0).on_environments_set_up_end(Ptr::new(p1)) },
            on_test_suite_start: |p0, p1| unsafe { (*p0).on_test_suite_start(Ptr::new(p1)) },
            on_test_case_start: |p0, p1| unsafe { (*p0).on_test_case_start(Ptr::new(p1)) },
            on_test_start: |p0, p1| unsafe { (*p0).on_test_start(Ptr::new(p1)) },
            on_test_disabled: |p0, p1| unsafe { (*p0).on_test_disabled(Ptr::new(p1)) },
            on_test_part_result: |p0, p1| unsafe { (*p0).on_test_part_result(Ptr::new(p1)) },
            on_test_end: |p0, p1| unsafe { (*p0).on_test_end(Ptr::new(p1)) },
            on_test_suite_end: |p0, p1| unsafe { (*p0).on_test_suite_end(Ptr::new(p1)) },
            on_test_case_end: |p0, p1| unsafe { (*p0).on_test_case_end(Ptr::new(p1)) },
            on_environments_tear_down_start: |p0, p1| unsafe { (*p0).on_environments_tear_down_start(Ptr::new(p1)) },
            on_environments_tear_down_end: |p0, p1| unsafe { (*p0).on_environments_tear_down_end(Ptr::new(p1)) },
            on_test_iteration_end: |p0, p1, p2| unsafe { (*p0).on_test_iteration_end(Ptr::new(p1), p2) },
            on_test_program_end: |p0, p1| unsafe { (*p0).on_test_program_end(Ptr::new(p1)) },
        },
    },));

/// TestEventListeners lets users add listeners to track events in Google Test.
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEventListeners {
    /// The actual list of listeners.
    pub repeater: Ptr<TestEventRepeater>,
    /// Listener responsible for the standard result output.
    pub default_result_printer: Ptr<TestEventListener>,
    /// Listener responsible for the creation of the XML output file.
    pub default_xml_generator: Ptr<TestEventListener>,
}

/// A UnitTest consists of a vector of TestSuites.
///
/// This is a singleton class.  The only instance of UnitTest is
/// created when UnitTest::get_instance() is first called.  This
/// instance is never deleted.
///
/// UnitTest is not copyable.
///
/// This class is thread-safe as long as the methods are called
/// according to their specification.
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTest {
    pub vptr: Ptr<rt::Table>,
    /// Protects mutable state in *impl_.  This is mutable as some const
    /// methods need to lock it too.
    pub mutex: Mutex,
    /// Opaque implementation object.  This field is never changed once
    /// the object is constructed.  We don't mark it as const here, as
    /// doing so will cause a warning in the constructor of UnitTest.
    /// Mutable state in *impl_ is protected by mutex.
    pub impl_: Ptr<UnitTestImpl>,
}

#[cfg(feature = "testing")]
impl UnitTest {
    /// Accessors for the implementation object.
    #[inline]
    pub unsafe fn impl_mut(&self) -> Ptr<UnitTestImpl> { self.impl_ }

    #[inline]
    pub unsafe fn impl_(&self) -> Ptr<UnitTestImpl> { self.impl_ }
}

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTestVtable {
    pub destroy: unsafe fn(*mut UnitTest),
    pub delete: unsafe fn(*mut UnitTest),
}

#[cfg(feature = "testing")]
impl rt::Destroy for UnitTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnitTest) { UnitTest::destroy(&*this) }
}

#[cfg(feature = "testing")]
pub static UNIT_TEST_VTABLE: rt::Const<(rt::VTable<UnitTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UnitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// A convenient wrapper for adding an environment for the test
/// program.
///
/// You should call this before RUN_ALL_TESTS() is called, probably in
/// main().  If you use gtest_main, you need to call this before main()
/// starts for it to take effect.  For example, you can define a global
/// variable like this:
///
///   testing::Environment* const foo_env =
///       testing::add_global_test_environment(new FooEnvironment);
///
/// However, we strongly recommend you to write your own main() and
/// call add_global_test_environment() there, as relying on initialization
/// of global variables makes the code harder to read and may cause
/// problems when you register multiple environments from different
/// translation units and the environments have dependencies among them
/// (remember that the compiler doesn't guarantee the order in which
/// global variables from different translation units are initialized).
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn add_global_test_environment(env: Ptr<Environment>) -> Ptr<Environment> {
    UnitTest::get_instance().add_environment(env)
}

/// Separate the error generating code from the code path to reduce the stack
/// frame size of cmp_helper_eq. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_* in a tight loop.
#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_eq_failure_ptr_ptr<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<T>>,
    rhs: Ptr<Ptr<U>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_ptr::<T, Ptr<Ptr<U>>>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_ptr::<U, Ptr<Ptr<T>>>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_ptrrtcvoid_ptr<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<T>>,
    rhs: Ptr<Ptr<rt::c_void>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_ptr::<T, Ptr<Ptr<rt::c_void>>>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_ptrrtcvoid::<Ptr<T>>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_eq_failure_2<T1: Copy, T2: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<T2>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_4::<T1, T2>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_4::<T2, T1>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_void<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<T>>,
    rhs: Ptr<Ptr<rt::c_void>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_ptr::<T, Ptr<Ptr<rt::c_void>>>(lhs, rhs));
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message::<
            Ptr<rt::c_void>,
            Ptr<Ptr<T>>,
            FormatForComparison,
            UniversalPrinter,
        >(rhs, lhs)
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_eq_failure<T1: Copy, T2: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<T2>,
) where
    UniversalPrinter: Print<T1> + Print<T2>,
{
    rt::object!(
        string,
        t = format_for_comparison_failure_message::<T1, Ptr<T2>, FormatForComparison, UniversalPrinter>(lhs, rhs)
    );
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message::<T2, Ptr<T1>, FormatForComparison, UniversalPrinter>(rhs, lhs)
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_eq_failure_5<T1: Copy, T2: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<T2>,
) where
    UniversalPrinter: Print<T1>,
    ostream: Shl<T2>,
{
    rt::object!(
        string,
        t = format_for_comparison_failure_message::<T1, Ptr<T2>, FormatForComparison, UniversalPrinter>(lhs, rhs)
    );
    rt::object!(string, t_2 = format_for_comparison_failure_message_2::<T2, T1>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_9<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<i8>>,
    rhs: Ptr<Ptr<i8>>,
) where
    T: Format<i8, ()>,
{
    rt::object!(string, t = format_for_comparison_failure_message::<i8, Ptr<Ptr<i8>>, T, ()>(*lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message::<i8, Ptr<Ptr<i8>>, T, ()>(*rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_string_2<const N: usize>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<[i8; N]>,
    rhs: Ptr<string>,
) {
    rt::object!(
        string,
        t = format_for_comparison_failure_message_array::<string, i8, N, FormatForComparisonStr>(lhs, rhs)
    );
    rt::object!(string, t_2 = format_for_comparison_failure_message_string::<[i8; N]>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_string_view<const N: usize>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<[i8; N]>,
    rhs: Ptr<string_view>,
) {
    rt::object!(
        string,
        t = format_for_comparison_failure_message_array::<string_view, i8, N, FormatForComparisonPtr<string_view>>(
            lhs, rhs
        )
    );
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message::<string_view, Ptr<[i8; N]>, FormatForComparison, UniversalPrinter>(
            rhs, lhs
        )
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_i32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<i32>>,
    rhs: Ptr<[i32; 3]>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_ptr::<i32, Ptr<[i32; 3]>>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_array::<Ptr<i32>, i32, 3, ()>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_8<T2: Copy, T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: T,
    rhs: Ptr<T2>,
) where
    UniversalPrinter: Print<T> + Print<T2>,
{
    rt::object!(string, t = format_for_comparison_failure_message_3::<T, Ptr<T2>, UniversalPrinter>(lhs, rhs));
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message::<T2, T, FormatForComparison, UniversalPrinter>(rhs, lhs)
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_3<T1: Copy, T2: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<T2>,
) where
    UniversalPrinter: Print<Ptr<T1>> + Print<Ptr<T2>>,
{
    rt::object!(string, t = format_for_comparison_failure_message_3::<Ptr<T1>, Ptr<T2>, UniversalPrinter>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_3::<Ptr<T2>, Ptr<T1>, UniversalPrinter>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_g_ced_ptr<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<SentinelPointer>,
    rhs: Ptr<Ptr<T>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_4::<SentinelPointer, Ptr<T>>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_ptr::<T, SentinelPointer>(rhs, *lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_sentinel_pointer<T2: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<SentinelPointer>,
    rhs: Ptr<T2>,
) where
    UniversalPrinter: Print<Ptr<T2>>,
{
    rt::object!(string, t = format_for_comparison_failure_message_4::<SentinelPointer, T2>(lhs, rhs));
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message_3::<Ptr<T2>, SentinelPointer, UniversalPrinter>(rhs, *lhs)
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_eq_failure_6<T1: Copy, T2: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<T2>,
) where
    ostream: Shl<T1>,
    UniversalPrinter: Print<T2>,
{
    rt::object!(string, t = format_for_comparison_failure_message_2::<T1, T2>(lhs, rhs));
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message::<T2, Ptr<T1>, FormatForComparison, UniversalPrinter>(rhs, lhs)
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_eq_failure_4<T1: Copy, T2: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<T2>,
) where
    ostream: Shl<T1> + Shl<T2>,
{
    rt::object!(string, t = format_for_comparison_failure_message_2::<T1, T2>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_2::<T2, T1>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_optional<T1: Copy, T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<optional_2<T>>,
) where
    ostream: Shl<T1> + Shl<T>,
{
    rt::object!(string, t = format_for_comparison_failure_message_2::<T1, optional_2<T>>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_optional::<T, Ptr<T1>>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_u8_2<T1: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<u8>,
) where
    ostream: Shl<T1>,
{
    rt::object!(string, t = format_for_comparison_failure_message_2::<T1, u8>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_u8::<T1>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_g_ced_basic_persistent<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<rt::c_void>>,
    rhs: Ptr<BasicPersistent<GCed, T>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_ptrrtcvoid::<BasicPersistent<GCed, T>>(lhs, rhs));
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message_3::<
            Ptr<BasicPersistent<GCed, T>>,
            Ptr<Ptr<rt::c_void>>,
            UniversalPrinter,
        >(rhs, lhs)
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "wasm_api_tests")]
pub unsafe fn cmp_helper_eq_failure_unique_ptr<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<rt::c_void>>,
    rhs: Ptr<unique_ptr<T, destroyer>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_ptrrtcvoid::<unique_ptr<T, destroyer>>(lhs, rhs));
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message_5::<unique_ptr<T, destroyer>, Ptr<rt::c_void>, T, destroyer>(
            rhs, lhs
        )
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_nullopt_t<T1: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<nullopt_t>,
) where
    UniversalPrinterOptional<T1>: Print<Ptr<T1>>,
{
    rt::object!(
        string,
        t = format_for_comparison_failure_message_3::<Ptr<T1>, nullopt_t, UniversalPrinterOptional<T1>>(lhs, *rhs)
    );
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message::<nullopt_t, Ptr<T1>, FormatForComparison, UniversalPrinterNulloptT>(
            rhs, lhs
        )
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_7<T1: Copy, T2: Copy, T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<T2>,
) where
    T: Print<Ptr<T1>>,
{
    rt::object!(string, t = format_for_comparison_failure_message_3::<Ptr<T1>, Ptr<T2>, T>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_4::<T2, T1>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_pair<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<pair<T, U>>,
    rhs: Ptr<pair<T, U>>,
) where
    Ptr<pair<T, U>>: PrintTo<T, U>,
{
    rt::object!(string, t = format_for_comparison_failure_message_5::<pair<T, U>, pair<T, U>, T, U>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_5::<pair<T, U>, pair<T, U>, T, U>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_string<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<string>,
    rhs: Ptr<Ptr<i8>>,
) where
    T: Format<i8, ()>,
{
    rt::object!(string, t = format_for_comparison_failure_message_string::<Ptr<i8>>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message::<i8, Ptr<string>, T, ()>(*rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_i8<const N: usize>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<string>,
    rhs: Ptr<[i8; N]>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_string::<[i8; N]>(lhs, rhs));
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message_array::<string, i8, N, FormatForComparisonStr>(rhs, lhs)
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_eq_failure_ptrrtcvoid_unique_ptr<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<unique_ptr<T, U>>,
    rhs: Ptr<Ptr<rt::c_void>>,
) where
    Ptr<unique_ptr<T, U>>: PrintSmartPointer,
{
    rt::object!(
        string,
        t = format_for_comparison_failure_message_5::<unique_ptr<T, U>, Ptr<rt::c_void>, T, U>(lhs, rhs)
    );
    rt::object!(string, t_2 = format_for_comparison_failure_message_ptrrtcvoid::<unique_ptr<T, U>>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_u8<T2: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u8>,
    rhs: Ptr<T2>,
) where
    ostream: Shl<T2>,
{
    rt::object!(string, t = format_for_comparison_failure_message_u8::<T2>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_2::<T2, u8>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_str<const N: usize>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<[u8; N]>,
    rhs: Ptr<Ptr<u8>>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_array::<Ptr<u8>, u8, N, ()>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_str::<[u8; N]>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_magic_numbers_for_division<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<MagicNumbersForDivision<T>>,
    rhs: Ptr<MagicNumbersForDivision<T>>,
) where
    Ptr<ostream>: OpShl<Ptr<MagicNumbersForDivision<T>>, T>,
{
    rt::object!(
        string,
        t = format_for_comparison_failure_message_6::<MagicNumbersForDivision<T>, MagicNumbersForDivision<T>, T>(
            lhs, rhs
        )
    );
    rt::object!(
        string,
        t_2 = format_for_comparison_failure_message_6::<MagicNumbersForDivision<T>, MagicNumbersForDivision<T>, T>(
            rhs, lhs
        )
    );
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_10(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u32>,
    rhs: Ptr<u32>,
) {
    rt::object!(string, t = format_for_comparison_failure_message_7::<u32>(lhs, rhs));
    rt::object!(string, t_2 = format_for_comparison_failure_message_7::<u32>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_ptr_void<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<rt::c_void>>,
    rhs: Ptr<Ptr<T>>,
) {
    rt::object!(
        string,
        t = format_for_comparison_failure_message::<Ptr<rt::c_void>, Ptr<Ptr<T>>, FormatForComparison, UniversalPrinter>(
            lhs, rhs
        )
    );
    rt::object!(string, t_2 = format_for_comparison_failure_message_ptr::<T, Ptr<Ptr<rt::c_void>>>(rhs, lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEqFailureNulloptT<f64, optional_2<f64>>: cmp_helper_eq_failure(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<nullopt_t>, rhs: Ptr<optional_2<f64>>) = gtest::cmp_helper_eq_failure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEqFailureNulloptT<usize, optional_2<usize>>: cmp_helper_eq_failure(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<nullopt_t>, rhs: Ptr<optional_2<usize>>) = cmp_helper_eq_failure_usize_optional);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEqFailure<OptionalStringBasicString>: cmp_helper_eq_failure(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<OptionalStringBasicString>, rhs: Ptr<nullopt_t>) = cmp_helper_eq_failure_nullopt_t::<OptionalStringBasicString>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEqFailure<optional_2<u8>>: cmp_helper_eq_failure(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<optional_2<u8>>, rhs: Ptr<nullopt_t>) = cmp_helper_eq_failure_nullopt_t::<optional_2<u8>>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEqFailure<optional_2<usize>>: cmp_helper_eq_failure(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<optional_2<usize>>, rhs: Ptr<nullopt_t>) = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_eq_failure_nullopt_t);

#[cfg(feature = "unittests")]
pub trait EqWithP1<T2, WeaknessPolicy2>: Sized {
    unsafe fn eq(p1: Self, p2: Ptr<BasicPersistent<T2, WeaknessPolicy2>>) -> bool;
}

pub trait Eq: Sized {
    unsafe fn eq(&self, rhs: Self) -> bool;
}

#[cfg(feature = "testing")]
pub trait CmpHelperEqFailureNulloptT<T, T2>: Sized {
    unsafe fn cmp_helper_eq_failure(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<nullopt_t>,
        rhs: Ptr<T2>,
    );
}

#[cfg(feature = "unittests")]
pub trait CmpHelperEqFailure<T1>: Sized {
    unsafe fn cmp_helper_eq_failure(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<T1>,
        rhs: Ptr<nullopt_t>,
    );
}

/// The helper function for {ASSERT|EXPECT}_EQ.
#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_eq_ptr_ptr<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<T>>,
    rhs: Ptr<Ptr<T>>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptr_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_ptr_ptrrtcvoid<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<T>>,
    rhs: Ptr<Ptr<rt::c_void>>,
) {
    if (*lhs).is_null() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptrrtcvoid_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_ptr_void<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<T>>,
    rhs: Ptr<Ptr<rt::c_void>>,
) {
    if (*lhs).cast() == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_void(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_2<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<i8>>,
    rhs: Ptr<Ptr<i8>>,
) where
    T: Format<i8, ()>,
{
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_9::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_i8_string<const N: usize>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<[i8; N]>,
    rhs: Ptr<string>,
) {
    if eq_str(rhs, lhs.cast()) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_string_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_i8_string_view<const N: usize>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<[i8; N]>,
    rhs: Ptr<string_view>,
) {
    if eq(*rhs, string_view::from_value(lhs.cast())) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_string_view(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_i32_ptr(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<i32>>,
    rhs: Ptr<[i32; 3]>,
) {
    if *lhs == rhs.cast() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_eq_void_void(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<rt::c_void>>,
    rhs: Ptr<Ptr<rt::c_void>>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_ptr_ptr_2<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<T>>,
    rhs: Ptr<Ptr<U>>,
) {
    if (*lhs).cast() == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptr_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_derived_g_ced<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<BasicCrossThreadPersistent<DerivedGCed, T>>,
    rhs: Ptr<BasicCrossThreadPersistent<GCed, T>>,
) {
    if lhs.to_ptr().cast() == rhs.to_ptr() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_g_ced_basic_cross_thread_persistent<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<BasicCrossThreadPersistent<GCed, T>>,
    rhs: Ptr<BasicCrossThreadPersistent<GCed, T>>,
) {
    if lhs.to_ptr() == rhs.to_ptr() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_g_ced_basic_member_basic_cross_thread_persistent<T: Copy, U: Copy, V: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<BasicMember<GCed, T, U>>,
    rhs: Ptr<BasicCrossThreadPersistent<GCed, V>>,
) {
    if lhs.to_ptr() == rhs.to_ptr() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_g_ced_basic_member_basic_persistent<T: Copy, U: Copy, V: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<BasicMember<GCed, T, U>>,
    rhs: Ptr<BasicPersistent<GCed, V>>,
) {
    if eq_g_ced(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_basic_persistent<T: Copy, U: Copy, V: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<BasicPersistent<T, U>>,
    rhs: Ptr<BasicPersistent<V, U>>,
) where
    Ptr<BasicPersistent<T, U>>: EqWithP1<V, U>,
{
    if <Ptr<BasicPersistent<T, U>> as EqWithP1<V, U>>::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_sentinel_pointer_ptr<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<SentinelPointer>,
    rhs: Ptr<Ptr<T>>,
) {
    if lhs.to_ptr::<T>() == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_g_ced_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_sentinel_pointer_basic_cross_thread_persistent<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<SentinelPointer>,
    rhs: Ptr<BasicCrossThreadPersistent<GCed, T>>,
) {
    if lhs.to_ptr::<GCed>() == rhs.to_ptr() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_sentinel_pointer(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_sentinel_pointer_basic_persistent<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<SentinelPointer>,
    rhs: Ptr<BasicPersistent<GCed, T>>,
) {
    if lhs.to_ptr::<GCed>() == rhs.to_ptr() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_sentinel_pointer(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_optional<T1: Copy, T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<optional_2<T>>,
) where
    Ptr<T1>: EqWithValue<T>,
    ostream: Shl<T1> + Shl<T>,
{
    if <Ptr<T1> as EqWithValue<T>>::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_optional(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_wrap_iter<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<__wrap_iter<Ptr<T>>>,
    rhs: Ptr<__wrap_iter<Ptr<T>>>,
) {
    if eq_wrap_iter(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_array<T: Copy, const N: usize>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<array<T, N>>,
    rhs: Ptr<array<T, N>>,
) where
    ContainerPrinter: PrintValue<Ptr<array<T, N>>, array<T, N>>,
{
    if crate::lib::array::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_i32_map<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<map<i32, T, less<i32>, allocator<pair<i32, T>>>>,
    rhs: Ptr<map<i32, T, less<i32>, allocator<pair<i32, T>>>>,
) where
    pair<i32, T>: algorithm::Eq<i32, T>,
    map<i32, T, less<i32>, allocator<pair<i32, T>>>: Begin<i32, T, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>
        + End<i32, T, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
    Ptr<pair<i32, T>>: PrintTo<i32, T>,
{
    if eq_map(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_eq_nullopt_t<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<nullopt_t>,
    rhs: Ptr<optional_2<T>>,
) where
    Ptr<AssertionResult>: CmpHelperEqFailureNulloptT<T, optional_2<T>>,
{
    if eq_value(*rhs, *lhs) {
        assertion_success(ret);
        return;
    }
    <Ptr<AssertionResult> as CmpHelperEqFailureNulloptT<T, optional_2<T>>>::cmp_helper_eq_failure(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_ptrrtcvoid_g_ced<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<rt::c_void>>,
    rhs: Ptr<BasicPersistent<GCed, T>>,
) {
    if rhs.to_ptr().is_null() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_g_ced_basic_persistent(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "wasm_api_tests")]
pub unsafe fn cmp_helper_eq_ptrrtcvoid_unique_ptr<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<rt::c_void>>,
    rhs: Ptr<unique_ptr<T, destroyer>>,
) {
    if eq_unique_ptr(*rhs, Ptr::null()) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_unique_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_optional_nullopt_t<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<optional_2<T>>,
    rhs: Ptr<nullopt_t>,
) where
    Ptr<AssertionResult>: CmpHelperEqFailure<optional_2<T>>,
{
    if eq_value(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    <Ptr<AssertionResult> as CmpHelperEqFailure<optional_2<T>>>::cmp_helper_eq_failure(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_optional_2<T2: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<optional_2<T2>>,
    rhs: Ptr<T2>,
) where
    Ptr<optional_2<T2>>: EqWithValueAndValueAtomicMemoryOrder<T2>,
{
    if <Ptr<optional_2<T2>> as EqWithValueAndValueAtomicMemoryOrder<T2>>::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_7::<_, _, UniversalPrinterOptional<optional_2<T2>>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_pair<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<pair<T, U>>,
    rhs: Ptr<pair<T, U>>,
) where
    pair<T, U>: EqWithValueAndValue,
    Ptr<pair<T, U>>: PrintTo<T, U>,
{
    if <pair<T, U> as EqWithValueAndValue>::eq(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_pair(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_reverse_iterator<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<reverse_iterator<Ptr<T>>>,
    rhs: Ptr<reverse_iterator<Ptr<T>>>,
) {
    if eq_reverse_iterator_ptr(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_set<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>,
    rhs: Ptr<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>,
) where
    __equal_to: CallWithValue<T, T, T, T>,
    __tree_const_iterator<T, Ptr<U>>: Deref<T>,
    set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: Begin_2<T, U> + End_2<T, U>,
    ContainerPrinter: PrintValue<
            Ptr<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>,
            set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
        >,
{
    if crate::lib::set::eq::<_, _, U>(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_string<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<string>,
    rhs: Ptr<Ptr<i8>>,
) where
    T: Format<i8, ()>,
{
    if eq_str(lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_string::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_string_i8<const N: usize>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<string>,
    rhs: Ptr<[i8; N]>,
) {
    if eq_str(lhs, rhs.cast()) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_eq_unique_ptr<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<unique_ptr<T, U>>,
    rhs: Ptr<Ptr<rt::c_void>>,
) where
    Ptr<unique_ptr<T, U>>: PrintSmartPointer,
{
    if eq_unique_ptr(*lhs, Ptr::null()) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptrrtcvoid_unique_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_vector_3<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<vector<T, allocator<T>>>,
    rhs: Ptr<vector<T, allocator<T>>>,
) where
    Ptr<T>: EqualIterImpl<Ptr<T>, __equal_to, __identity, __equal_to>,
    ContainerPrinter: PrintValue<Ptr<vector<T, allocator<T>>>, vector<T, allocator<T>>>,
{
    if eq_2(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_vector_2<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<vector<T, allocator<T>>>,
    rhs: Ptr<vector<T, allocator<T>>>,
) where
    ContainerPrinter: PrintValue<Ptr<vector<T, allocator<T>>>, vector<T, allocator<T>>>,
{
    if crate::lib::vector::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_u8<const N: usize>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<[u8; N]>,
    rhs: Ptr<Ptr<u8>>,
) {
    if lhs.cast() == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_str(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_local<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Local<T>>,
    rhs: Ptr<Local<U>>,
) {
    if (*lhs).eq(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_traced_reference_object<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TracedReference<T>>,
    rhs: Ptr<Local<Object>>,
) {
    if v8_traced_handle::eq(lhs.base.base, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_traced_reference_traced_reference<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TracedReference<T>>,
    rhs: Ptr<TracedReference<U>>,
) {
    if crate::include::v8_traced_handle::eq(lhs.base.base, rhs.cast()) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_3<T1: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<T1>,
) where
    Ptr<T1>: EqUsize<i32>,
{
    if <Ptr<T1> as EqUsize<i32>>::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_flags<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Flags<T, U, U>>,
    rhs: Ptr<Flags<T, U, U>>,
) where
    Flags<T, U, U>: flags::Eq,
    StreamPrinter: PrintValue<Flags<T, U, U>, Flags<T, U, U>>,
{
    if <Flags<T, U, U> as flags::Eq>::eq(&(*lhs), *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_magic_numbers_for_division<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<MagicNumbersForDivision<T>>,
    rhs: Ptr<MagicNumbersForDivision<T>>,
) where
    MagicNumbersForDivision<T>: Eq,
    Ptr<ostream>: OpShl<Ptr<MagicNumbersForDivision<T>>, T>,
{
    if <MagicNumbersForDivision<T> as Eq>::eq(&(*lhs), *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_magic_numbers_for_division(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_strong_alias<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<StrongAlias<T, u32>>,
    rhs: Ptr<StrongAlias<T, u32>>,
) where
    Ptr<ostream>: gtest_printers::OpShl<StrongAlias<T, u32>, T, u32>,
{
    if strong_alias::eq_2(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_i32_unique_array(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<UniqueArray<i32>>,
    rhs: Ptr<span_2<i32, 3>>,
) {
    if eq_span(lhs, span::from_span_3(*rhs)) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_vector<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Vector<T>>,
    rhs: Ptr<Vector<T>>,
) where
    ContainerPrinter: PrintValue<Ptr<Vector<T>>, Vector<T>>,
{
    if (*lhs).eq_vector(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_4<T1: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<T1>,
) {
    if (*lhs.cast::<IteratorBase>()).eq(rhs.cast()) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_tagged<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Tagged<T>>,
    rhs: Ptr<Tagged<U>>,
) {
    if lhs.base.base.eq(rhs.base.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_object<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TaggedObject>,
    rhs: Ptr<Tagged<T>>,
) {
    if (*lhs).eq(rhs.base.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_5<T1: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<T1>,
) where
    T1: EqWithLhs,
    UniversalPrinter: Print<Ptr<T1>>,
{
    if <T1 as EqWithLhs>::eq(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq<T1: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<T1>,
) where
    Ptr<T1>: EqWithLhs,
    UniversalPrinter: Print<Ptr<T1>>,
{
    if <Ptr<T1> as EqWithLhs>::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_6<T1: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<T1>,
    rhs: Ptr<T1>,
) where
    T1: EqWithLhs,
    UniversalPrinter: Print<T1>,
{
    if <T1 as EqWithLhs>::eq(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_const_iterator<const N: usize, const M: usize>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<KnaMapConstIterator<i32, i32, N, LeafNode_2<i32, i32, N>, M>>,
    rhs: Ptr<KnaMapConstIterator<i32, i32, N, LeafNode_2<i32, i32, N>, M>>,
) {
    if (*lhs).eq(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_7(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u32>,
    rhs: Ptr<u32>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_10(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_fn<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Option<T>>,
    rhs: Ptr<Option<T>>,
) where
    FunctionPointerPrinter: PrintValueWithValue<T>,
{
    if rt::fn_address(*lhs) == rt::fn_address(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_void_ptr<T: Copy>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<Ptr<rt::c_void>>,
    rhs: Ptr<Ptr<T>>,
) {
    if *lhs == (*rhs).cast() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptr_void(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub trait EqWithValueAndValueAtomicMemoryOrder<_Tp>: Sized {
    unsafe fn eq(__x: Self, __v: Ptr<_Tp>) -> bool;
}

pub trait EqWithValue<_Up>: Sized {
    unsafe fn eq(__v: Self, __x: Ptr<optional_2<_Up>>) -> bool;
}

pub trait EqWithValueAndValue: Sized {
    unsafe fn eq(__x: Self, __y: Self) -> bool;
}

#[cfg(feature = "testing")]
impl<T: Copy> CmpHelperEq<Ptr<T>, Ptr<T>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<T>>,
        rhs: Ptr<Ptr<T>>,
    ) {
        cmp_helper_eq_ptr_ptr::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<DoublyThreadedListTestIteratorTestTestTestBodyElem, DoublyThreadedListTestIteratorTestTestTestBodyElem, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>, rhs: Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>) = cmp_helper_eq_test_body_elem_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<DoublyThreadedListTestBasicTestTestTestBodyElem, DoublyThreadedListTestBasicTestTestTestBodyElem, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, rhs: Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>) = cmp_helper_eq_test_body_elem);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<bool, bool, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<bool>, rhs: Ptr<bool>) = cmp_helper_eq_bool);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<bool, i32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<bool>, rhs: Ptr<i32>) = cmp_helper_eq_bool_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<bool, SourceLocation, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<bool>, rhs: Ptr<SourceLocation>) = cmp_helper_eq_bool_source_location);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i8, i8, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i8>, rhs: Ptr<i8>) = cmp_helper_eq_i8_i8);

#[cfg(feature = "unittests")]
impl<const N: usize> CmpHelperEq<[i8; N], string, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<[i8; N]>,
        rhs: Ptr<string>,
    ) {
        cmp_helper_eq_i8_string::<N>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<[i8; 1], Ptr<i8>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<[i8; 1]>, rhs: Ptr<Ptr<i8>>) = cmp_helper_eq_i8_array);

#[cfg(feature = "unittests")]
impl<const N: usize> CmpHelperEq<[i8; N], string_view, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<[i8; N]>,
        rhs: Ptr<string_view>,
    ) {
        cmp_helper_eq_i8_string_view::<N>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<Ptr<i8>, string, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<Ptr<i8>>, rhs: Ptr<string>) = cmp_helper_eq_str_string);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<Ptr<i8>, string_view, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<Ptr<i8>>, rhs: Ptr<string_view>) = cmp_helper_eq_str_string_view);

#[cfg(feature = "unittests")]
impl CmpHelperEq<Ptr<i32>, [i32; 3], ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<i32>>,
        rhs: Ptr<[i32; 3]>,
    ) {
        cmp_helper_eq_i32_ptr(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<Ptr<rt::c_void>, StackSlot, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<Ptr<rt::c_void>>, rhs: Ptr<StackSlot>) = cmp_helper_eq_void);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<DetailLevel, DetailLevel, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<DetailLevel>, rhs: Ptr<DetailLevel>) = cmp_helper_eq_detail_level);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<Ptr<CompactableGCed>, BasicMemberCompactableGCed, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<Ptr<CompactableGCed>>, rhs: Ptr<BasicMemberCompactableGCed>) = cmp_helper_eq_compactable_g_ced_ptr);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<AgeTableAge, AgeTableAge, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<AgeTableAge>, rhs: Ptr<AgeTableAge>) = cmp_helper_eq_age_table_age);

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<BasicCrossThreadPersistent<DerivedGCed, T>, BasicCrossThreadPersistent<GCed, T>, ()>
    for Ptr<AssertionResult>
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<BasicCrossThreadPersistent<DerivedGCed, T>>,
        rhs: Ptr<BasicCrossThreadPersistent<GCed, T>>,
    ) {
        cmp_helper_eq_derived_g_ced::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<BasicCrossThreadPersistent<GCed, T>, BasicCrossThreadPersistent<GCed, T>, ()>
    for Ptr<AssertionResult>
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<BasicCrossThreadPersistent<GCed, T>>,
        rhs: Ptr<BasicCrossThreadPersistent<GCed, T>>,
    ) {
        cmp_helper_eq_g_ced_basic_cross_thread_persistent::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<BasicMemberCompactableGCed, Ptr<CompactableGCed>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<BasicMemberCompactableGCed>, rhs: Ptr<Ptr<CompactableGCed>>) = cmp_helper_eq_compactable_g_ced_basic_member);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> CmpHelperEq<BasicMember<GCed, T, U>, BasicCrossThreadPersistent<GCed, V>, ()>
    for Ptr<AssertionResult>
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<BasicMember<GCed, T, U>>,
        rhs: Ptr<BasicCrossThreadPersistent<GCed, V>>,
    ) {
        cmp_helper_eq_g_ced_basic_member_basic_cross_thread_persistent::<T, U, V>(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> CmpHelperEq<BasicMember<GCed, T, U>, BasicPersistent<GCed, V>, ()>
    for Ptr<AssertionResult>
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<BasicMember<GCed, T, U>>,
        rhs: Ptr<BasicPersistent<GCed, V>>,
    ) {
        cmp_helper_eq_g_ced_basic_member_basic_persistent::<T, U, V>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> CmpHelperEq<BasicPersistent<T, U>, BasicPersistent<V, U>, ()> for Ptr<AssertionResult>
where
    Ptr<BasicPersistent<T, U>>: EqWithP1<V, U>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<BasicPersistent<T, U>>,
        rhs: Ptr<BasicPersistent<V, U>>,
    ) {
        cmp_helper_eq_basic_persistent::<T, U, V>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<SentinelPointer, Ptr<T>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<SentinelPointer>,
        rhs: Ptr<Ptr<T>>,
    ) {
        cmp_helper_eq_sentinel_pointer_ptr::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<SentinelPointer, BasicCrossThreadPersistent<GCed, T>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<SentinelPointer>,
        rhs: Ptr<BasicCrossThreadPersistent<GCed, T>>,
    ) {
        cmp_helper_eq_sentinel_pointer_basic_cross_thread_persistent::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<SentinelPointer, MemberWithCustomBarrier, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<SentinelPointer>, rhs: Ptr<MemberWithCustomBarrier>) = cmp_helper_eq_sentinel_pointer);

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<SentinelPointer, BasicPersistent<GCed, T>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<SentinelPointer>,
        rhs: Ptr<BasicPersistent<GCed, T>>,
    ) {
        cmp_helper_eq_sentinel_pointer_basic_persistent::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<WriteBarrierType, WriteBarrierType, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<WriteBarrierType>, rhs: Ptr<WriteBarrierType>) = cmp_helper_eq_write_barrier_type);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<f64, f64, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<f64>, rhs: Ptr<f64>) = cmp_helper_eq_f64_f64);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<f64, i32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<f64>, rhs: Ptr<i32>) = cmp_helper_eq_i32_f64);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<f64, usize, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<f64>, rhs: Ptr<usize>) = cmp_helper_eq_usize_f64);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<f32, f32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<f32>, rhs: Ptr<f32>) = cmp_helper_eq_f32);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i32, i8, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i32>, rhs: Ptr<i8>) = cmp_helper_eq_i8);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i32, f64, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i32>, rhs: Ptr<f64>) = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_eq_i32_f64);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i32, i32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i32>, rhs: Ptr<i32>) = cmp_helper_eq_i32_i32);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i32, isize, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i32>, rhs: Ptr<isize>) = cmp_helper_eq_isize_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i32, i16, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i32>, rhs: Ptr<i16>) = cmp_helper_eq_i32_i16);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i32, u8, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i32>, rhs: Ptr<u8>) = cmp_helper_eq_i32_u8);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i32, u16, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i32>, rhs: Ptr<u16>) = cmp_helper_eq_i32_u16);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i32, MemoryReducerId, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i32>, rhs: Ptr<MemoryReducerId>) = cmp_helper_eq_i32_memory_reducer_id);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i32, DiagnosticSeverity, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i32>, rhs: Ptr<DiagnosticSeverity>) = cmp_helper_eq_i32_diagnostic_severity);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i64, i64, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i64>, rhs: Ptr<i64>) = cmp_helper_eq_i64);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<isize, i32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<isize>, rhs: Ptr<i32>) = cmp_helper_eq_i32_isize);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<isize, u32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<isize>, rhs: Ptr<u32>) = cmp_helper_eq_isize);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i16, i32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i16>, rhs: Ptr<i32>) = cmp_helper_eq_i16_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i16, i16, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i16>, rhs: Ptr<i16>) = cmp_helper_eq_i16_i16);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<i8, i32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<i8>, rhs: Ptr<i32>) = cmp_helper_eq_i8_i32);

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<__wrap_iter<Ptr<T>>, __wrap_iter<Ptr<T>>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<__wrap_iter<Ptr<T>>>,
        rhs: Ptr<__wrap_iter<Ptr<T>>>,
    ) {
        cmp_helper_eq_wrap_iter::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize> CmpHelperEq<array<T, N>, array<T, N>, ()> for Ptr<AssertionResult>
where
    ContainerPrinter: PrintValue<Ptr<array<T, N>>, array<T, N>>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<array<T, N>>,
        rhs: Ptr<array<T, N>>,
    ) {
        cmp_helper_eq_array::<T, N>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<AtomicJobState, JobState, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<AtomicJobState>, rhs: Ptr<JobState>) = cmp_helper_eq_job_state);

#[cfg(feature = "unittests")]
impl<T: Copy>
    CmpHelperEq<map<i32, T, less<i32>, allocator<pair<i32, T>>>, map<i32, T, less<i32>, allocator<pair<i32, T>>>, ()>
    for Ptr<AssertionResult>
where
    pair<i32, T>: algorithm::Eq<i32, T>,
    map<i32, T, less<i32>, allocator<pair<i32, T>>>: Begin<i32, T, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>
        + End<i32, T, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
    Ptr<pair<i32, T>>: PrintTo<i32, T>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<map<i32, T, less<i32>, allocator<pair<i32, T>>>>,
        rhs: Ptr<map<i32, T, less<i32>, allocator<pair<i32, T>>>>,
    ) {
        cmp_helper_eq_i32_map::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy> CmpHelperEq<nullopt_t, optional_2<T>, ()> for Ptr<AssertionResult>
where
    Self: CmpHelperEqFailureNulloptT<T, optional_2<T>>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<nullopt_t>,
        rhs: Ptr<optional_2<T>>,
    ) {
        cmp_helper_eq_nullopt_t::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<Ptr<rt::c_void>, BasicPersistent<GCed, T>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<rt::c_void>>,
        rhs: Ptr<BasicPersistent<GCed, T>>,
    ) {
        cmp_helper_eq_ptrrtcvoid_g_ced::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "wasm_api_tests")]
impl<T: Copy> CmpHelperEq<Ptr<rt::c_void>, unique_ptr<T, destroyer>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<rt::c_void>>,
        rhs: Ptr<unique_ptr<T, destroyer>>,
    ) {
        cmp_helper_eq_ptrrtcvoid_unique_ptr::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<OptionalStringBasicString, nullopt_t, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<OptionalStringBasicString>, rhs: Ptr<nullopt_t>) = cmp_helper_eq_string_optional);

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<optional_2<T>, nullopt_t, ()> for Ptr<AssertionResult>
where
    Self: CmpHelperEqFailure<optional_2<T>>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<optional_2<T>>,
        rhs: Ptr<nullopt_t>,
    ) {
        cmp_helper_eq_optional_nullopt_t::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CmpHelperEq<pair<T, U>, pair<T, U>, ()> for Ptr<AssertionResult>
where
    pair<T, U>: EqWithValueAndValue,
    Ptr<pair<T, U>>: PrintTo<T, U>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<pair<T, U>>,
        rhs: Ptr<pair<T, U>>,
    ) {
        cmp_helper_eq_pair::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<span_2<i32, 3>, UniqueArray<i32>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<span_2<i32, 3>>, rhs: Ptr<UniqueArray<i32>>) = cmp_helper_eq_i32_span);

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<string, Ptr<i8>, T> for Ptr<AssertionResult>
where
    T: Format<i8, ()>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<string>,
        rhs: Ptr<Ptr<i8>>,
    ) {
        cmp_helper_eq_string::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> CmpHelperEq<string, [i8; N], ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<string>,
        rhs: Ptr<[i8; N]>,
    ) {
        cmp_helper_eq_string_i8::<N>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<string_view, [i8; 16], ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<string_view>, rhs: Ptr<[i8; 16]>) = cmp_helper_eq_string_view);

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy> CmpHelperEq<unique_ptr<T, U>, Ptr<rt::c_void>, ()> for Ptr<AssertionResult>
where
    Ptr<unique_ptr<T, U>>: PrintSmartPointer,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<unique_ptr<T, U>>,
        rhs: Ptr<Ptr<rt::c_void>>,
    ) {
        cmp_helper_eq_unique_ptr::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<vector<T, allocator<T>>, vector<T, allocator<T>>, ()> for Ptr<AssertionResult>
where
    ContainerPrinter: PrintValue<Ptr<vector<T, allocator<T>>>, vector<T, allocator<T>>>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<vector<T, allocator<T>>>,
        rhs: Ptr<vector<T, allocator<T>>>,
    ) {
        cmp_helper_eq_vector_2::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u8, i32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u8>, rhs: Ptr<i32>) = cmp_helper_eq_u8_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u8, u8, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u8>, rhs: Ptr<u8>) = cmp_helper_eq_u8_u8);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u8, u32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u8>, rhs: Ptr<u32>) = cmp_helper_eq_u8_u32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u8, usize, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u8>, rhs: Ptr<usize>) = cmp_helper_eq_u8_usize);

#[cfg(feature = "unittests")]
impl<const N: usize> CmpHelperEq<[u8; N], Ptr<u8>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<[u8; N]>,
        rhs: Ptr<Ptr<u8>>,
    ) {
        cmp_helper_eq_u8::<N>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u32, f64, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u32>, rhs: Ptr<f64>) = cmp_helper_eq_u32_f64);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u32, isize, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u32>, rhs: Ptr<isize>) = cmp_helper_eq_u32_isize);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u32, atomic<usize, __atomic_base<usize>>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u32>, rhs: Ptr<atomic<usize, __atomic_base<usize>>>) = cmp_helper_eq_u32_usize);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u32, u8, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u32>, rhs: Ptr<u8>) = cmp_helper_eq_u32_u8);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u32, usize, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u32>, rhs: Ptr<usize>) = cmp_helper_eq_usize_u32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u64, u64, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u64>, rhs: Ptr<u64>) = cmp_helper_eq_u64);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<usize, f64, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<usize>, rhs: Ptr<f64>) = cmp_helper_eq_f64_usize);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<usize, u8, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<usize>, rhs: Ptr<u8>) = cmp_helper_eq_usize);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<usize, u32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<usize>, rhs: Ptr<u32>) = gtest::cmp_helper_eq_u32_usize);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<usize, usize, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<usize>, rhs: Ptr<usize>) = cmp_helper_eq_usize_usize);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u16, i32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u16>, rhs: Ptr<i32>) = cmp_helper_eq_u16_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u16, u32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u16>, rhs: Ptr<u32>) = cmp_helper_eq_u16_u32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<u16, u16, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u16>, rhs: Ptr<u16>) = cmp_helper_eq_u16_u16);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<CrashKeySize, CrashKeySize, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<CrashKeySize>, rhs: Ptr<CrashKeySize>) = cmp_helper_eq_crash_key_size);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CmpHelperEq<Local<T>, Local<U>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Local<T>>,
        rhs: Ptr<Local<U>>,
    ) {
        cmp_helper_eq_local::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<Maybe<bool>, Maybe<bool>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<Maybe<bool>>, rhs: Ptr<Maybe<bool>>) = cmp_helper_eq_bool_maybe);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<MicrotasksPolicy, MicrotasksPolicy, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<MicrotasksPolicy>, rhs: Ptr<MicrotasksPolicy>) = cmp_helper_eq_microtasks_policy);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<PagePermissions, PagePermissions, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<PagePermissions>, rhs: Ptr<PagePermissions>) = cmp_helper_eq_page_permissions);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<PromiseState, PromiseState, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<PromiseState>, rhs: Ptr<PromiseState>) = cmp_helper_eq_promise_state);

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<TracedReference<T>, Local<Object>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<TracedReference<T>>,
        rhs: Ptr<Local<Object>>,
    ) {
        cmp_helper_eq_traced_reference_object::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CmpHelperEq<TracedReference<T>, TracedReference<U>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<TracedReference<T>>,
        rhs: Ptr<TracedReference<U>>,
    ) {
        cmp_helper_eq_traced_reference_traced_reference::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<TracedReferenceBase, Local<Object>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<TracedReferenceBase>, rhs: Ptr<Local<Object>>) = cmp_helper_eq_traced_reference_base);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<Flag1, i32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<Flag1>, rhs: Ptr<i32>) = cmp_helper_eq_flag1);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<TestFlag, TestFlag, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<TestFlag>, rhs: Ptr<TestFlag>) = cmp_helper_eq_test_flag);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<Option_, i32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<Option_>, rhs: Ptr<i32>) = cmp_helper_eq_option);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<AddressRegion, AddressRegion, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<AddressRegion>, rhs: Ptr<AddressRegion>) = cmp_helper_eq_address_region);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CmpHelperEq<Flags<T, U, U>, Flags<T, U, U>, ()> for Ptr<AssertionResult>
where
    Flags<T, U, U>: flags::Eq,
    StreamPrinter: PrintValue<Flags<T, U, U>, Flags<T, U, U>>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Flags<T, U, U>>,
        rhs: Ptr<Flags<T, U, U>>,
    ) {
        cmp_helper_eq_flags::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<MagicNumbersForDivision<T>, MagicNumbersForDivision<T>, ()> for Ptr<AssertionResult>
where
    MagicNumbersForDivision<T>: Eq,
    Ptr<ostream>: OpShl<Ptr<MagicNumbersForDivision<T>>, T>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<MagicNumbersForDivision<T>>,
        rhs: Ptr<MagicNumbersForDivision<T>>,
    ) {
        cmp_helper_eq_magic_numbers_for_division::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<MemoryProtectionKeyPermission, MemoryProtectionKeyPermission, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<MemoryProtectionKeyPermission>, rhs: Ptr<MemoryProtectionKeyPermission>) = cmp_helper_eq_memory_protection_key_permission);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<SmallMapIteratorI8, SmallMapIteratorI8, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<SmallMapIteratorI8>, rhs: Ptr<SmallMapIteratorI8>) = cmp_helper_eq_small_map_iterator);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<StackSlot, Ptr<rt::c_void>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<StackSlot>, rhs: Ptr<Ptr<rt::c_void>>) = cmp_helper_eq_stack_slot);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>, ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>>, rhs: Ptr<ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>>) = cmp_helper_eq_threaded_list_base_iterator);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<Time, Time, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<Time>, rhs: Ptr<Time>) = cmp_helper_eq_time);
#[cfg(feature = "testing")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<TimeDelta, TimeDelta, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<TimeDelta>, rhs: Ptr<TimeDelta>) = cmp_helper_eq_time_delta);

#[cfg(feature = "unittests")]
impl CmpHelperEq<UniqueArray<i32>, span_2<i32, 3>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<UniqueArray<i32>>,
        rhs: Ptr<span_2<i32, 3>>,
    ) {
        cmp_helper_eq_i32_unique_array(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<Vector<T>, Vector<T>, ()> for Ptr<AssertionResult>
where
    ContainerPrinter: PrintValue<Ptr<Vector<T>>, Vector<T>>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Vector<T>>,
        rhs: Ptr<Vector<T>>,
    ) {
        cmp_helper_eq_vector::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<Vector<u8>, UniqueArray<u8>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<Vector<u8>>, rhs: Ptr<UniqueArray<u8>>) = cmp_helper_eq_u8_vector);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<AllocationSpace, AllocationSpace, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<AllocationSpace>, rhs: Ptr<AllocationSpace>) = cmp_helper_eq_allocation_space);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<BranchHint, BranchHint, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<BranchHint>, rhs: Ptr<BranchHint>) = cmp_helper_eq_branch_hint);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<DwarfOpcodes, DwarfOpcodes, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<DwarfOpcodes>, rhs: Ptr<DwarfOpcodes>) = cmp_helper_eq_dwarf_opcodes);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ElementsKind, ElementsKind, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ElementsKind>, rhs: Ptr<ElementsKind>) = cmp_helper_eq_elements_kind);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ExtendedMapKind, ExtendedMapKind, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ExtendedMapKind>, rhs: Ptr<ExtendedMapKind>) = cmp_helper_eq_extended_map_kind);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<FlagValue<u32>, f64, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<FlagValue<u32>>, rhs: Ptr<f64>) = cmp_helper_eq_u32_flag_value);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<FunctionSyntaxKind, FunctionSyntaxKind, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<FunctionSyntaxKind>, rhs: Ptr<FunctionSyntaxKind>) = cmp_helper_eq_function_syntax_kind);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<HeapEntryType, HeapEntryType, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<HeapEntryType>, rhs: Ptr<HeapEntryType>) = cmp_helper_eq_heap_entry_type);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<HeapGraphEdgeType, HeapGraphEdgeType, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<HeapGraphEdgeType>, rhs: Ptr<HeapGraphEdgeType>) = cmp_helper_eq_heap_graph_edge_type);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<InlineCacheState, InlineCacheState, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<InlineCacheState>, rhs: Ptr<InlineCacheState>) = cmp_helper_eq_inline_cache_state);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<LanguageMode, LanguageMode, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<LanguageMode>, rhs: Ptr<LanguageMode>) = cmp_helper_eq_language_mode);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<MachineRepresentation, MachineRepresentation, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<MachineRepresentation>, rhs: Ptr<MachineRepresentation>) = cmp_helper_eq_machine_representation);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<MachineType, MachineType, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<MachineType>, rhs: Ptr<MachineType>) = cmp_helper_eq_machine_type);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<MemoryReducerId, MemoryReducerId, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<MemoryReducerId>, rhs: Ptr<MemoryReducerId>) = cmp_helper_eq_memory_reducer_id);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ParseRestriction, ParseRestriction, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ParseRestriction>, rhs: Ptr<ParseRestriction>) = cmp_helper_eq_parse_restriction);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<RoundingMode, i32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<RoundingMode>, rhs: Ptr<i32>) = cmp_helper_eq_rounding_mode);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<FunctionId, FunctionId, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<FunctionId>, rhs: Ptr<FunctionId>) = cmp_helper_eq_function_id);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ScopeInfoFlags, ScopeInfoFlags, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ScopeInfoFlags>, rhs: Ptr<ScopeInfoFlags>) = cmp_helper_eq_scope_info_flags);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ScopeType, i32, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ScopeType>, rhs: Ptr<i32>) = cmp_helper_eq_scope_type_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ScopeType, ScopeType, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ScopeType>, rhs: Ptr<ScopeType>) = cmp_helper_eq_scope_type_scope_type);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<CompilationKind, CompilationKind, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<CompilationKind>, rhs: Ptr<CompilationKind>) = cmp_helper_eq_compilation_kind);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<SegmentedTableBaseSegmentBase, SegmentedTableBaseSegmentBase, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<SegmentedTableBaseSegmentBase>, rhs: Ptr<SegmentedTableBaseSegmentBase>) = cmp_helper_eq_segment_base);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CmpHelperEq<Tagged<T>, Tagged<U>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Tagged<T>>,
        rhs: Ptr<Tagged<U>>,
    ) {
        cmp_helper_eq_tagged::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<TaggedHeapObject, TaggedHeapObject, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<TaggedHeapObject>, rhs: Ptr<TaggedHeapObject>) = cmp_helper_eq_heap_object);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<Tagged<Map>, TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<Tagged<Map>>, rhs: Ptr<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>) = cmp_helper_eq_map);

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<TaggedObject, Tagged<T>, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<TaggedObject>,
        rhs: Ptr<Tagged<T>>,
    ) {
        cmp_helper_eq_object::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<TaggedObject, TaggedObject, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<TaggedObject>, rhs: Ptr<TaggedObject>) = cmp_helper_eq_object_object);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<TaggedObject, TaggedSmi, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<TaggedObject>, rhs: Ptr<TaggedSmi>) = cmp_helper_eq_object_smi);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>>, TaggedObject, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>>>, rhs: Ptr<TaggedObject>) = cmp_helper_eq_weak_array_list);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<TaggedSmi, TaggedSmi, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<TaggedSmi>, rhs: Ptr<TaggedSmi>) = cmp_helper_eq_smi_smi);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<TaggedSmi, TaggedUnion<Number, TaggedObject>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<TaggedSmi>, rhs: Ptr<TaggedUnion<Number, TaggedObject>>) = cmp_helper_eq_smi_number);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>, rhs: Ptr<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>) = cmp_helper_eq_maybe_object);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<TryAbortResult, TryAbortResult, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<TryAbortResult>, rhs: Ptr<TryAbortResult>) = cmp_helper_eq_try_abort_result);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<VariableAllocationInfo, VariableAllocationInfo, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<VariableAllocationInfo>, rhs: Ptr<VariableAllocationInfo>) = cmp_helper_eq_variable_allocation_info);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<VariableLocation, VariableLocation, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<VariableLocation>, rhs: Ptr<VariableLocation>) = cmp_helper_eq_variable_location);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<VariableMode, VariableMode, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<VariableMode>, rhs: Ptr<VariableMode>) = cmp_helper_eq_variable_mode);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<AddressingMode, AddressingMode, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<AddressingMode>, rhs: Ptr<AddressingMode>) = cmp_helper_eq_addressing_mode);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ArchOpcode, ArchOpcode, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ArchOpcode>, rhs: Ptr<ArchOpcode>) = cmp_helper_eq_arch_opcode);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<DisplacementMode, DisplacementMode, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<DisplacementMode>, rhs: Ptr<DisplacementMode>) = cmp_helper_eq_displacement_mode);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<FlagsCondition, FlagsCondition, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<FlagsCondition>, rhs: Ptr<FlagsCondition>) = cmp_helper_eq_flags_condition);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<FlagsMode, FlagsMode, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<FlagsMode>, rhs: Ptr<FlagsMode>) = cmp_helper_eq_flags_mode);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<InstructionOperandKind, InstructionOperandKind, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<InstructionOperandKind>, rhs: Ptr<InstructionOperandKind>) = cmp_helper_eq_instruction_operand_kind);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<IrOpcodeValue, u16, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<IrOpcodeValue>, rhs: Ptr<u16>) = cmp_helper_eq_ir_opcode_value_u16);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<IrOpcodeValue, IrOpcodeValue, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<IrOpcodeValue>, rhs: Ptr<IrOpcodeValue>) = cmp_helper_eq_ir_opcode_value_ir_opcode_value);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<LaneSize, LaneSize, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<LaneSize>, rhs: Ptr<LaneSize>) = cmp_helper_eq_lane_size);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<InputsConstIterator, InputsConstIterator, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<InputsConstIterator>, rhs: Ptr<InputsConstIterator>) = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_eq_const_iterator);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<UsesConstIterator, UsesConstIterator, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<UsesConstIterator>, rhs: Ptr<UsesConstIterator>) = cmp_helper_eq_const_iterator_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<NumberOperationHint, NumberOperationHint, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<NumberOperationHint>, rhs: Ptr<NumberOperationHint>) = cmp_helper_eq_number_operation_hint);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<OperatorProperty, Flags<OperatorProperty, u8>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<OperatorProperty>, rhs: Ptr<Flags<OperatorProperty, u8>>) = cmp_helper_eq_operator_property);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<RecordWriteMode, RecordWriteMode, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<RecordWriteMode>, rhs: Ptr<RecordWriteMode>) = cmp_helper_eq_record_write_mode);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<CanonicalShuffle, CanonicalShuffle, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<CanonicalShuffle>, rhs: Ptr<CanonicalShuffle>) = cmp_helper_eq_canonical_shuffle);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<VectorLength, VectorLength, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<VectorLength>, rhs: Ptr<VectorLength>) = cmp_helper_eq_vector_length);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<WriteBarrierKind, WriteBarrierKind, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<WriteBarrierKind>, rhs: Ptr<WriteBarrierKind>) = cmp_helper_eq_write_barrier_kind);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<BlockIndex, BlockIndex, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<BlockIndex>, rhs: Ptr<BlockIndex>) = cmp_helper_eq_block_index);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ComparisonOpKind, ComparisonOpKind, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ComparisonOpKind>, rhs: Ptr<ComparisonOpKind>) = cmp_helper_eq_comparison_op_kind);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ConstantOpKind, ConstantOpKind, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ConstantOpKind>, rhs: Ptr<ConstantOpKind>) = cmp_helper_eq_constant_op_kind);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<LoadOpKind, LoadOpKind, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<LoadOpKind>, rhs: Ptr<LoadOpKind>) = cmp_helper_eq_load_op_kind);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<OpIndex, OpIndex, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<OpIndex>, rhs: Ptr<OpIndex>) = cmp_helper_eq_op_index);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<RegisterRepresentation, RegisterRepresentation, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<RegisterRepresentation>, rhs: Ptr<RegisterRepresentation>) = cmp_helper_eq_register_representation);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<SnapshotTableSnapshot<i32>, SnapshotTableSnapshot<i32>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<SnapshotTableSnapshot<i32>>, rhs: Ptr<SnapshotTableSnapshot<i32>>) = cmp_helper_eq_snapshot_table_snapshot);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>, rhs: Ptr<SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>) = cmp_helper_eq_i32_snapshot_table_key);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<Bytecode, Bytecode, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<Bytecode>, rhs: Ptr<Bytecode>) = cmp_helper_eq_bytecode);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<HAMTIterator<i32, i32>, HAMTIterator<i32, i32>, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<HAMTIterator<i32, i32>>, rhs: Ptr<HAMTIterator<i32, i32>>) = cmp_helper_eq_hamt_iterator);

#[cfg(feature = "unittests")]
impl<const N: usize, const M: usize>
    CmpHelperEq<
        KnaMapConstIterator<i32, i32, N, LeafNode_2<i32, i32, N>, M>,
        KnaMapConstIterator<i32, i32, N, LeafNode_2<i32, i32, N>, M>,
        (),
    > for Ptr<AssertionResult>
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<KnaMapConstIterator<i32, i32, N, LeafNode_2<i32, i32, N>, M>>,
        rhs: Ptr<KnaMapConstIterator<i32, i32, N, LeafNode_2<i32, i32, N>, M>>,
    ) {
        cmp_helper_eq_const_iterator::<N, M>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<KnaMapIteratorI32, KnaMapConstIteratorI32KnaMap, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<KnaMapIteratorI32>, rhs: Ptr<KnaMapConstIteratorI32KnaMap>) = cmp_helper_eq_kna_map_iterator);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<LineAndColumn, LineAndColumn, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<LineAndColumn>, rhs: Ptr<LineAndColumn>) = cmp_helper_eq_line_and_column);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<SourcePosition, SourcePosition, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<SourcePosition>, rhs: Ptr<SourcePosition>) = cmp_helper_eq_source_position);

#[cfg(feature = "unittests")]
impl CmpHelperEq<u32, u32, ()> for Ptr<AssertionResult> {
    #[inline(always)]
    unsafe fn cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<u32>, rhs: Ptr<u32>) {
        cmp_helper_eq_7(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<CallTarget, CallTarget, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<CallTarget>, rhs: Ptr<CallTarget>) = cmp_helper_eq_call_target);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<CanonicalTypeIndex, CanonicalTypeIndex, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<CanonicalTypeIndex>, rhs: Ptr<CanonicalTypeIndex>) = cmp_helper_eq_canonical_type_index);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<HeapType, HeapType, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<HeapType>, rhs: Ptr<HeapType>) = cmp_helper_eq_heap_type);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<IndependentHeapType, ValueType, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<IndependentHeapType>, rhs: Ptr<ValueType>) = cmp_helper_eq_independent_heap_type);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<IndependentValueType, ValueType, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<IndependentValueType>, rhs: Ptr<ValueType>) = cmp_helper_eq_independent_value_type);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<LiftoffRegList, LiftoffRegList, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<LiftoffRegList>, rhs: Ptr<LiftoffRegList>) = cmp_helper_eq_liftoff_reg_list);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ValueType, IndependentHeapType, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ValueType>, rhs: Ptr<IndependentHeapType>) = cmp_helper_eq_value_type_independent_heap_type);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ValueType, ValueType, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ValueType>, rhs: Ptr<ValueType>) = cmp_helper_eq_value_type_value_type);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<WasmDebugSymbolsType, WasmDebugSymbolsType, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<WasmDebugSymbolsType>, rhs: Ptr<WasmDebugSymbolsType>) = cmp_helper_eq_wasm_debug_symbols_type);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<CBORTokenTag, CBORTokenTag, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<CBORTokenTag>, rhs: Ptr<CBORTokenTag>) = cmp_helper_eq_cbor_token_tag);

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<Option<T>, Option<T>, ()> for Ptr<AssertionResult>
where
    FunctionPointerPrinter: PrintValueWithValue<T>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Option<T>>,
        rhs: Ptr<Option<T>>,
    ) {
        cmp_helper_eq_fn::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "wasm_api_tests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ExternKind, ExternKind, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ExternKind>, rhs: Ptr<ExternKind>) = cmp_helper_eq_extern_kind);
#[cfg(feature = "wasm_api_tests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<Mutability, Mutability, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<Mutability>, rhs: Ptr<Mutability>) = cmp_helper_eq_mutability);
#[cfg(feature = "wasm_api_tests")]
rt::forward!(Ptr<AssertionResult> as CmpHelperEq<ValKind, ValKind, ()>: cmp_helper_eq(ret: Self, lhs_expression: Ptr<i8>, rhs_expression: Ptr<i8>, lhs: Ptr<ValKind>, rhs: Ptr<ValKind>) = cmp_helper_eq_val_kind);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqHelper {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl EqHelper {
    /// This templatized version is for the general case.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn compare<T1: Copy, T2: Copy, T: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<T1>,
        rhs: Ptr<T2>,
    ) where
        Ptr<AssertionResult>: CmpHelperEq<T1, T2, T>,
    {
        <Ptr<AssertionResult> as CmpHelperEq<T1, T2, T>>::cmp_helper_eq(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_ptr_ptrrtcvoid<T: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<T>>,
        rhs: Ptr<Ptr<rt::c_void>>,
    ) {
        cmp_helper_eq_ptr_ptrrtcvoid(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_ptr_void<T: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<T>>,
        rhs: Ptr<Ptr<rt::c_void>>,
    ) {
        cmp_helper_eq_ptr_void(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_3<T: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<i8>>,
        rhs: Ptr<Ptr<i8>>,
    ) where
        T: Format<i8, ()>,
    {
        cmp_helper_eq_2::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn compare_void_void(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<rt::c_void>>,
        rhs: Ptr<Ptr<rt::c_void>>,
    ) {
        cmp_helper_eq_void_void(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_ptr_ptr<T: Copy, U: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<T>>,
        rhs: Ptr<Ptr<U>>,
    ) {
        cmp_helper_eq_ptr_ptr_2(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_optional<T1: Copy, T: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<T1>,
        rhs: Ptr<optional_2<T>>,
    ) where
        Ptr<T1>: EqWithValue<T>,
        ostream: Shl<T1> + Shl<T>,
    {
        cmp_helper_eq_optional(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_optional_2<T2: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<optional_2<T2>>,
        rhs: Ptr<T2>,
    ) where
        Ptr<optional_2<T2>>: EqWithValueAndValueAtomicMemoryOrder<T2>,
    {
        cmp_helper_eq_optional_2(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_reverse_iterator<T: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<reverse_iterator<Ptr<T>>>,
        rhs: Ptr<reverse_iterator<Ptr<T>>>,
    ) {
        cmp_helper_eq_reverse_iterator(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_set<T: Copy, U: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>,
        rhs: Ptr<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>,
    ) where
        __equal_to: CallWithValue<T, T, T, T>,
        __tree_const_iterator<T, Ptr<U>>: Deref<T>,
        set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: Begin_2<T, U> + End_2<T, U>,
        ContainerPrinter: PrintValue<
                Ptr<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>,
                set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
            >,
    {
        cmp_helper_eq_set::<_, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_vector<T: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<vector<T, allocator<T>>>,
        rhs: Ptr<vector<T, allocator<T>>>,
    ) where
        Ptr<T>: EqualIterImpl<Ptr<T>, __equal_to, __identity, __equal_to>,
        ContainerPrinter: PrintValue<Ptr<vector<T, allocator<T>>>, vector<T, allocator<T>>>,
    {
        cmp_helper_eq_vector_3(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_2<T1: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<T1>,
        rhs: Ptr<T1>,
    ) where
        Ptr<T1>: EqUsize<i32>,
    {
        cmp_helper_eq_3(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_strong_alias<T: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<StrongAlias<T, u32>>,
        rhs: Ptr<StrongAlias<T, u32>>,
    ) where
        Ptr<ostream>: gtest_printers::OpShl<StrongAlias<T, u32>, T, u32>,
    {
        cmp_helper_eq_strong_alias(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_6<T1: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<T1>,
        rhs: Ptr<T1>,
    ) {
        cmp_helper_eq_4(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_7<T1: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<T1>,
        rhs: Ptr<T1>,
    ) where
        T1: EqWithLhs,
        UniversalPrinter: Print<Ptr<T1>>,
    {
        cmp_helper_eq_5(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_5<T1: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<T1>,
        rhs: Ptr<T1>,
    ) where
        Ptr<T1>: EqWithLhs,
        UniversalPrinter: Print<Ptr<T1>>,
    {
        cmp_helper_eq(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_4<T1: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<T1>,
        rhs: Ptr<T1>,
    ) where
        T1: EqWithLhs,
        UniversalPrinter: Print<T1>,
    {
        cmp_helper_eq_6(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_void_ptr<T: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<Ptr<rt::c_void>>,
        rhs: Ptr<Ptr<T>>,
    ) {
        cmp_helper_eq_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn compare_ptrrtcvoid<T: Copy>(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        p3: Ptr<rt::c_void>,
        rhs: Ptr<T>,
    ) {
        // We already know that 'lhs' is a null pointer.
        cmp_helper_eq_ptr_ptr(ret, lhs_expression, rhs_expression, Ptr::to(&mut Ptr::null()), rhs.p());
    }

    /// With this overloaded version, we allow anonymous enums to be used
    /// in {ASSERT|EXPECT}_EQ when compiled with gcc 4, as anonymous enums can be
    /// implicitly cast to intmax_t.
    ///
    /// Even though its body looks the same as the above version, we
    /// cannot merge the two, as it will make anonymous enums unhappy.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn compare_isize(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: isize,
        rhs: isize,
    ) {
        cmp_helper_eq_isize_isize(ret, lhs_expression, rhs_expression, lhs.p(), rhs.p());
    }
}

#[cfg(feature = "testing")]
pub trait CmpHelperEq<T1, T2, T>: Sized {
    unsafe fn cmp_helper_eq(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<T1>,
        rhs: Ptr<T2>,
    );
}

/// Separate the error generating code from the code path to reduce the stack
/// frame size of CmpHelperOP. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_OP in a tight loop.
#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_op_failure_3<T1: Copy, T2: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<T1>,
    val2: Ptr<T2>,
    op: Ptr<i8>,
) where
    UniversalPrinter: Print<T1> + Print<T2>,
{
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
                format_for_comparison_failure_message::<_, _, FormatForComparison, UniversalPrinter>(
                    t_2.p(),
                    val1,
                    val2,
                );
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

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_op_failure_6<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<i8>>,
    val2: Ptr<Ptr<i8>>,
    op: Ptr<i8>,
) where
    T: Format<i8, ()>,
{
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
                format_for_comparison_failure_message::<_, _, T, ()>(t_2.p(), *val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message::<_, _, T, ()>(t_3.p(), *val2, val1);
                t_3.live()
            }),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_op_failure_ptr_ptrrtcvoid<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<T>>,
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
                format_for_comparison_failure_message_ptrrtcvoid(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_op_failure_ptr_ptr<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<T>>,
    val2: Ptr<Ptr<T>>,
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
                format_for_comparison_failure_message_ptr(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_op_failure_2<T1: Copy, T2: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<T1>,
    val2: Ptr<T2>,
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
                format_for_comparison_failure_message_4(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_4(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_op_failure_4<T1: Copy, T2: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<T1>,
    val2: Ptr<T2>,
    op: Ptr<i8>,
) where
    UniversalPrinter: Print<Ptr<T1>> + Print<Ptr<T2>>,
{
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
                format_for_comparison_failure_message_3::<_, _, UniversalPrinter>(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_3::<_, _, UniversalPrinter>(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_op_failure<T1: Copy, T2: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<T1>,
    val2: Ptr<T2>,
    op: Ptr<i8>,
) where
    ostream: Shl<T1> + Shl<T2>,
{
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
                format_for_comparison_failure_message_2(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_op_failure_ptrrtcvoid_ptr<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<T>>,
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
                format_for_comparison_failure_message_ptr(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_op_failure_ptrrtcvoid_unique_ptr<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<unique_ptr<T, U>>,
    op: Ptr<i8>,
) where
    Ptr<unique_ptr<T, U>>: PrintSmartPointer,
{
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
                format_for_comparison_failure_message_5(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_op_failure_ptrrtcvoid<T2: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<T2>,
    op: Ptr<i8>,
) where
    UniversalPrinter: Print<T2>,
{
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
                format_for_comparison_failure_message::<_, _, FormatForComparison, UniversalPrinter>(
                    t_3.p(),
                    val2,
                    val1,
                );
                t_3.live()
            }),
    );
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_op_failure_unique_ptr<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<unique_ptr<T, U>>,
    val2: Ptr<Ptr<rt::c_void>>,
    op: Ptr<i8>,
) where
    Ptr<unique_ptr<T, U>>: PrintSmartPointer,
{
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
                format_for_comparison_failure_message_5(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_ptrrtcvoid(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_op_failure_5<T1: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<T1>,
    val2: Ptr<T1>,
    op: Ptr<i8>,
) where
    ostream: Shl<T1>,
    UniversalPrinter: Print<Ptr<T1>>,
{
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
                format_for_comparison_failure_message_3::<_, _, UniversalPrinter>(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_op_failure_slices<const N: usize>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Slices<WordType<N>>>,
    val2: Ptr<WordType<N>>,
    op: Ptr<i8>,
) where
    Ptr<ostream>: OpShl<Ptr<Slices<WordType<N>>>, WordType<N>>,
{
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
                format_for_comparison_failure_message_6::<_, _, WordType<N>>(t_2.p(), val1, val2);
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_3::<_, _, UniversalPrinter>(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_op_failure_void<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<T>>,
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
                format_for_comparison_failure_message::<_, _, FormatForComparison, UniversalPrinter>(
                    t_2.p(),
                    val1,
                    val2,
                );
                t_2.live()
            })
            .shl::<[i8; 5]>(Ptr::new(rt::literal(b" vs \0")))
            .shl::<string>({
                format_for_comparison_failure_message_ptr(t_3.p(), val2, val1);
                t_3.live()
            }),
    );
}

// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

/// Implements the helper function for {ASSERT|EXPECT}_NE
#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_ne_3<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<i8>>,
    val2: Ptr<Ptr<i8>>,
) where
    T: Format<i8, ()>,
{
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_6::<T>(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_ne_ptr_ptrrtcvoid<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<T>>,
    val2: Ptr<Ptr<rt::c_void>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val1).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptr_ptrrtcvoid(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_ne_ptr_ptr<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<T>>,
    val2: Ptr<Ptr<T>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptr_ptr(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_ne_ptr<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<T>>,
    val2: Ptr<Ptr<T>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptr_ptr(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_ne_wrap_iter<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<__wrap_iter<Ptr<T>>>,
    val2: Ptr<__wrap_iter<Ptr<T>>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_wrap_iter(*val1, *val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_ne_4<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<T>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptrrtcvoid_ptr(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_ne<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<T>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptrrtcvoid_ptr(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

#[cfg(feature = "wasm_api_tests")]
pub unsafe fn cmp_helper_ne_ptrrtcvoid<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<unique_ptr<T, destroyer>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_unique_ptr(*val2, Ptr::null()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptrrtcvoid_unique_ptr(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

#[cfg(feature = "wasm_api_tests")]
pub unsafe fn cmp_helper_ne_unique_ptr<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<unique_ptr<T, destroyer>>,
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

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_ne_traced_reference<T: Copy, U: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<TracedReference<T>>,
    val2: Ptr<TracedReference<U>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if ne(val1.base.base, val2.cast()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_ne_2<T1: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<T1>,
    val2: Ptr<T1>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val1.cast::<IteratorBase>()).eq(val2.cast()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_ne_tagged<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Tagged<T>>,
    val2: Ptr<Tagged<T>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if val1.base.base.ne(val2.base.base) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_ne_const_iterator<T: Copy, const N: usize, U: Copy, const M: usize>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<KnaMapConstIterator<i32, T, N, U, M>>,
    val2: Ptr<KnaMapConstIterator<i32, T, N, U, M>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).ne(val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_ne_void<T: Copy>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<rt::c_void>>,
    val2: Ptr<Ptr<T>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != (*val2).cast() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_void(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_LE
#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_le_float_type<const N: usize>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<FloatType<N>>,
    val2: Ptr<Type>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if le(val1.cast(), val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_le_slices<const N: usize>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Slices<WordType<N>>>,
    val2: Ptr<WordType<N>>,
) where
    WordType<N>: IsSubtypeOf,
    Ptr<ostream>: OpShl<Ptr<Slices<WordType<N>>>, WordType<N>>,
{
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if le_slices(val1, val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_slices(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_le<const N: usize>(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<WordType<N>>,
    val2: Ptr<WordType<N>>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if le(val1.cast(), val2.cast()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_4(ret, expr1, expr2, val1, val2, c"<=".p());
    }
}

/// Helper template function for comparing floating-points.
///
/// Template parameter:
///
///   RawType: the raw floating-point type (either float or double)
///
/// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
#[cfg(feature = "testing")]
pub unsafe fn cmp_helper_floating_point_eq<RawType: Copy, T: Copy, const N: i32>(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs_value: RawType,
    rhs_value: RawType,
) where
    FloatingPoint<RawType, T>: AlmostEquals,
    ostream: Shl<RawType>,
{
    let lhs = FloatingPoint::<RawType, T>::new(lhs_value);
    let rhs = FloatingPoint::<RawType, T>::new(rhs_value);
    if <FloatingPoint<RawType, T> as AlmostEquals>::almost_equals(&lhs, rhs.p()) {
        assertion_success(ret);
        return;
    }
    rt::object!(lhs_ss = stringstream::construct());
    rt::virtual_base::<stringstream, ios_base>(lhs_ss, -3).precision_with_prec((N + 2) as isize);
    <ostream as Shl<RawType>>::shl(
        &lhs_ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>(),
        lhs_value,
    );
    rt::object!(rhs_ss = stringstream::construct());
    rt::virtual_base::<stringstream, ios_base>(rhs_ss, -3).precision_with_prec((N + 2) as isize);
    <ostream as Shl<RawType>>::shl(
        &rhs_ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>(),
        rhs_value,
    );
    rt::object!(string, t = string_stream_to_string(lhs_ss));
    rt::object!(string, t_2 = string_stream_to_string(rhs_ss));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

pub trait AlmostEquals: Sized {
    unsafe fn almost_equals(&self, rhs: Ptr<Self>) -> bool;
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
/// A class that enables one to stream messages to assertion macros
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertHelper {
    pub data: Ptr<AssertHelperData>,
}

/// We put our data in a struct so that the size of the AssertHelper class can
/// be as small as possible.  This is important because gcc is incapable of
/// re-using stack space even for temporary variables, so every EXPECT_EQ
/// reserves stack space for another AssertHelper.
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertHelperData {
    pub type_: TestPartResultType,
    pub file: string_view,
    pub line: i32,
    pub message: string,
}

#[cfg(feature = "testing")]
impl AssertHelperData {
    #[inline]
    pub unsafe fn new(t: TestPartResultType, srcfile: string_view, line_num: i32, msg: string_view) -> Self {
        Self {
            type_: t,
            file: srcfile,
            line: line_num,
            message: string::with_string_view(msg, rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.message.destroy(); }
}

#[cfg(feature = "testing")]
impl rt::Destroy for AssertHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertHelper) { AssertHelper::destroy(&*this) }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithParamInterface<T> {
    pub vptr: Ptr<rt::Table>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> WithParamInterface<T> {
    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithParamInterfaceVtable<T> {
    pub destroy: unsafe fn(*mut WithParamInterface<T>),
    pub delete: unsafe fn(*mut WithParamInterface<T>),
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
rt::forward!(WithParamInterface<TupleMachineRepresentationMachineRepresentation> as GetParam<TupleMachineRepresentationMachineRepresentation>: get_param() -> Ptr<TupleMachineRepresentationMachineRepresentation> = Self::get_param);
#[cfg(feature = "unittests")]
rt::forward!(WithParamInterface<TupleMachineRepresentationMachineType> as GetParam<TupleMachineRepresentationMachineType>: get_param() -> Ptr<TupleMachineRepresentationMachineType> = Self::get_param);

// Most value-parameterized classes can ignore the existence of
// WithParamInterface, and can just inherit from ::testing::TestWithParam.

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithParam<T> {
    pub base_test: Test,
    pub base_with_param_interface: WithParamInterface<T>,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
rt::derives!([T: Copy] TestWithParam<T>, base_test: Test);

#[cfg(feature = "unittests")]
impl<T: Copy> TestWithParam<T> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.base_with_param_interface.destroy();
        Test::destroy(self);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithParamVtable<T> {
    pub destroy: unsafe fn(*mut TestWithParam<T>),
    pub delete: unsafe fn(*mut TestWithParam<T>),
    pub set_up: unsafe fn(*mut TestWithParam<T>),
    pub tear_down: unsafe fn(*mut TestWithParam<T>),
    pub test_body: unsafe fn(*mut TestWithParam<T>),
    pub setup: unsafe fn(*mut TestWithParam<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<T>,
}

// Skips test in runtime.
// Skipping test aborts current function.
// Skipped tests are neither successful nor failed.
#[cfg(feature = "unittests")]
macro_rules! gtest_skip {
    ($text:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::Skip, $text.p(), $n, Ptr::new(rt::EMPTY.as_ptr())));
            t_2.assign(t);
        }
        return;
    };
}
#[cfg(feature = "unittests")]
pub(crate) use gtest_skip;

#[cfg(feature = "unittests")]
macro_rules! fail {
    ($text:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text.p(), $n, c"Failed".p()));
            t_2.assign(t);
        }
        return;
    };
}
#[cfg(feature = "unittests")]
pub(crate) use fail;

#[cfg(feature = "testing")]
macro_rules! expect_true {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of($text);
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"false".p(), c"true".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
    ($gtest_are:ident, $condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, $gtest_are = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
        if !$gtest_are.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            let a = crate::lib::string_view::string_view::of($text);
            rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message($gtest_are.assertion_result.p(), $text_2.p(), c"false".p(), c"true".p()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
            t_3.assign(t);
        }
    };
    ($condition:expr, $text:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !gtest_are_.to_bool() {
                // is_closure_found=
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of(c"../../test/unittests/debug/debug-scope-info-unittest.cc");
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text.p(), c"false".p(), c"true".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
    ($condition:expr, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::new($condition), expected_result: true });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc");
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"weak_object".p(), c"false".p(), c"true".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use expect_true;

#[cfg(feature = "testing")]
macro_rules! expect_true_2 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
        if !gtest_are_.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            let a = crate::lib::string_view::string_view::of($text);
            rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"false".p(), c"true".p()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
            t_3.assign(t);
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use expect_true_2;

#[cfg(feature = "unittests")]
macro_rules! expect_true_3 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::new_2($condition), expected_result: true });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of($text);
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"false".p(), c"true".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_true_3;

#[cfg(feature = "unittests")]
macro_rules! expect_true_4 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::new($condition), expected_result: true });
        if !gtest_are_.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            let a = crate::lib::string_view::string_view::of($text);
            rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"false".p(), c"true".p()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
            t_3.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_true_4;

#[cfg(feature = "unittests")]
macro_rules! expect_true_5 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool_flag_value($condition), expected_result: true });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of($text);
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"false".p(), c"true".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_true_5;

#[cfg(feature = "testing")]
macro_rules! expect_false {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: false });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of($text);
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"true".p(), c"false".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
    ($condition:expr, $text:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: false });
            if !gtest_are_.to_bool() {
                // is_closure_found=
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of(c"../../test/unittests/debug/debug-scope-info-unittest.cc");
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text.p(), c"true".p(), c"false".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
    ($condition:expr, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_g_ced($condition), expected_result: false });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"member1".p(), c"true".p(), c"false".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
    ($gtest_are:ident, $condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, $gtest_are = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: false });
        if !$gtest_are.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            let a = crate::lib::string_view::string_view::of($text);
            rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message($gtest_are.assertion_result.p(), $text_2.p(), c"true".p(), c"false".p()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
            t_3.assign(t);
        }
    };
    ($condition:expr) => {
        rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bit_mask($condition), expected_result: false });
        if !gtest_are_.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            let a = crate::lib::string_view::string_view::of(c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc");
            rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"TypeParam{kEmptyGroup}.Match(h)".p(), c"true".p(), c"false".p()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, 36, t_2.to_basic_string_view()));
            t_3.assign(t);
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use expect_false;

#[cfg(feature = "testing")]
macro_rules! expect_false_2 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: false });
        if !gtest_are_.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            let a = crate::lib::string_view::string_view::of($text);
            rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"true".p(), c"false".p()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
            t_3.assign(t);
        }
    };
    ($condition:expr, $text:literal, $n:literal) => {
        rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: false });
        if !gtest_are_.to_bool() {
            // is_closure_found=
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            let a = crate::lib::string_view::string_view::of(c"../../test/unittests/debug/debug-scope-info-unittest.cc");
            rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text.p(), c"true".p(), c"false".p()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
            t_3.assign(t);
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use expect_false_2;

#[cfg(feature = "unittests")]
macro_rules! expect_false_3 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::new($condition), expected_result: false });
        if !gtest_are_.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            let a = crate::lib::string_view::string_view::of($text);
            rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"true".p(), c"false".p()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
            t_3.assign(t);
        }
    };
    ($condition:expr, $text:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: false });
            if !gtest_are_.to_bool() {
                // is_opaque=
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of(c"../../test/unittests/inspector/inspector-unittest.cc");
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text.p(), c"true".p(), c"false".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_false_3;

#[cfg(feature = "unittests")]
macro_rules! expect_false_4 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::new_2($condition), expected_result: false });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of($text);
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"true".p(), c"false".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_false_4;

#[cfg(feature = "unittests")]
macro_rules! expect_false_5 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::new_2($condition), expected_result: false });
        if !gtest_are_.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            let a = crate::lib::string_view::string_view::of($text);
            rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"true".p(), c"false".p()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
            t_3.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_false_5;

#[cfg(feature = "unittests")]
macro_rules! expect_false_6 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_basic_cross_thread_persistent($condition), expected_result: false });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of($text);
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"true".p(), c"false".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_false_6;

#[cfg(feature = "testing")]
macro_rules! assert_true {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !gtest_are_.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    let a = crate::lib::string_view::string_view::of($text);
                    rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"false".p(), c"true".p()));
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, a, $n, t_2.to_basic_string_view()));
                    t_3.assign(t);
                }
                return;
            }
        }
    };
    ($condition:expr, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_memory_region($condition), expected_result: true });
            if !gtest_are_.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    let a = crate::lib::string_view::string_view::of(c"../../test/unittests/base/platform/platform-unittest.cc");
                    rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"region".p(), c"false".p(), c"true".p()));
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, a, $n, t_2.to_basic_string_view()));
                    t_3.assign(t);
                }
                return;
            }
        }
    };
    ($condition:expr, $text:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_unique_ptr($condition), expected_result: true });
            if !gtest_are_.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    let a = crate::lib::string_view::string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc");
                    rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text.p(), c"false".p(), c"true".p()));
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, a, $n, t_2.to_basic_string_view()));
                    t_3.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use assert_true;

#[cfg(feature = "unittests")]
macro_rules! assert_true_2 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
        if !gtest_are_.to_bool() {
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of($text);
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"false".p(), c"true".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
            return;
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_true_2;

#[cfg(feature = "unittests")]
macro_rules! assert_true_3 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_i32($condition), expected_result: true });
            if !gtest_are_.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    let a = crate::lib::string_view::string_view::of($text);
                    rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"false".p(), c"true".p()));
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, a, $n, t_2.to_basic_string_view()));
                    t_3.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_true_3;

#[cfg(feature = "unittests")]
macro_rules! assert_true_4 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::new_2($condition), expected_result: true });
            if !gtest_are_.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    let a = crate::lib::string_view::string_view::of($text);
                    rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"false".p(), c"true".p()));
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, a, $n, t_2.to_basic_string_view()));
                    t_3.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_true_4;

#[cfg(feature = "unittests")]
macro_rules! assert_false {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: false });
            if !gtest_are_.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    let a = crate::lib::string_view::string_view::of($text);
                    rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"true".p(), c"false".p()));
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, a, $n, t_2.to_basic_string_view()));
                    t_3.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_false;

#[cfg(feature = "unittests")]
macro_rules! assert_false_2 {
    ($condition:expr, $text:literal, $text_2:literal, $n:literal) => {
        rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: false });
        if !gtest_are_.to_bool() {
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of($text);
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text_2.p(), c"true".p(), c"false".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
            return;
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_false_2;

#[cfg(feature = "testing")]
macro_rules! expect_eq {
    ($val1:expr, $val2:expr, $t:ty, $t_2:ty, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<$t, $t_2, ()>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<[i8; 21], crate::lib::string::string, ()>(c"\"extra bits in varint\"".p(), c"decoder.error().message()".p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/decoder-unittest.cc".p(), 834, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use expect_eq;

#[cfg(feature = "testing")]
macro_rules! expect_eq_2 {
    ($val1:expr, $val2:expr, $t:ty, $t_2:ty, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<$t, $t_2, ()>($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use expect_eq_2;

#[cfg(feature = "testing")]
macro_rules! expect_eq_3 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_u32($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<Ptr<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>, Ptr<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>, ()>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<[i8; 1], crate::lib::string::string, ()>(c"\"\"".p(), c"out".p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
    ($val1:expr, $val2:expr, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<Ptr<crate::src::compiler::backend::register_allocator::LiveRange>, Ptr<crate::src::compiler::backend::register_allocator::LiveRange>, ()>(c"child".p(), c"range->next()".p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use expect_eq_3;

#[cfg(feature = "unittests")]
macro_rules! expect_eq_4 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<Ptr<crate::src::compiler::node::Node>, Ptr<crate::src::compiler::node::Node>, ()>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_operand_scale(c"iterator.current_operand_scale()".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<Ptr<crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial>, Ptr<crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial>, ()>($text.p(), c"v.end()".p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_eq_4;

#[cfg(feature = "unittests")]
macro_rules! expect_eq_5 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<Ptr<crate::src::compiler::node::Node>, Ptr<crate::src::compiler::node::Node>, ()>($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<Ptr<crate::test_::unittests::heap::cppgc::member_unittest::GCed>, Ptr<crate::test_::unittests::heap::cppgc::member_unittest::GCed>, ()>($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<crate::include::cppgc::sentinel_pointer::SentinelPointer, Ptr<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>, ()>(c"kSentinelPointer".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_eq_5;

#[cfg(feature = "testing")]
macro_rules! expect_eq_6 {
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_ptrrtcvoid::<$t>(c"nullptr".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<Ptr<rt::c_void>, $t, ()>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $t:ty, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_reverse_iterator::<$t>(c"rit".p(), c"v.rend()".p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use expect_eq_6;

#[cfg(feature = "testing")]
macro_rules! expect_ne {
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_4::<$t>(c"nullptr".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_ptr_ptr::<$t>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_traced_reference::<crate::include::v8_object::Object, $t>($text.p(), c"ref2".p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use expect_ne;

#[cfg(feature = "unittests")]
macro_rules! expect_ne_2 {
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne::<$t>(c"nullptr".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_ptr_ptr::<$t>($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_ne_2;

#[cfg(feature = "unittests")]
macro_rules! expect_ne_3 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_u32_2(c"static_cast<uint32_t>(0)".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_u8_ptrrtcvoid(c"nullptr".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_heap_object(c"obj".p(), c"filler".p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/heap-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_ne_3;

#[cfg(feature = "unittests")]
macro_rules! expect_ne_4 {
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_2::<$t>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/utils/bit-vector-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_tagged::<$t>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_ne_4;

#[cfg(feature = "unittests")]
macro_rules! expect_ne_5 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize_u32(c"0u".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize_usize(c"kNullAddress".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize_usize(c"kNullAddress".p(), c"trusted_ptr".p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_ne_5;

#[cfg(feature = "testing")]
macro_rules! expect_ne_6 {
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_ptrrtcvoid::<$t>(c"nullptr".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_void::<$t>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use expect_ne_6;

#[cfg(feature = "unittests")]
macro_rules! expect_le {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_le;

#[cfg(feature = "unittests")]
macro_rules! expect_le_2 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_le_2;

#[cfg(feature = "unittests")]
macro_rules! expect_le_3 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_i32_i32($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_le_3;

#[cfg(feature = "unittests")]
macro_rules! expect_le_4 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_i32_i32($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_le_4;

#[cfg(feature = "unittests")]
macro_rules! expect_lt {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_usize_usize($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_time_delta(c"delta".p(), c"wait_time + noise".p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/platform/time-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_isize_u32(c"0u".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/heap-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_lt;

#[cfg(feature = "unittests")]
macro_rules! expect_lt_2 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_i32($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_lt_2;

#[cfg(feature = "unittests")]
macro_rules! expect_lt_3 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_i32($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_lt_3;

#[cfg(feature = "unittests")]
macro_rules! expect_lt_4 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_u32_usize($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_lt_4;

#[cfg(feature = "unittests")]
macro_rules! expect_ge {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_isize($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_time_delta($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/platform/time-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_ge;

#[cfg(feature = "unittests")]
macro_rules! expect_ge_2 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_i32($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_ge_2;

#[cfg(feature = "unittests")]
macro_rules! expect_ge_3 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_usize_usize($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_ge_3;

#[cfg(feature = "unittests")]
macro_rules! expect_ge_4 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_i32($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_ge_4;

#[cfg(feature = "unittests")]
macro_rules! expect_ge_5 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_usize_usize($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_ge_5;

#[cfg(feature = "unittests")]
macro_rules! expect_gt {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_i32($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_usize_u32($text.p(), c"0u".p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_u32_2($text.p(), c"0u".p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/direct-handles-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_gt;

#[cfg(feature = "unittests")]
macro_rules! expect_gt_2 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_usize_usize($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_gt_2;

#[cfg(feature = "unittests")]
macro_rules! assert_eq {
    ($val1:expr, $val2:expr, $t:ty, $t_2:ty, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<$t, $t_2, ()>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_eq;

#[cfg(feature = "unittests")]
macro_rules! assert_eq_2 {
    ($val1:expr, $val2:expr, $t:ty, $t_2:ty, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<$t, $t_2, ()>($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
            return;
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_eq_2;

#[cfg(feature = "unittests")]
macro_rules! assert_eq_3 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_u32($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_ptrrtcvoid::<crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion>(c"nullptr".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_operation_load_op($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
            return;
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_eq_3;

#[cfg(feature = "unittests")]
macro_rules! assert_eq_4 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_u8_ptr_u8($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_ptrrtcvoid::<crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion>(c"nullptr".p(), $text.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
            return;
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<Ptr<crate::src::compiler::node::Node>, Ptr<crate::src::compiler::node::Node>, ()>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_eq_4;

#[cfg(feature = "unittests")]
macro_rules! assert_eq_5 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_4::<crate::src::compiler::turboshaft::representations::MemoryRepresentation>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_eq_5;

#[cfg(feature = "unittests")]
macro_rules! assert_ne {
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne::<$t>(c"nullptr".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_ne;

#[cfg(feature = "unittests")]
macro_rules! assert_ne_2 {
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_ptr_ptrrtcvoid::<$t>($text.p(), c"nullptr".p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_ne_2;

#[cfg(feature = "unittests")]
macro_rules! assert_ne_3 {
    ($val1:expr, $val2:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_ptr_ptrrtcvoid::<$t>($text.p(), c"nullptr".p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
            return;
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_ne_3;

#[cfg(feature = "unittests")]
macro_rules! assert_ne_4 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_job_state($text.p(), c"LazyCompileDispatcher::Job::State::kReadyToFinalize".p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
    ($val1:expr, $val2:expr, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_wasm_module(c"nullptr".p(), c"module".p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_ne_4;

#[cfg(feature = "testing")]
macro_rules! assert_ne_5 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_ptr::<crate::src::heap::cppgc_internal::heap_page::BasePage>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_4::<crate::third_party::wasm_api::wasm::Ref>(c"nullptr".p(), $text.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, c"../../test/wasm-api-tests/callbacks.cc".p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use assert_ne_5;

#[cfg(feature = "unittests")]
macro_rules! assert_lt {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_i32($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_lt;

#[cfg(feature = "unittests")]
macro_rules! assert_gt {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_i32($text.p(), c"0".p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_gt;

#[cfg(feature = "unittests")]
macro_rules! expect_streq {
    ($s1:expr, $s2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::src::gtest::cmp_helper_streq($text.p(), $text_2.p(), $s1, $s2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_streq;

#[cfg(feature = "unittests")]
macro_rules! expect_streq_2 {
    ($s1:expr, $s2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::src::gtest::cmp_helper_streq($text.p(), $text_2.p(), $s1, $s2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_streq_2;

#[cfg(feature = "testing")]
macro_rules! expect_double_eq {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_floating_point_eq::<f64, usize, 15>($text.p(), $text_2.p(), $val1, $val2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use expect_double_eq;

#[cfg(feature = "testing")]
macro_rules! expect_double_eq_2 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_floating_point_eq::<f64, usize, 15>($text.p(), $text_2.p(), $val1, $val2));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "testing")]
pub(crate) use expect_double_eq_2;

/// Causes a trace (including the given source file path and line number,
/// and the given message) to be included in every test failure message generated
/// by code in the scope of the lifetime of an instance of this class. The effect
/// is undone with the destruction of the instance.
///
/// The message argument can be anything streamable to std::ostream.
///
/// Example:
///   testing::ScopedTrace trace("file.cc", 123, "message");
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedTrace {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl ScopedTrace {
    /// Optimize for some known types.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_str(&self, file: Ptr<i8>, line: i32, message: Ptr<i8>) {
        self.push_trace(
            file,
            line,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    if !message.is_null() { message } else { c"(null)".p() },
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_string(&self, file: Ptr<i8>, line: i32, message: Ptr<string>) {
        self.push_trace(file, line, Ptr::to(&mut rt::scoped(string::new_copy(message)).0));
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for ScopedTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedTrace) { ScopedTrace::destroy(&*this) }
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
#[cfg(feature = "testing")]
pub unsafe fn register_test<Factory: Copy>(
    test_suite_name: Ptr<i8>,
    test_name: Ptr<i8>,
    type_param: Ptr<i8>,
    value_param: Ptr<i8>,
    file: Ptr<i8>,
    line: i32,
    factory: Ptr<Factory>,
) -> Ptr<TestInfo>
where
    Factory: rt::Destroy + NewMove,
    FactoryImpl<Factory>: New<Factory>,
{
    make_and_register_test_info(
        Ptr::to(&mut rt::scoped(string::with_value(test_suite_name, rt::zeroed!(allocator<i8>))).0),
        test_name,
        type_param,
        value_param,
        Ptr::to(
            &mut rt::scoped(CodeLocation::new(
                Ptr::to(&mut rt::scoped(string::with_value(file, rt::zeroed!(allocator<i8>))).0),
                line,
            ))
            .0,
        ),
        get_type_id_failure_test(),
        SuiteApiResolver::<FailureTest>::get_set_up_case_or_suite(file, line),
        SuiteApiResolver::<FailureTest>::get_tear_down_case_or_suite(file, line),
        rt::new_at(
            rt::operator_new(size_of::<FactoryImpl<Factory>>()).cast::<FactoryImpl<Factory>>(),
            <FactoryImpl<Factory> as New<Factory>>::new(Ptr::to(
                &mut rt::scoped(<Factory as NewMove>::new_move(factory)).0,
            )),
        )
        .cast(),
    )
}

pub trait New<Factory>: Sized {
    unsafe fn new(f: Ptr<Factory>) -> Self;
}

pub trait NewMove: Sized {
    unsafe fn new_move(other: Ptr<Self>) -> Self;
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<i8> as RegisterTest<Test, RegisterFuzzTestAsGTestClosure<Test>>: register_test(test_suite_name: Self, test_name: Self, type_param: Self, value_param: Self, file: Self, line: i32, factory: Ptr<RegisterFuzzTestAsGTestClosure<Test>>) -> Ptr<TestInfo> = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::register_test);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<i8> as RegisterTest<GTestTestAdaptor, RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>: register_test(test_suite_name: Self, test_name: Self, type_param: Self, value_param: Self, file: Self, line: i32, factory: Ptr<RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>>) -> Ptr<TestInfo> = register_test_2);

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryImpl<Factory> {
    pub base: TestFactoryBase,
    pub factory: Factory,
}

#[cfg(feature = "testing")]
rt::derives!([Factory: Copy] FactoryImpl<Factory>, base: TestFactoryBase);

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryImplVtable<Factory> {
    pub destroy: unsafe fn(*mut FactoryImpl<Factory>),
    pub delete: unsafe fn(*mut FactoryImpl<Factory>),
    pub create_test: unsafe fn(*mut FactoryImpl<Factory>) -> *mut Test,
}

#[cfg(feature = "testing")]
rt::forward!(FactoryImpl<InsertSyntheticTestCaseClosure> as New<InsertSyntheticTestCaseClosure>: new(f: Ptr<InsertSyntheticTestCaseClosure>) -> Self = Self::new);
#[cfg(feature = "testing")]
rt::forward!(FactoryImpl<CheckForInstantiationsClosure> as New<CheckForInstantiationsClosure>: new(f: Ptr<CheckForInstantiationsClosure>) -> Self = Self::new);

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn run_all_tests() -> i32 { UnitTest::get_instance().run() }
