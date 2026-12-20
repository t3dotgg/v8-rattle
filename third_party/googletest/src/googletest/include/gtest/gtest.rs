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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::include::cppgc::cross_thread_persistent::ToGCedPtr;
use crate::include::cppgc::heap_statistics::DetailLevel;
use crate::include::cppgc::internal::caged_heap_local_data::AgeTableAge;
use crate::include::cppgc::internal::write_barrier::WriteBarrierType;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::{BasicPersistent, Eq};
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Eq_2;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_object::Object;
use crate::include::v8_platform::PagePermissions;
use crate::include::v8_promise::PromiseState;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};
use crate::lib::utility;
use crate::lib::algorithm::{Equal, EqualImpl, __equal_to};
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseJobState, AtomicUsize, atomic};
use crate::lib::functional::{__identity, less};
use crate::lib::ios::ios_base;
use crate::lib::iterator::{__wrap_iter, eq_reverse_iterator_ptr, reverse_iterator};
use crate::lib::map::MapI32I32PairAllocator;
use crate::lib::memory::{ConstUniquePtr, UniquePtrGTestFlagSaver, allocator, eq_unique_ptr, unique_ptr};
use crate::lib::optional::{Eq_3, OptionalStringBasicString, eq_x_2, nullopt_t, optional};
use crate::lib::ostream::{Shl, basic_ostream};
use crate::lib::set::set;
use crate::lib::span::{SpanI32_3, span};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::tree::{GetValue, __tree, __tree_const_iterator};
use crate::lib::tuple::tuple_2;
use crate::lib::type_traits::Invoke;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorI32Allocator, VectorTestInfoPtrAllocator_2, VectorTestPartResult, VectorTestProperty, eq_2, vector,
};
use crate::src::base::{strong_alias, unique_array};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::division_by_constant::MagicNumbersForDivision;
use crate::src::base::flags::Flags;
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::platform::time::{Time, TimeDelta};
use crate::src::base::small_map::SmallMapIteratorI8;
use crate::src::base::small_vector::{Begin, End};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::threaded_list::ThreadedListBaseIterator;
use crate::src::base::unique_array::{UniqueArray, eq_span};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::external_reference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::x64::assembler_x64::RoundingMode;
use crate::src::common::globals::{
    AllocationSpace, BranchHint, ExtendedMapKind, InlineCacheState, LanguageMode, ParseRestriction, ScopeType,
    VariableAllocationInfo, VariableLocation, VariableMode,
};
use crate::src::compiler::backend::instruction::InstructionOperandKind;
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, FlagsCondition, FlagsMode, LaneSize, RecordWriteMode, VectorLength,
};
use crate::src::compiler::backend::simd_shuffle::CanonicalShuffle;
use crate::src::compiler::node::{InputsConstIterator, UsesConstIterator};
use crate::src::compiler::node_matchers::DisplacementMode;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::NumberOperationHint;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::{ComparisonOpKind, ConstantOpKind, LoadOpKind};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableKeyNoKeyData, SnapshotTableSnapshot};
use crate::src::compiler::turboshaft::types::{FloatType, IsSubtypeOf, Type, WordType};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::JobState;
use crate::src::diagnostics::eh_frame::DwarfOpcodes;
use crate::src::flags::flags::FlagValue;
use crate::src::heap::memory_reducer::MemoryReducerId;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::maglev::maglev_kna_map::{KnaMapConstIterator, KnaMapConstIteratorI32KnaMap, KnaMapIteratorI32I32KnaMap};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::map::Map;
use crate::src::objects::scope_info::ScopeInfoFlags;
use crate::src::objects::script::CompilationKind;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedMapReadOnly, TaggedMaybeObject, TaggedNumber, TaggedObject, TaggedSmi,
    TaggedWeakArrayListReadOnly,
};
use crate::src::profiler::heap_snapshot_generator::{HeapEntryType, HeapGraphEdgeType};
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::segmented_table::SegmentedTableBaseSegmentBase;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::utils::bit_vector::IteratorBase;
use crate::src::wasm::baseline::liftoff_register::LiftoffRegList;
use crate::src::wasm::value_type::{CanonicalTypeIndex, HeapType, IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_module::{CallTarget, WasmDebugSymbolsType};
use crate::test_::common::copies::lib::memory::eq_string;
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    Format, FormatForComparison, FormatForComparisonStrString, FormatForComparisonStrStringView,
    FunctionPointerPrinter, PointerPrinter, Print, PrintTo, PrintTo_2, PrintValue, PrintValue_2, UniversalPrinter,
    UniversalPrinterNulloptT, UniversalPrinterOptional, format_for_comparison_failure_message,
    format_for_comparison_failure_message_2, format_for_comparison_failure_message_3,
    format_for_comparison_failure_message_5, format_for_comparison_failure_message_6,
    format_for_comparison_failure_message_7, format_for_comparison_failure_message_8,
    format_for_comparison_failure_message_9, format_for_comparison_failure_message_bool,
    format_for_comparison_failure_message_f32, format_for_comparison_failure_message_f64,
    format_for_comparison_failure_message_f64_optional, format_for_comparison_failure_message_fn,
    format_for_comparison_failure_message_i32, format_for_comparison_failure_message_i8,
    format_for_comparison_failure_message_i8_array, format_for_comparison_failure_message_mutrtcvoid,
    format_for_comparison_failure_message_optional, format_for_comparison_failure_message_void_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{TestPartResult, TestPartResultType};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, FloatingPoint, SuiteApiResolver, TestFactoryBase, get_type_id_failure_test,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::Mutex;
use crate::third_party::googletest::src::googletest::src::gtest::{
    CheckForInstantiationsClosure, ConstructMove, FailureTest, InsertSyntheticTestCaseClosure, TestEventRepeater,
    eq_failure, make_and_register_test_info, string_stream_to_string,
};
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{assertion_failure, assertion_success};
use crate::third_party::googletest::src::googletest::src::gtest_internal::UnitTestImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::CBORTokenTag;
use crate::third_party::wasm_api::wasm::{ExternKind, Mutability, ValKind, destroyer};
#[cfg(feature = "tests")]
use crate::src::torque::ls::message::DiagnosticSeverity;
#[cfg(feature = "tests")]
use crate::src::torque::source_positions::LineAndColumn;
#[cfg(feature = "unittests")]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "unittests")]
use crate::include::cppgc::member::{BasicMemberCompactableGCed, BasicMemberGCedStrongMemberTagCustomWriteBarrierPolicy};
#[cfg(feature = "unittests")]
use crate::include::cppgc::persistent::eq_g_ced;
#[cfg(feature = "unittests")]
use crate::include::v8_traced_handle::ne;
#[cfg(feature = "unittests")]
use crate::lib::tuple::TupleMachineRepresentationTuple;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::flags_unittest::{Flag1, Option_};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::threaded_list_unittest::{OtherTraits, ThreadedListTestNode};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::{Slices, le, le_slices};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::v8_traced_handle;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_eq_address_region, cmp_helper_eq_addressing_mode, cmp_helper_eq_age_table_age,
    cmp_helper_eq_allocation_space, cmp_helper_eq_arch_opcode, cmp_helper_eq_block_index, cmp_helper_eq_bool_i32,
    cmp_helper_eq_bool_source_location, cmp_helper_eq_branch_hint, cmp_helper_eq_bytecode, cmp_helper_eq_call_target,
    cmp_helper_eq_canonical_shuffle, cmp_helper_eq_canonical_type_index, cmp_helper_eq_cbor_token_tag,
    cmp_helper_eq_compactable_g_ced_basic_member, cmp_helper_eq_compactable_g_ced_ptr,
    cmp_helper_eq_comparison_op_kind, cmp_helper_eq_compilation_kind, cmp_helper_eq_const_iterator,
    cmp_helper_eq_const_iterator_2, cmp_helper_eq_constant_op_kind, cmp_helper_eq_crash_key_size,
    cmp_helper_eq_detail_level, cmp_helper_eq_displacement_mode, cmp_helper_eq_dwarf_opcodes,
    cmp_helper_eq_elements_kind, cmp_helper_eq_extended_map_kind, cmp_helper_eq_failure_usize_optional,
    cmp_helper_eq_flag1, cmp_helper_eq_flags_condition, cmp_helper_eq_flags_mode, cmp_helper_eq_function_id,
    cmp_helper_eq_function_syntax_kind, cmp_helper_eq_heap_entry_type, cmp_helper_eq_heap_graph_edge_type,
    cmp_helper_eq_heap_object, cmp_helper_eq_heap_type, cmp_helper_eq_i16_i16, cmp_helper_eq_i16_i32,
    cmp_helper_eq_i32_diagnostic_severity, cmp_helper_eq_i32_i16, cmp_helper_eq_i32_map,
    cmp_helper_eq_i32_memory_reducer_id, cmp_helper_eq_i32_ptr, cmp_helper_eq_i32_ptr_2,
    cmp_helper_eq_i32_snapshot_table_key, cmp_helper_eq_i32_u16, cmp_helper_eq_i32_u8, cmp_helper_eq_i32_vector,
    cmp_helper_eq_i32_vector_2, cmp_helper_eq_i64, cmp_helper_eq_i8_i32, cmp_helper_eq_i8_i8,
    cmp_helper_eq_independent_heap_type, cmp_helper_eq_independent_value_type, cmp_helper_eq_inline_cache_state,
    cmp_helper_eq_instruction_operand_kind, cmp_helper_eq_ir_opcode_value_ir_opcode_value,
    cmp_helper_eq_ir_opcode_value_u16, cmp_helper_eq_isize, cmp_helper_eq_job_state, cmp_helper_eq_kna_map_iterator,
    cmp_helper_eq_lane_size, cmp_helper_eq_language_mode, cmp_helper_eq_liftoff_reg_list,
    cmp_helper_eq_line_and_column, cmp_helper_eq_load_op_kind, cmp_helper_eq_machine_representation,
    cmp_helper_eq_machine_type, cmp_helper_eq_map, cmp_helper_eq_maybe_object, cmp_helper_eq_memory_reducer_id,
    cmp_helper_eq_microtasks_policy, cmp_helper_eq_number_operation_hint, cmp_helper_eq_object_object,
    cmp_helper_eq_object_smi, cmp_helper_eq_op_index, cmp_helper_eq_operator_property,
    cmp_helper_eq_operator_property_flags, cmp_helper_eq_option, cmp_helper_eq_page_permissions,
    cmp_helper_eq_parse_restriction, cmp_helper_eq_promise_state, cmp_helper_eq_record_write_mode,
    cmp_helper_eq_register_representation, cmp_helper_eq_rounding_mode, cmp_helper_eq_scope_info_flags,
    cmp_helper_eq_scope_type_i32, cmp_helper_eq_scope_type_scope_type, cmp_helper_eq_segment_base,
    cmp_helper_eq_small_map_iterator, cmp_helper_eq_smi_number, cmp_helper_eq_smi_smi,
    cmp_helper_eq_snapshot_table_snapshot, cmp_helper_eq_stack_slot, cmp_helper_eq_str_string,
    cmp_helper_eq_str_string_view, cmp_helper_eq_string_basic_string_i8, cmp_helper_eq_string_basic_string_str,
    cmp_helper_eq_string_optional, cmp_helper_eq_test_flag, cmp_helper_eq_threaded_list_base_iterator,
    cmp_helper_eq_time, cmp_helper_eq_traced_reference_base, cmp_helper_eq_try_abort_result, cmp_helper_eq_u16_i32,
    cmp_helper_eq_u16_u16, cmp_helper_eq_u16_u32, cmp_helper_eq_u32_f64, cmp_helper_eq_u32_flag_value,
    cmp_helper_eq_u32_isize, cmp_helper_eq_u32_magic_numbers_for_division, cmp_helper_eq_u32_u8, cmp_helper_eq_u64,
    cmp_helper_eq_u8_array, cmp_helper_eq_u8_i32, cmp_helper_eq_u8_ptr_str, cmp_helper_eq_u8_u32, cmp_helper_eq_u8_u8,
    cmp_helper_eq_u8_usize, cmp_helper_eq_u8_vector, cmp_helper_eq_usize,
    cmp_helper_eq_usize_magic_numbers_for_division, cmp_helper_eq_value_type_independent_heap_type,
    cmp_helper_eq_value_type_value_type, cmp_helper_eq_variable_allocation_info, cmp_helper_eq_variable_location,
    cmp_helper_eq_variable_mode, cmp_helper_eq_vector_length, cmp_helper_eq_void_stack_slot,
    cmp_helper_eq_wasm_debug_symbols_type, cmp_helper_eq_weak_array_list, cmp_helper_eq_write_barrier_kind,
    cmp_helper_eq_write_barrier_type, register_test_2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{DerivedGCed, GCed};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::{
    GTestTestAdaptor, RegisterFuzzTestAsGTestClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    format_for_comparison_failure_message_object, format_for_comparison_failure_message_str,
    format_for_comparison_failure_message_string, format_for_comparison_failure_message_string_view,
    format_for_comparison_failure_message_u8, format_for_comparison_failure_message_u8_array,
    format_for_comparison_failure_message_void,
};
use rt::offset_of;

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Test {
    pub vptr: *const rt::Table,
    pub gtest_flag_saver: UniquePtrGTestFlagSaver,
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

    pub unsafe fn set_up_by_pointer(p0: *mut Self) { ((**(p0 as *const *const TestVtable)).set_up)(p0) }

    pub unsafe fn tear_down_by_pointer(p0: *mut Self) { ((**(p0 as *const *const TestVtable)).tear_down)(p0) }

    pub unsafe fn test_body_by_pointer(p0: *mut Self) { ((**(p0 as *const *const TestVtable)).test_body)(p0) }

    /// Deletes self.  We deliberately pick an unusual name for this
    /// internal method to avoid clashing with names used in user TESTs.
    #[inline]
    pub unsafe fn delete_self_(this: *mut Self) {
        if !this.is_null() {
            ((**(this as *const *const TestVtable)).delete)(this);
        }
    }

    #[inline]
    pub unsafe fn setup(this: *mut Self) -> *mut TestSetupShouldBeSpelledSetUp {
        std::ptr::null_mut::<TestSetupShouldBeSpelledSetUp>()
    }
}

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

pub static TEST_VTABLE: rt::Const<(rt::VTable<TestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestVtable {
        destroy: Test::destroy,
        delete: |p0| unsafe {
            Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: Test::set_up,
        tear_down: Test::tear_down,
        test_body: |p0| rt::pure_virtual(),
        setup: Test::setup,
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
    pub key: basic_string<i8>,
    /// The value supplied by the user.
    pub value: basic_string<i8>,
}

impl TestProperty {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).key, &raw const (*p1).key);
        <basic_string<i8>>::construct_copy(&raw mut (*this).value, &raw const (*p1).value);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).key, &raw mut (*p1).key);
        <basic_string<i8>>::construct_move(&raw mut (*this).value, &raw mut (*p1).value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).value);
        <basic_string<i8>>::destroy(&raw mut (*this).key);
    }
}

impl ConstructCopy<*const TestProperty, 0, (), (), (), (), (), (), (), (), (), (), 0> for TestProperty {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { TestProperty::construct_copy(this, p1) }
}

impl ConstructCopy<*mut TestProperty, 0, (), (), (), (), (), (), (), (), (), (), 0> for TestProperty {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { TestProperty::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for TestProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TestProperty::destroy(this) }
}

impl TestProperty {
    /// C'tor.  TestProperty does NOT have a default constructor.
    /// Always use this constructor (with parameters) to create a
    /// TestProperty object.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        a_key: basic_string_view<i8, CharTraitsI8>,
        a_value: basic_string_view<i8, CharTraitsI8>,
    ) {
        <basic_string<i8>>::construct_with_t(&raw mut (*this).key, a_key, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_t(&raw mut (*this).value, a_value, rt::zeroed!(allocator<i8>));
    }

    /// Gets the user supplied key.
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const i8 { <basic_string<i8>>::c_str(&raw const (*this).key) }

    /// Gets the user supplied value.
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const i8 { <basic_string<i8>>::c_str(&raw const (*this).value) }

    /// Sets a new value, overriding the one supplied in the constructor.
    #[inline]
    pub unsafe fn set_value(this: *mut Self, new_value: basic_string_view<i8, CharTraitsI8>) {
        <basic_string<i8>>::assign_2(&raw mut (*this).value, new_value);
    }
}

impl rt::Destroy for TestProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestProperty) { TestProperty::destroy(this) }
}

/// The result of a single Test.  This includes a list of
/// TestPartResults, a list of TestProperties, a count of how many
/// death tests there are in the Test, and how much time it took to run
/// the Test.
///
/// TestResult is not copyable.
/// class TestResult
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResult {
    /// Protects mutable state of the property vector and of owned
    /// properties, whose values may be updated.
    pub test_properties_mutex: Mutex,
    /// The vector of TestPartResults
    pub test_part_results: VectorTestPartResult,
    /// The vector of TestProperties
    pub test_properties: VectorTestProperty,
    /// Running count of death tests.
    pub death_test_count: i32,
    /// The start time, in milliseconds since UNIX Epoch.
    pub start_timestamp: isize,
    /// The elapsed time, in milliseconds.
    pub elapsed_time: isize,
}

impl TestResult {
    /// Returns true if and only if the test passed (i.e. no test part failed).
    #[inline]
    pub unsafe fn passed(this: *const Self) -> bool { !Self::skipped(this) && !Self::failed(this) }

    /// Returns the elapsed time, in milliseconds.
    #[inline]
    pub unsafe fn elapsed_time(this: *const Self) -> isize { (*this).elapsed_time }

    /// Gets the time of the test case start, in ms from the start of the
    /// UNIX epoch.
    #[inline]
    pub unsafe fn start_timestamp(this: *const Self) -> isize { (*this).start_timestamp }

    /// Sets the start time.
    #[inline]
    pub unsafe fn set_start_timestamp(this: *mut Self, start: isize) { (*this).start_timestamp = start; }

    /// Sets the elapsed time.
    #[inline]
    pub unsafe fn set_elapsed_time(this: *mut Self, elapsed: isize) { (*this).elapsed_time = elapsed; }

    /// Returns the death test count.
    #[inline]
    pub unsafe fn death_test_count(this: *const Self) -> i32 { (*this).death_test_count }

    /// Increments the death test count, returning the new count.
    #[inline]
    pub unsafe fn increment_death_test_count(this: *mut Self) -> i32 {
        (*this).death_test_count = (*this).death_test_count.wrapping_add(1);
        (*this).death_test_count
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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInfo {
    /// These fields are immutable properties of the test.
    /// test suite name
    pub test_suite_name: basic_string<i8>,
    /// Test name
    pub name: basic_string<i8>,
    /// Name of the parameter type, or NULL if this is not a typed or a
    /// type-parameterized test.
    pub type_param: ConstUniquePtr<basic_string<i8>>,
    /// Text representation of the value parameter, or NULL if this is not a
    /// value-parameterized test.
    pub value_param: ConstUniquePtr<basic_string<i8>>,
    pub location: CodeLocation,
    /// ID of the test fixture class
    pub fixture_class_id: *const rt::c_void,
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
    pub factory: *mut TestFactoryBase,
    /// This field is mutable and needs to be reset before running the
    /// test for the second time.
    pub result: TestResult,
}

impl TestInfo {
    /// Returns the test suite name.
    #[inline]
    pub unsafe fn test_suite_name(this: *const Self) -> *const i8 {
        <basic_string<i8>>::c_str(&raw const (*this).test_suite_name)
    }

    /// Returns the test name.
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { <basic_string<i8>>::c_str(&raw const (*this).name) }

    /// Returns the name of the parameter type, or NULL if this is not a typed
    /// or a type-parameterized test.
    #[inline]
    pub unsafe fn type_param(this: *const Self) -> *const i8 {
        if !eq_string((*this).type_param, std::ptr::null_mut::<rt::c_void>()) {
            return <basic_string<i8>>::c_str((*this).type_param.arrow());
        }
        std::ptr::null::<i8>()
    }

    /// Returns the text representation of the value parameter, or NULL if this
    /// is not a value-parameterized test.
    #[inline]
    pub unsafe fn value_param(this: *const Self) -> *const i8 {
        if !eq_string((*this).value_param, std::ptr::null_mut::<rt::c_void>()) {
            return <basic_string<i8>>::c_str((*this).value_param.arrow());
        }
        std::ptr::null::<i8>()
    }

    /// Returns the file name where this test is defined.
    #[inline]
    pub unsafe fn file(this: *const Self) -> *const i8 { <basic_string<i8>>::c_str(&raw const (*this).location.file) }

    /// Returns the line where this test is defined.
    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 { (*this).location.line }

    /// Return true if this test should not be run because it's in another shard.
    #[inline]
    pub unsafe fn is_in_another_shard(this: *const Self) -> bool { (*this).is_in_another_shard }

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
    pub unsafe fn should_run(this: *const Self) -> bool { (*this).should_run }

    /// Returns true if and only if this test will appear in the XML report.
    #[inline]
    pub unsafe fn is_reportable(this: *const Self) -> bool {
        // The XML report includes tests matching the filter, excluding those
        // run in other shards.
        (*this).matches_filter && !(*this).is_in_another_shard
    }

    /// Returns the result of the test.
    #[inline]
    pub unsafe fn result(this: *const Self) -> *const TestResult { &raw const (*this).result }

    /// Increments the number of death tests encountered in this test so
    /// far.
    #[inline]
    pub unsafe fn increment_death_test_count(this: *mut Self) -> i32 {
        TestResult::increment_death_test_count(&raw mut (*this).result)
    }

    #[inline]
    pub unsafe fn clear_test_result(test_info: *mut Self) { TestResult::clear(&raw mut (*test_info).result); }
}

/// A test suite, which consists of a vector of TestInfos.
///
/// TestSuite is not copyable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSuite {
    pub vptr: *const rt::Table,
    /// Name of the test suite.
    pub name: basic_string<i8>,
    /// Name of the parameter type, or NULL if this is not a typed or a
    /// type-parameterized test.
    pub type_param: ConstUniquePtr<basic_string<i8>>,
    /// The vector of TestInfos in their original order.  It owns the
    /// elements in the vector.
    pub test_info_list: VectorTestInfoPtrAllocator_2,
    /// Provides a level of indirection for the test list to allow easy
    /// shuffling and restoring the test order.  The i-th element in this
    /// vector is the index of the i-th test in the shuffled test list.
    pub test_indices: VectorI32Allocator,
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

impl TestSuite {
    /// Gets the name of the TestSuite.
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { <basic_string<i8>>::c_str(&raw const (*this).name) }

    /// Returns the name of the parameter type, or NULL if this is not a
    /// type-parameterized test suite.
    #[inline]
    pub unsafe fn type_param(this: *const Self) -> *const i8 {
        if !eq_string((*this).type_param, std::ptr::null_mut::<rt::c_void>()) {
            return <basic_string<i8>>::c_str((*this).type_param.arrow());
        }
        std::ptr::null::<i8>()
    }

    /// Returns true if any test in this test suite should run.
    #[inline]
    pub unsafe fn should_run(this: *const Self) -> bool { (*this).should_run }

    /// Returns true if and only if the test suite passed.
    #[inline]
    pub unsafe fn passed(this: *const Self) -> bool { !Self::failed(this) }

    /// Returns true if and only if the test suite failed.
    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool {
        Self::failed_test_count(this) > 0 || TestResult::failed(Self::ad_hoc_test_result(this))
    }

    /// Returns the elapsed time, in milliseconds.
    #[inline]
    pub unsafe fn elapsed_time(this: *const Self) -> isize { (*this).elapsed_time }

    /// Gets the time of the test suite start, in ms from the start of the
    /// UNIX epoch.
    #[inline]
    pub unsafe fn start_timestamp(this: *const Self) -> isize { (*this).start_timestamp }

    /// Returns the TestResult that holds test properties recorded during
    /// execution of set_up_test_suite and tear_down_test_suite.
    #[inline]
    pub unsafe fn ad_hoc_test_result(this: *const Self) -> *const TestResult { &raw const (*this).ad_hoc_test_result }

    /// Gets the (mutable) vector of TestInfos in this TestSuite.
    #[inline]
    pub unsafe fn test_info_list(this: *mut Self) -> *mut VectorTestInfoPtrAllocator_2 {
        &raw mut (*this).test_info_list
    }

    /// Gets the (immutable) vector of TestInfos in this TestSuite.
    #[inline]
    pub unsafe fn test_info_list_const(this: *const Self) -> *const VectorTestInfoPtrAllocator_2 {
        &raw const (*this).test_info_list
    }

    /// Sets the should_run member.
    #[inline]
    pub unsafe fn set_should_run(this: *mut Self, should: bool) { (*this).should_run = should; }

    /// Clears the results of all tests in the given test suite.
    #[inline]
    pub unsafe fn clear_test_suite_result(test_suite: *mut Self) { Self::clear_result(test_suite); }

    /// Runs set_up_test_suite() for this TestSuite.  This wrapper is needed
    /// for catching exceptions thrown from set_up_test_suite().
    #[inline]
    pub unsafe fn run_set_up_test_suite(this: *mut Self) {
        if !(*this).set_up_tc.is_none() {
            rt::known((*this).set_up_tc)();
        }
    }

    /// Runs tear_down_test_suite() for this TestSuite.  This wrapper is
    /// needed for catching exceptions thrown from tear_down_test_suite().
    #[inline]
    pub unsafe fn run_tear_down_test_suite(this: *mut Self) {
        if !(*this).tear_down_tc.is_none() {
            rt::known((*this).tear_down_tc)();
        }
    }

    /// Returns true if and only if test passed.
    #[inline]
    pub unsafe fn test_passed(test_info: *const TestInfo) -> bool {
        TestInfo::should_run(test_info) && TestResult::passed(TestInfo::result(test_info))
    }

    /// Returns true if and only if test skipped.
    #[inline]
    pub unsafe fn test_skipped(test_info: *const TestInfo) -> bool {
        TestInfo::should_run(test_info) && TestResult::skipped(TestInfo::result(test_info))
    }

    /// Returns true if and only if test failed.
    #[inline]
    pub unsafe fn test_failed(test_info: *const TestInfo) -> bool {
        TestInfo::should_run(test_info) && TestResult::failed(TestInfo::result(test_info))
    }

    /// Returns true if and only if the test is disabled and will be reported in
    /// the XML report.
    #[inline]
    pub unsafe fn test_reportable_disabled(test_info: *const TestInfo) -> bool {
        TestInfo::is_reportable(test_info) && (*test_info).is_disabled
    }

    /// Returns true if and only if test is disabled.
    #[inline]
    pub unsafe fn test_disabled(test_info: *const TestInfo) -> bool { (*test_info).is_disabled }

    /// Returns true if and only if this test will appear in the XML report.
    #[inline]
    pub unsafe fn test_reportable(test_info: *const TestInfo) -> bool { TestInfo::is_reportable(test_info) }

    /// Returns true if the given test should run.
    #[inline]
    pub unsafe fn should_run_test(test_info: *const TestInfo) -> bool { TestInfo::should_run(test_info) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSuiteVtable {
    pub destroy: unsafe fn(*mut TestSuite),
    pub delete: unsafe fn(*mut TestSuite),
}

pub static TEST_SUITE_VTABLE: rt::Const<(rt::VTable<TestSuiteVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestSuiteVtable {
        destroy: TestSuite::destroy,
        delete: |p0| unsafe {
            TestSuite::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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
    pub vptr: *const rt::Table,
}

impl Environment {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ENVIRONMENT_VTABLE.0.0.slots as *const rt::Table } }
}

/// If you see an error about overriding the following function or
/// about it being private, you have mis-spelled set_up() as setup().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentSetupShouldBeSpelledSetUp {
    pub _empty: u8,
}

impl Environment {
    /// The d'tor is virtual as we need to subclass Environment.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Override this to define how to set up the environment.
    #[inline]
    pub unsafe fn set_up(this: *mut Self) {}

    /// Override this to define how to tear down the environment.
    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {}

    #[inline]
    pub unsafe fn setup(this: *mut Self) -> *mut EnvironmentSetupShouldBeSpelledSetUp {
        std::ptr::null_mut::<EnvironmentSetupShouldBeSpelledSetUp>()
    }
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
    type_info: std::ptr::null(),
    slots: EnvironmentVtable {
        destroy: Environment::destroy,
        delete: |p0| unsafe {
            Environment::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: Environment::set_up,
        tear_down: Environment::tear_down,
        setup: Environment::setup,
    },
},));

/// The interface for tracing execution of tests. The methods are organized in
/// the order the corresponding events are fired.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEventListener {
    pub vptr: *const rt::Table,
}

impl TestEventListener {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TEST_EVENT_LISTENER_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Fired before the test suite starts.
    #[inline]
    pub unsafe fn on_test_suite_start(this: *mut Self, p1: *const TestSuite) {}

    //  Legacy API is deprecated but still available

    #[inline]
    pub unsafe fn on_test_case_start(this: *mut Self, p1: *const TestSuite) {}

    /// Fired when a test is disabled
    #[inline]
    pub unsafe fn on_test_disabled(this: *mut Self, p1: *const TestInfo) {}

    /// Fired after the test suite ends.
    #[inline]
    pub unsafe fn on_test_suite_end(this: *mut Self, p1: *const TestSuite) {}

    //  Legacy API is deprecated but still available

    #[inline]
    pub unsafe fn on_test_case_end(this: *mut Self, p1: *const TestSuite) {}
}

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

pub static TEST_EVENT_LISTENER_VTABLE: rt::Const<(rt::VTable<TestEventListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestEventListenerVtable {
            destroy: TestEventListener::destroy,
            delete: |p0| unsafe {
                TestEventListener::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_test_program_start: |p0, p1| rt::pure_virtual(),
            on_test_iteration_start: |p0, p1, p2| rt::pure_virtual(),
            on_environments_set_up_start: |p0, p1| rt::pure_virtual(),
            on_environments_set_up_end: |p0, p1| rt::pure_virtual(),
            on_test_suite_start: TestEventListener::on_test_suite_start,
            on_test_case_start: TestEventListener::on_test_case_start,
            on_test_start: |p0, p1| rt::pure_virtual(),
            on_test_disabled: TestEventListener::on_test_disabled,
            on_test_part_result: |p0, p1| rt::pure_virtual(),
            on_test_end: |p0, p1| rt::pure_virtual(),
            on_test_suite_end: TestEventListener::on_test_suite_end,
            on_test_case_end: TestEventListener::on_test_case_end,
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

impl EmptyTestEventListener {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestEventListener::new() };
        this.base.vptr = &raw const EMPTY_TEST_EVENT_LISTENER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestEventListener::destroy(this as *mut TestEventListener); }

    #[inline]
    pub unsafe fn on_test_program_start(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_test_iteration_start(this: *mut Self, p1: *const UnitTest, p2: i32) {}

    #[inline]
    pub unsafe fn on_environments_set_up_start(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_environments_set_up_end(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_test_suite_start(this: *mut Self, p1: *const TestSuite) {}

    //  Legacy API is deprecated but still available

    #[inline]
    pub unsafe fn on_test_case_start(this: *mut Self, p1: *const TestSuite) {}

    #[inline]
    pub unsafe fn on_test_start(this: *mut Self, p1: *const TestInfo) {}

    #[inline]
    pub unsafe fn on_test_disabled(this: *mut Self, p1: *const TestInfo) {}

    #[inline]
    pub unsafe fn on_test_part_result(this: *mut Self, p1: *const TestPartResult) {}

    #[inline]
    pub unsafe fn on_test_end(this: *mut Self, p1: *const TestInfo) {}

    #[inline]
    pub unsafe fn on_test_suite_end(this: *mut Self, p1: *const TestSuite) {}

    #[inline]
    pub unsafe fn on_test_case_end(this: *mut Self, p1: *const TestSuite) {}

    #[inline]
    pub unsafe fn on_environments_tear_down_start(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_environments_tear_down_end(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn on_test_iteration_end(this: *mut Self, p1: *const UnitTest, p2: i32) {}

    #[inline]
    pub unsafe fn on_test_program_end(this: *mut Self, p1: *const UnitTest) {}
}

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

pub static EMPTY_TEST_EVENT_LISTENER_VTABLE: rt::Const<(rt::VTable<EmptyTestEventListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmptyTestEventListenerVtable {
            destroy: EmptyTestEventListener::destroy,
            delete: |p0| unsafe {
                EmptyTestEventListener::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_test_program_start: EmptyTestEventListener::on_test_program_start,
            on_test_iteration_start: EmptyTestEventListener::on_test_iteration_start,
            on_environments_set_up_start: EmptyTestEventListener::on_environments_set_up_start,
            on_environments_set_up_end: EmptyTestEventListener::on_environments_set_up_end,
            on_test_suite_start: EmptyTestEventListener::on_test_suite_start,
            on_test_case_start: EmptyTestEventListener::on_test_case_start,
            on_test_start: EmptyTestEventListener::on_test_start,
            on_test_disabled: EmptyTestEventListener::on_test_disabled,
            on_test_part_result: EmptyTestEventListener::on_test_part_result,
            on_test_end: EmptyTestEventListener::on_test_end,
            on_test_suite_end: EmptyTestEventListener::on_test_suite_end,
            on_test_case_end: EmptyTestEventListener::on_test_case_end,
            on_environments_tear_down_start: EmptyTestEventListener::on_environments_tear_down_start,
            on_environments_tear_down_end: EmptyTestEventListener::on_environments_tear_down_end,
            on_test_iteration_end: EmptyTestEventListener::on_test_iteration_end,
            on_test_program_end: EmptyTestEventListener::on_test_program_end,
        },
    },));

/// TestEventListeners lets users add listeners to track events in Google Test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEventListeners {
    /// The actual list of listeners.
    pub repeater: *mut TestEventRepeater,
    /// Listener responsible for the standard result output.
    pub default_result_printer: *mut TestEventListener,
    /// Listener responsible for the creation of the XML output file.
    pub default_xml_generator: *mut TestEventListener,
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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTest {
    pub vptr: *const rt::Table,
    /// Protects mutable state in *impl_.  This is mutable as some const
    /// methods need to lock it too.
    pub mutex: Mutex,
    /// Opaque implementation object.  This field is never changed once
    /// the object is constructed.  We don't mark it as const here, as
    /// doing so will cause a warning in the constructor of UnitTest.
    /// Mutable state in *impl_ is protected by mutex.
    pub impl_: *mut UnitTestImpl,
}

impl UnitTest {
    /// Accessors for the implementation object.
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut UnitTestImpl { (*this).impl_ }

    #[inline]
    pub unsafe fn impl_const(this: *const Self) -> *const UnitTestImpl { (*this).impl_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTestVtable {
    pub destroy: unsafe fn(*mut UnitTest),
    pub delete: unsafe fn(*mut UnitTest),
}

impl rt::Destroy for UnitTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnitTest) { UnitTest::destroy(this) }
}

pub static UNIT_TEST_VTABLE: rt::Const<(rt::VTable<UnitTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnitTestVtable {
        destroy: UnitTest::destroy,
        delete: |p0| unsafe {
            UnitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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
#[inline]
pub unsafe fn add_global_test_environment(env: *mut Environment) -> *mut Environment {
    UnitTest::add_environment(UnitTest::get_instance(), env)
}

/// Separate the error generating code from the code path to reduce the stack
/// frame size of cmp_helper_eq. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_* in a tight loop.
pub unsafe fn cmp_helper_eq_failure_ptr_ptr<T1: Copy, T2: Copy, T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T2,
) where
    PointerPrinter: PrintValue<T1, T> + PrintValue<T2, U>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message::<*const T1, *const T2, FormatForComparison, T>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message::<*const T2, *const T1, FormatForComparison, U>(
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

pub unsafe fn cmp_helper_eq_failure_mutrtcvoid_ptr<T1: Copy, T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const *mut rt::c_void,
) where
    PointerPrinter: PrintValue<T1, T>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message::<*const T1, *const *mut rt::c_void, FormatForComparison, T>(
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
                format_for_comparison_failure_message_mutrtcvoid::<T1>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure<T1: Copy, T2: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T2,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_2::<T1, T2>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_2::<T2, T1>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_void_ptr<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *mut rt::c_void,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message::<*const *mut T, *const *mut rt::c_void, FormatForComparison, T>(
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
                format_for_comparison_failure_message_void_2::<*mut T>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_bool(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const bool,
    rhs: *const bool,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_bool::<bool>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_bool::<bool>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_2<T1: Copy, T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T1,
) where
    T: Format<T1, ()>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message::<T1, *const T1, T, ()>(t.p(), *lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message::<T1, *const T1, T, ()>(t_2.p(), *rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_string_2<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [i8; N],
    rhs: *const basic_string<i8>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_i8_array::<N, basic_string<i8>, FormatForComparisonStrString>(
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
                format_for_comparison_failure_message_string::<[i8; N]>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_string_view<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [i8; N],
    rhs: *const basic_string_view<i8, CharTraitsI8>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_i8_array::<
            N,
            basic_string_view<i8, CharTraitsI8>,
            FormatForComparisonStrStringView,
        >(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_string_view::<[i8; N]>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_i32<T1: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const [i32; 3],
) where
    PointerPrinter: PrintValue<T1, i32>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message::<*const T1, *const [i32; 3], FormatForComparison, i32>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_i32::<T1>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_3<T1: Copy, T2: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T2,
) where
    T1: PrintTo,
    T2: PrintTo,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_3::<T1, T2, UniversalPrinter>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_3::<T2, T1, UniversalPrinter>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_void_ptr_2<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *const rt::c_void,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message::<*const *mut T, *const *const rt::c_void, FormatForComparison, T>(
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
                format_for_comparison_failure_message_void::<*mut T>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_4<T1: Copy, T2: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T2,
) where
    *const T1: PrintTo,
    *const T2: PrintTo,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_5::<T1, *const T2, UniversalPrinter>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_5::<T2, *const T1, UniversalPrinter>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_g_ced_ptr<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const *mut T,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_2::<SentinelPointer, *mut T>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message::<*const *mut T, SentinelPointer, FormatForComparison, T>(
                    t_2.p(),
                    rhs,
                    *lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_sentinel_pointer<T2: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const T2,
) where
    *const T2: PrintTo,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_2::<SentinelPointer, T2>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_5::<T2, SentinelPointer, UniversalPrinter>(t_2.p(), rhs, *lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_f64_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const f64,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_f64::<f64>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_f64::<f64>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_f64<T2: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const T2,
) where
    basic_ostream: Shl<T2>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_f64::<T2>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_6::<T2, f64>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_f32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f32,
    rhs: *const f32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_f32(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_f32(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i8,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_6::<i32, i8>(t.p(), lhs, rhs);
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

pub unsafe fn cmp_helper_eq_failure_f64_2<T1: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const f64,
) where
    basic_ostream: Shl<T1>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_6::<T1, f64>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_f64::<T1>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_5<T1: Copy, T2: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T2,
) where
    basic_ostream: Shl<T1> + Shl<T2>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_6::<T1, T2>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_6::<T2, T1>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_optional<T1: Copy, T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const optional<T>,
) where
    basic_ostream: Shl<T1> + Shl<T>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_6::<T1, optional<T>>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_optional::<T, *const T1>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_u8_2<T1: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const u8,
) where
    basic_ostream: Shl<T1>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_6::<T1, u8>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_u8::<T1>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub trait CmpHelperEqFailure_2<T, T2>: Sized {
    unsafe fn cmp_helper_eq_failure(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const nullopt_t,
        rhs: *const T2,
    );
}

pub unsafe fn cmp_helper_eq_failure_f64_optional(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const nullopt_t,
    rhs: *const optional<f64>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_3::<nullopt_t, optional<f64>, UniversalPrinterNulloptT>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_f64_optional(t_2.p(), rhs, *lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_g_ced_basic_persistent<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const BasicPersistent<GCed, T>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_mutrtcvoid::<BasicPersistent<GCed, T>>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_5::<
                    BasicPersistent<GCed, T>,
                    *const *mut rt::c_void,
                    UniversalPrinter,
                >(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_unique_ptr<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const unique_ptr<T, destroyer>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_mutrtcvoid::<unique_ptr<T, destroyer>>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_7::<unique_ptr<T, destroyer>, *mut rt::c_void, T, destroyer>(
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

pub unsafe fn cmp_helper_eq_failure_nullopt_t<T1: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const nullopt_t,
) where
    UniversalPrinterOptional<T1>: Print<*const T1>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_5::<T1, nullopt_t, UniversalPrinterOptional<T1>>(t.p(), lhs, *rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_3::<nullopt_t, T1, UniversalPrinterNulloptT>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub trait CmpHelperEqFailure<T1>: Sized {
    unsafe fn cmp_helper_eq_failure(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const T1,
        rhs: *const nullopt_t,
    );
}

pub unsafe fn cmp_helper_eq_failure_6<T1: Copy, T2: Copy, T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T2,
) where
    T: Print<*const T1>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_5::<T1, *const T2, T>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_2::<T2, T1>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_pair<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const pair<T, U>,
    rhs: *const pair<T, U>,
) where
    *const pair<T, U>: PrintTo_2<T, U>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_7::<pair<T, U>, pair<T, U>, T, U>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_7::<pair<T, U>, pair<T, U>, T, U>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_string<T2: Copy, T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string<i8>,
    rhs: *const T2,
) where
    T: Format<T2, ()>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_string::<T2>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message::<T2, *const basic_string<i8>, T, ()>(t_2.p(), *rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_i8_array<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string<i8>,
    rhs: *const [i8; N],
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_string::<[i8; N]>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_i8_array::<N, basic_string<i8>, FormatForComparisonStrString>(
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

pub unsafe fn cmp_helper_eq_failure_mutrtcvoid_unique_ptr<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const unique_ptr<T, U>,
    rhs: *const *mut rt::c_void,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_7::<unique_ptr<T, U>, *mut rt::c_void, T, U>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_mutrtcvoid::<unique_ptr<T, U>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_u8<T2: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const T2,
) where
    basic_ostream: Shl<T2>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_u8::<T2>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_6::<T2, u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_str<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [u8; N],
    rhs: *const *const u8,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_u8_array::<N, *const u8>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_str::<[u8; N]>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_7<T1: Copy, T2: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T2,
) where
    T1: PrintTo,
    basic_ostream: Shl<T2>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_3::<T1, T2, UniversalPrinter>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_6::<T2, T1>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_magic_numbers_for_division<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MagicNumbersForDivision<T>,
    rhs: *const MagicNumbersForDivision<T>,
) where
    basic_ostream: Shl<T>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_8::<MagicNumbersForDivision<T>, MagicNumbersForDivision<T>, T>(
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
                format_for_comparison_failure_message_8::<MagicNumbersForDivision<T>, MagicNumbersForDivision<T>, T>(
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

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_failure_tagged<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TaggedObject,
    rhs: *const Tagged<T>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_object::<Tagged<T>>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_3::<Tagged<T>, TaggedObject, UniversalPrinter>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const u32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_9::<u32>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_9::<u32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_fn<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Option<T>,
    rhs: *const Option<T>,
) where
    FunctionPointerPrinter: PrintValue_2<T>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_fn::<T, *const Option<T>>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_fn::<T, *const Option<T>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn cmp_helper_eq_failure_ptr_void<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const *mut T,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_void_2::<*mut T>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message::<*const *mut T, *const *mut rt::c_void, FormatForComparison, T>(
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

pub unsafe fn cmp_helper_eq_failure_void_void(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const *mut rt::c_void,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        format_for_comparison_failure_message_void_2::<*mut rt::c_void>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_void_2::<*mut rt::c_void>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

impl CmpHelperEqFailure_2<f64, optional<f64>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq_failure(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const nullopt_t,
        rhs: *const optional<f64>,
    ) {
        cmp_helper_eq_failure_f64_optional(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEqFailure_2<usize, optional<usize>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq_failure(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const nullopt_t,
        rhs: *const optional<usize>,
    ) {
        cmp_helper_eq_failure_usize_optional(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEqFailure<OptionalStringBasicString> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq_failure(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const OptionalStringBasicString,
        rhs: *const nullopt_t,
    ) {
        cmp_helper_eq_failure_nullopt_t::<OptionalStringBasicString>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEqFailure<optional<u8>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq_failure(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const optional<u8>,
        rhs: *const nullopt_t,
    ) {
        cmp_helper_eq_failure_nullopt_t::<optional<u8>>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEqFailure<optional<usize>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq_failure(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const optional<usize>,
        rhs: *const nullopt_t,
    ) {
        gtest::cmp_helper_eq_failure_nullopt_t(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

/// The helper function for {ASSERT|EXPECT}_EQ.
pub unsafe fn cmp_helper_eq_ptr_ptr<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *mut T,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptr_ptr::<*mut T, *mut T, T, T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub trait CmpHelperEq<T1, T2>: Sized {
    unsafe fn cmp_helper_eq(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const T1,
        rhs: *const T2,
    );
}

pub unsafe fn cmp_helper_eq_mutrtcvoid_ptr<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *mut rt::c_void,
) {
    if (*lhs).is_null() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_mutrtcvoid_ptr::<*mut T, T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq<T1: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T1,
) where
    T1: Eq_2,
{
    if <T1 as Eq_2>::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<T1, T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_void_ptr<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *mut rt::c_void,
) {
    if *lhs as *mut rt::c_void == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_void_ptr::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_bool(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const bool,
    rhs: *const bool,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_bool(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_string<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [i8; N],
    rhs: *const basic_string<i8>,
) {
    if eq_str(rhs, lhs as *const i8) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_string_2::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_string_view<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [i8; N],
    rhs: *const basic_string_view<i8, CharTraitsI8>,
) {
    if eq(*rhs, basic_string_view::<i8, CharTraitsI8>::from_s(lhs as *const i8)) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_string_view::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_ptr_ptr_2<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const T,
    rhs: *const *const T,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptr_ptr::<*const T, *const T, T, T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_ptr_ptr_3<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const T,
    rhs: *const *mut T,
) {
    if *lhs == *rhs as *const T {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptr_ptr::<*const T, *mut T, T, T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_mutrtcvoid_ptr_2<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const T,
    rhs: *const *mut rt::c_void,
) {
    if (*lhs).is_null() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_mutrtcvoid_ptr::<*const T, T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_g_ced_ptr_derived_g_ced<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *mut U,
) {
    if *lhs as *mut U == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptr_ptr::<*mut T, *mut U, T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_ptr_ptr_4<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *const U,
) {
    if *lhs as *const U == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptr_ptr::<*mut T, *const U, T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_void_ptr_2<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *const rt::c_void,
) {
    if *lhs as *const rt::c_void == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_void_ptr_2::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_g_ced_basic_cross_thread_persistent_derived_g_ced<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicCrossThreadPersistent<DerivedGCed, T>,
    rhs: *const BasicCrossThreadPersistent<GCed, T>,
) {
    if BasicCrossThreadPersistent::<DerivedGCed, T>::to_derived_g_ced_ptr(lhs) as *mut GCed
        == BasicCrossThreadPersistent::<GCed, T>::to_g_ced_ptr(rhs)
    {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<BasicCrossThreadPersistent<DerivedGCed, T>, BasicCrossThreadPersistent<GCed, T>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_g_ced_basic_cross_thread_persistent<T1: Copy, T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const BasicCrossThreadPersistent<GCed, T>,
) where
    T1: ToGCedPtr<GCed>,
    *const T1: PrintTo,
{
    if <T1 as ToGCedPtr<GCed>>::to_g_ced_ptr(lhs) == BasicCrossThreadPersistent::<GCed, T>::to_g_ced_ptr(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<T1, BasicCrossThreadPersistent<GCed, T>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_g_ced_basic_persistent_g_ced<T: Copy, U: Copy, V: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicMember<GCed, T, U>,
    rhs: *const BasicPersistent<GCed, V>,
) {
    if eq_g_ced::<T, U, V>(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<BasicMember<GCed, T, U>, BasicPersistent<GCed, V>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_basic_persistent<T: Copy, U: Copy, V: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicPersistent<T, U>,
    rhs: *const BasicPersistent<V, U>,
) where
    *const BasicPersistent<T, U>: Eq<V, U> + PrintTo,
    *const BasicPersistent<V, U>: PrintTo,
{
    if <*const BasicPersistent<T, U> as Eq<V, U>>::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<BasicPersistent<T, U>, BasicPersistent<V, U>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_g_ced_ptr_sentinel_pointer<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const *mut T,
) {
    if (*lhs).to_g_ced_ptr::<T>() == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_g_ced_ptr::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_sentinel_pointer<T2: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const T2,
) where
    T2: ToGCedPtr<GCed>,
    *const T2: PrintTo,
{
    if (*lhs).to_g_ced_ptr::<GCed>() == <T2 as ToGCedPtr<GCed>>::to_g_ced_ptr(rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_sentinel_pointer::<T2>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_f64_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const f64,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_f64_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const i32,
) {
    if *lhs == *rhs as f64 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_f64::<i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const usize,
) {
    if *lhs == *rhs as f64 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_f64::<usize>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_f32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f32,
    rhs: *const f32,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_f32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i8(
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
    cmp_helper_eq_failure_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i32,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<i32, i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_isize_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const isize,
) {
    if *lhs as isize == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<i32, isize>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_optional_2<T1: Copy, T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const optional<T>,
) where
    *const T1: Eq_3<T>,
    basic_ostream: Shl<T1> + Shl<T>,
{
    if <*const T1 as Eq_3<T>>::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_optional::<T1, T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_isize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const isize,
    rhs: *const i32,
) {
    if *lhs == *rhs as isize {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<isize, i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_isize_isize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const isize,
    rhs: *const isize,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<isize, isize>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_wrap_iter<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __wrap_iter<T>,
    rhs: *const __wrap_iter<T>,
) where
    __wrap_iter<T>: unique_array::Eq<T>,
{
    if <__wrap_iter<T> as unique_array::Eq<T>>::eq(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<__wrap_iter<T>, __wrap_iter<T>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_array<T: Copy, const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const array<T, N>,
    rhs: *const array<T, N>,
) where
    *const array<T, N>: PrintTo,
{
    if crate::lib::array::eq::<T, N>(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<array<T, N>, array<T, N>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_optional_nullopt_t<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const nullopt_t,
    rhs: *const optional<T>,
) where
    *mut AssertionResult: CmpHelperEqFailure_2<T, optional<T>>,
{
    if eq_x_2::<T>(*rhs, *lhs) {
        assertion_success(ret);
        return;
    }
    <*mut AssertionResult as CmpHelperEqFailure_2<T, optional<T>>>::cmp_helper_eq_failure(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_g_ced_basic_persistent_mutrtcvoid<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const BasicPersistent<GCed, T>,
) {
    if BasicPersistent::<GCed, T>::to_g_ced_ptr(rhs).is_null() {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_g_ced_basic_persistent::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_unique_ptr<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const unique_ptr<T, destroyer>,
) {
    if eq_unique_ptr::<T, destroyer>(*rhs, std::ptr::null_mut::<rt::c_void>()) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_unique_ptr::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_nullopt_t<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const optional<T>,
    rhs: *const nullopt_t,
) where
    *mut AssertionResult: CmpHelperEqFailure<optional<T>>,
{
    if eq_x_2::<T>(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    <*mut AssertionResult as CmpHelperEqFailure<optional<T>>>::cmp_helper_eq_failure(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_optional<T2: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const optional<T2>,
    rhs: *const T2,
) where
    *const optional<T2>: crate::lib::optional::Eq_2<T2>,
{
    if <*const optional<T2> as crate::lib::optional::Eq_2<T2>>::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_6::<optional<T2>, T2, UniversalPrinterOptional<optional<T2>>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_pair<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const pair<T, U>,
    rhs: *const pair<T, U>,
) where
    pair<T, U>: utility::Eq_2,
    *const pair<T, U>: PrintTo_2<T, U>,
{
    if <pair<T, U> as utility::Eq_2>::eq(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_pair::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_ptr_reverse_iterator<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const reverse_iterator<*mut T>,
    rhs: *const reverse_iterator<*mut T>,
) {
    if eq_reverse_iterator_ptr::<T>(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<reverse_iterator<*mut T>, reverse_iterator<*mut T>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_set<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
    rhs: *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
) where
    set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: Begin<*const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>, __tree_const_iterator<T, *mut U>>
        + End<*const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>, __tree_const_iterator<T, *mut U>>,
    __equal_to: Invoke<T, T, bool, *mut __equal_to, *const T, *const T, 0, 0, 0, 0, 0, 0>,
    U: GetValue<T>,
    *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: PrintTo,
{
    if crate::lib::set::eq::<T, less<T>, U>(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<
        set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
        set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
    >(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_i8_array<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string<i8>,
    rhs: *const [i8; N],
) {
    if eq_str(lhs, rhs as *const i8) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_i8_array::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_mutrtcvoid_unique_ptr<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const unique_ptr<T, U>,
    rhs: *const *mut rt::c_void,
) {
    if eq_unique_ptr::<T, U>(*lhs, std::ptr::null_mut::<rt::c_void>()) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_mutrtcvoid_unique_ptr::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_vector_2<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector<T, allocator<T>>,
    rhs: *const vector<T, allocator<T>>,
) where
    __equal_to: Invoke<T, T, bool, *mut __equal_to, *const T, *const T, 0, 0, 0, 0, 0, 0>,
    *const vector<T, allocator<T>>: PrintTo,
{
    if eq_2::<T>(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<vector<T, allocator<T>>, vector<T, allocator<T>>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn cmp_helper_eq_vector_3<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector<T, allocator<T>>,
    rhs: *const vector<T, allocator<T>>,
) where
    *const vector<T, allocator<T>>: PrintTo,
{
    if crate::lib::vector::eq::<T>(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<vector<T, allocator<T>>, vector<T, allocator<T>>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_str<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [u8; N],
    rhs: *const *const u8,
) {
    if lhs as *const u8 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_str::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const u32,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<u32, u32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const usize,
) {
    if *lhs as usize == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<u32, usize>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_f64_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const f64,
) {
    if *lhs as f64 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_f64_2::<usize>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const u32,
) {
    if *lhs == *rhs as usize {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<usize, u32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const usize,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5::<usize, usize>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_local<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Local<T>,
    rhs: *const Local<U>,
) {
    if Local::<T>::eq::<U>(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<Local<T>, Local<U>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_object<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TracedReference<T>,
    rhs: *const Local<Object>,
) {
    if v8_traced_handle::eq((*lhs).base.base, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<TracedReference<T>, Local<Object>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_traced_reference<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TracedReference<T>,
    rhs: *const TracedReference<U>,
) {
    if crate::include::v8_traced_handle::eq((*lhs).base.base, rhs as *const TracedReferenceBase) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<TracedReference<T>, TracedReference<U>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_2<T1: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T1,
) where
    *const T1: unique_array::Eq<i32>,
{
    if <*const T1 as unique_array::Eq<i32>>::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<T1, T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_flags<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Flags<T, u32, u32>,
    rhs: *const Flags<T, u32, u32>,
) {
    if (*lhs).eq_2(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<Flags<T, u32, u32>, Flags<T, u32, u32>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_strong_alias<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const StrongAlias<T, u32>,
    rhs: *const StrongAlias<T, u32>,
) {
    if strong_alias::eq_2::<T>(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<StrongAlias<T, u32>, StrongAlias<T, u32>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_time_delta(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TimeDelta,
    rhs: *const TimeDelta,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<TimeDelta, TimeDelta>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_span<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const UniqueArray<i32, T>,
    rhs: *const SpanI32_3,
) where
    T: Equal<__wrap_iter<*const i32>>,
    UniqueArray<i32, T>: unique_array::End<T>,
{
    if eq_span::<i32, T>(lhs, span::<i32, *const i32>::from_span_3(*rhs)) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<UniqueArray<i32, T>, SpanI32_3>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_vector<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ConstVector<T>,
    rhs: *const ConstVector<T>,
) where
    *const T: EqualImpl<*const T, __equal_to, __identity>,
    *const ConstVector<T>: PrintTo,
{
    if (*lhs).eq_vector(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<ConstVector<T>, ConstVector<T>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_3<T1: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T1,
) {
    if IteratorBase::eq(lhs as *const IteratorBase, rhs as *const IteratorBase) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<T1, T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_tagged_tagged<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged<T>,
    rhs: *const Tagged<U>,
) {
    if (*lhs).base.base.eq((*rhs).base.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<Tagged<T>, Tagged<U>>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_eq_tagged_object<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TaggedObject,
    rhs: *const Tagged<T>,
) {
    if (*lhs).base.eq((*rhs).base.base) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_tagged::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_4<T1: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T1,
) where
    T1: external_reference::Eq,
    *const T1: PrintTo,
{
    if <T1 as external_reference::Eq>::eq(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<T1, T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_5<T1: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T1,
) where
    *const T1: external_reference::Eq + PrintTo,
{
    if <*const T1 as external_reference::Eq>::eq(lhs, rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4::<T1, T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_6<T1: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T1,
) where
    T1: external_reference::Eq + PrintTo,
{
    if <T1 as external_reference::Eq>::eq(*lhs, *rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_3::<T1, T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_7(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const u32,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_fn<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Option<T>,
    rhs: *const Option<T>,
) where
    FunctionPointerPrinter: PrintValue_2<T>,
{
    if rt::fn_address(*lhs) == rt::fn_address(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_fn::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_ptr_void<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const *mut T,
) {
    if *lhs == *rhs as *mut rt::c_void {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_ptr_void::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_void_void(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const *mut rt::c_void,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_void_void(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_extern_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ExternKind,
    rhs: *const ExternKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<ExternKind, ExternKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_mutability(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Mutability,
    rhs: *const Mutability,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<Mutability, Mutability>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_val_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ValKind,
    rhs: *const ValKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure::<ValKind, ValKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

impl<T: Copy> CmpHelperEq<*mut T, *mut T> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut T,
        rhs: *const *mut T,
    ) {
        cmp_helper_eq_ptr_ptr::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<bool, bool> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const bool,
        rhs: *const bool,
    ) {
        cmp_helper_eq_bool(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<bool, i32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const bool,
        rhs: *const i32,
    ) {
        cmp_helper_eq_bool_i32(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<bool, SourceLocation> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const bool,
        rhs: *const SourceLocation,
    ) {
        cmp_helper_eq_bool_source_location(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<i8, i8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i8,
        rhs: *const i8,
    ) {
        cmp_helper_eq_i8_i8(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> CmpHelperEq<[i8; N], basic_string<i8>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const [i8; N],
        rhs: *const basic_string<i8>,
    ) {
        cmp_helper_eq_string::<N>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<[i8; 1], *const i8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const [i8; 1],
        rhs: *const *const i8,
    ) {
        gtest::cmp_helper_eq_i8_array(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> CmpHelperEq<[i8; N], basic_string_view<i8, CharTraitsI8>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const [i8; N],
        rhs: *const basic_string_view<i8, CharTraitsI8>,
    ) {
        cmp_helper_eq_string_view::<N>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<*const i8, basic_string<i8>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const i8,
        rhs: *const basic_string<i8>,
    ) {
        cmp_helper_eq_str_string(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<*const i8, basic_string_view<i8, CharTraitsI8>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const i8,
        rhs: *const basic_string_view<i8, CharTraitsI8>,
    ) {
        cmp_helper_eq_str_string_view(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy> CmpHelperEq<*const T, *const T> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const T,
        rhs: *const *const T,
    ) {
        cmp_helper_eq_ptr_ptr_2::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy> CmpHelperEq<*const T, *mut T> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const T,
        rhs: *const *mut T,
    ) {
        cmp_helper_eq_ptr_ptr_3::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<*const i32, [i32; 3]> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const i32,
        rhs: *const [i32; 3],
    ) {
        cmp_helper_eq_i32_ptr(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<*const rt::c_void, StackSlot> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const rt::c_void,
        rhs: *const StackSlot,
    ) {
        cmp_helper_eq_void_stack_slot(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<DetailLevel, DetailLevel> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const DetailLevel,
        rhs: *const DetailLevel,
    ) {
        cmp_helper_eq_detail_level(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<*mut CompactableGCed, BasicMemberCompactableGCed> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut CompactableGCed,
        rhs: *const BasicMemberCompactableGCed,
    ) {
        cmp_helper_eq_compactable_g_ced_ptr(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<*mut T, *const rt::c_void> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut T,
        rhs: *const *const rt::c_void,
    ) {
        cmp_helper_eq_void_ptr_2::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<AgeTableAge, AgeTableAge> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const AgeTableAge,
        rhs: *const AgeTableAge,
    ) {
        cmp_helper_eq_age_table_age(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T1: Copy, T: Copy> CmpHelperEq<T1, BasicCrossThreadPersistent<GCed, T>> for *mut AssertionResult
where
    T1: ToGCedPtr<GCed>,
    *const T1: PrintTo,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const T1,
        rhs: *const BasicCrossThreadPersistent<GCed, T>,
    ) {
        cmp_helper_eq_g_ced_basic_cross_thread_persistent::<T1, T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<BasicMemberCompactableGCed, *mut CompactableGCed> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BasicMemberCompactableGCed,
        rhs: *const *mut CompactableGCed,
    ) {
        cmp_helper_eq_compactable_g_ced_basic_member(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> CmpHelperEq<BasicMember<GCed, T, U>, BasicPersistent<GCed, V>>
    for *mut AssertionResult
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BasicMember<GCed, T, U>,
        rhs: *const BasicPersistent<GCed, V>,
    ) {
        cmp_helper_eq_g_ced_basic_persistent_g_ced::<T, U, V>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy, U: Copy, V: Copy> CmpHelperEq<BasicPersistent<T, U>, BasicPersistent<V, U>> for *mut AssertionResult
where
    *const BasicPersistent<T, U>: Eq<V, U> + PrintTo,
    *const BasicPersistent<V, U>: PrintTo,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BasicPersistent<T, U>,
        rhs: *const BasicPersistent<V, U>,
    ) {
        cmp_helper_eq_basic_persistent::<T, U, V>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy> CmpHelperEq<SentinelPointer, *mut T> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SentinelPointer,
        rhs: *const *mut T,
    ) {
        cmp_helper_eq_g_ced_ptr_sentinel_pointer::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<SentinelPointer, BasicMemberGCedStrongMemberTagCustomWriteBarrierPolicy> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SentinelPointer,
        rhs: *const BasicMemberGCedStrongMemberTagCustomWriteBarrierPolicy,
    ) {
        gtest::cmp_helper_eq_sentinel_pointer(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<WriteBarrierType, WriteBarrierType> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const WriteBarrierType,
        rhs: *const WriteBarrierType,
    ) {
        cmp_helper_eq_write_barrier_type(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<f64, f64> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const f64,
        rhs: *const f64,
    ) {
        cmp_helper_eq_f64_f64(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<f64, i32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const f64,
        rhs: *const i32,
    ) {
        cmp_helper_eq_i32_f64(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<f64, usize> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const f64,
        rhs: *const usize,
    ) {
        cmp_helper_eq_usize_f64(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<f32, f32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const f32,
        rhs: *const f32,
    ) {
        cmp_helper_eq_f32(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<*mut i32, [i32; 3]> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut i32,
        rhs: *const [i32; 3],
    ) {
        cmp_helper_eq_i32_ptr_2(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<i32, i8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const i8,
    ) {
        cmp_helper_eq_i8(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<i32, f64> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const f64,
    ) {
        gtest::cmp_helper_eq_i32_f64(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<i32, i32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const i32,
    ) {
        cmp_helper_eq_i32_i32(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<i32, isize> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const isize,
    ) {
        cmp_helper_eq_isize_i32(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<i32, i16> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const i16,
    ) {
        cmp_helper_eq_i32_i16(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<i32, u8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const u8,
    ) {
        cmp_helper_eq_i32_u8(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<i32, u16> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const u16,
    ) {
        cmp_helper_eq_i32_u16(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<i32, MemoryReducerId> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const MemoryReducerId,
    ) {
        cmp_helper_eq_i32_memory_reducer_id(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<i32, DiagnosticSeverity> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const DiagnosticSeverity,
    ) {
        cmp_helper_eq_i32_diagnostic_severity(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<i64, i64> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i64,
        rhs: *const i64,
    ) {
        cmp_helper_eq_i64(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<isize, i32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const isize,
        rhs: *const i32,
    ) {
        cmp_helper_eq_i32_isize(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<isize, u32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const isize,
        rhs: *const u32,
    ) {
        cmp_helper_eq_isize(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<i16, i32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i16,
        rhs: *const i32,
    ) {
        cmp_helper_eq_i16_i32(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<i16, i16> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i16,
        rhs: *const i16,
    ) {
        cmp_helper_eq_i16_i16(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<i8, i32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i8,
        rhs: *const i32,
    ) {
        cmp_helper_eq_i8_i32(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy> CmpHelperEq<__wrap_iter<T>, __wrap_iter<T>> for *mut AssertionResult
where
    __wrap_iter<T>: unique_array::Eq<T>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const __wrap_iter<T>,
        rhs: *const __wrap_iter<T>,
    ) {
        cmp_helper_eq_wrap_iter::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy, const N: usize> CmpHelperEq<array<T, N>, array<T, N>> for *mut AssertionResult
where
    *const array<T, N>: PrintTo,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const array<T, N>,
        rhs: *const array<T, N>,
    ) {
        cmp_helper_eq_array::<T, N>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<atomic<JobState, AtomicBaseJobState>, JobState> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const atomic<JobState, AtomicBaseJobState>,
        rhs: *const JobState,
    ) {
        cmp_helper_eq_job_state(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<MapI32I32PairAllocator, MapI32I32PairAllocator> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MapI32I32PairAllocator,
        rhs: *const MapI32I32PairAllocator,
    ) {
        cmp_helper_eq_i32_map(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy> CmpHelperEq<nullopt_t, optional<T>> for *mut AssertionResult
where
    Self: CmpHelperEqFailure_2<T, optional<T>>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const nullopt_t,
        rhs: *const optional<T>,
    ) {
        cmp_helper_eq_optional_nullopt_t::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<*mut rt::c_void, BasicPersistent<GCed, T>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const BasicPersistent<GCed, T>,
    ) {
        cmp_helper_eq_g_ced_basic_persistent_mutrtcvoid::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy> CmpHelperEq<*mut rt::c_void, unique_ptr<T, destroyer>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const unique_ptr<T, destroyer>,
    ) {
        cmp_helper_eq_unique_ptr::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<OptionalStringBasicString, nullopt_t> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const OptionalStringBasicString,
        rhs: *const nullopt_t,
    ) {
        cmp_helper_eq_string_optional(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy> CmpHelperEq<optional<T>, nullopt_t> for *mut AssertionResult
where
    Self: CmpHelperEqFailure<optional<T>>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const optional<T>,
        rhs: *const nullopt_t,
    ) {
        cmp_helper_eq_nullopt_t::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy, U: Copy> CmpHelperEq<pair<T, U>, pair<T, U>> for *mut AssertionResult
where
    pair<T, U>: utility::Eq_2,
    *const pair<T, U>: PrintTo_2<T, U>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const pair<T, U>,
        rhs: *const pair<T, U>,
    ) {
        cmp_helper_eq_pair::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<SpanI32_3, UniqueArray<i32>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SpanI32_3,
        rhs: *const UniqueArray<i32>,
    ) {
        gtest::cmp_helper_eq_i32_span(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<basic_string<i8>, *mut i8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const basic_string<i8>,
        rhs: *const *mut i8,
    ) {
        cmp_helper_eq_string_basic_string_i8(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> CmpHelperEq<basic_string<i8>, [i8; N]> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const basic_string<i8>,
        rhs: *const [i8; N],
    ) {
        cmp_helper_eq_i8_array::<N>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<basic_string<i8>, *const i8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const basic_string<i8>,
        rhs: *const *const i8,
    ) {
        cmp_helper_eq_string_basic_string_str(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<basic_string_view<i8, CharTraitsI8>, [i8; 16]> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const basic_string_view<i8, CharTraitsI8>,
        rhs: *const [i8; 16],
    ) {
        gtest::cmp_helper_eq_string_view(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy, U: Copy> CmpHelperEq<unique_ptr<T, U>, *mut rt::c_void> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const unique_ptr<T, U>,
        rhs: *const *mut rt::c_void,
    ) {
        cmp_helper_eq_mutrtcvoid_unique_ptr::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy> CmpHelperEq<vector<T, allocator<T>>, vector<T, allocator<T>>> for *mut AssertionResult
where
    *const vector<T, allocator<T>>: PrintTo,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const vector<T, allocator<T>>,
        rhs: *const vector<T, allocator<T>>,
    ) {
        cmp_helper_eq_vector_3::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<*mut u8, *const u8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut u8,
        rhs: *const *const u8,
    ) {
        cmp_helper_eq_u8_ptr_str(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<u8, i32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u8,
        rhs: *const i32,
    ) {
        cmp_helper_eq_u8_i32(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<u8, u8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u8,
        rhs: *const u8,
    ) {
        cmp_helper_eq_u8_u8(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<u8, u32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u8,
        rhs: *const u32,
    ) {
        cmp_helper_eq_u8_u32(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<u8, usize> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u8,
        rhs: *const usize,
    ) {
        cmp_helper_eq_u8_usize(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<[u8; 17], *mut u8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const [u8; 17],
        rhs: *const *mut u8,
    ) {
        cmp_helper_eq_u8_array(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> CmpHelperEq<[u8; N], *const u8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const [u8; N],
        rhs: *const *const u8,
    ) {
        cmp_helper_eq_str::<N>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<u32, f64> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const f64,
    ) {
        cmp_helper_eq_u32_f64(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<u32, isize> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const isize,
    ) {
        cmp_helper_eq_u32_isize(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<u32, AtomicUsize> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const AtomicUsize,
    ) {
        gtest::cmp_helper_eq_u32_usize(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<u32, u8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const u8,
    ) {
        cmp_helper_eq_u32_u8(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<u32, usize> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const usize,
    ) {
        cmp_helper_eq_usize_u32(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<u64, u64> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u64,
        rhs: *const u64,
    ) {
        cmp_helper_eq_u64(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<usize, f64> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const usize,
        rhs: *const f64,
    ) {
        cmp_helper_eq_f64_usize(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<usize, u8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const usize,
        rhs: *const u8,
    ) {
        cmp_helper_eq_usize(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<usize, u32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const usize,
        rhs: *const u32,
    ) {
        cmp_helper_eq_u32_usize(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<usize, usize> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const usize,
        rhs: *const usize,
    ) {
        cmp_helper_eq_usize_usize(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<u16, i32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u16,
        rhs: *const i32,
    ) {
        cmp_helper_eq_u16_i32(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<u16, u32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u16,
        rhs: *const u32,
    ) {
        cmp_helper_eq_u16_u32(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<u16, u16> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u16,
        rhs: *const u16,
    ) {
        cmp_helper_eq_u16_u16(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<CrashKeySize, CrashKeySize> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const CrashKeySize,
        rhs: *const CrashKeySize,
    ) {
        cmp_helper_eq_crash_key_size(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy, U: Copy> CmpHelperEq<Local<T>, Local<U>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Local<T>,
        rhs: *const Local<U>,
    ) {
        cmp_helper_eq_local::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<MicrotasksPolicy, MicrotasksPolicy> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MicrotasksPolicy,
        rhs: *const MicrotasksPolicy,
    ) {
        cmp_helper_eq_microtasks_policy(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<PagePermissions, PagePermissions> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const PagePermissions,
        rhs: *const PagePermissions,
    ) {
        cmp_helper_eq_page_permissions(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<PromiseState, PromiseState> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const PromiseState,
        rhs: *const PromiseState,
    ) {
        cmp_helper_eq_promise_state(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<TracedReference<T>, Local<Object>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TracedReference<T>,
        rhs: *const Local<Object>,
    ) {
        cmp_helper_eq_object::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CmpHelperEq<TracedReference<T>, TracedReference<U>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TracedReference<T>,
        rhs: *const TracedReference<U>,
    ) {
        cmp_helper_eq_traced_reference::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<TracedReferenceBase, Local<Object>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TracedReferenceBase,
        rhs: *const Local<Object>,
    ) {
        cmp_helper_eq_traced_reference_base(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<Flag1, i32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Flag1,
        rhs: *const i32,
    ) {
        cmp_helper_eq_flag1(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<TestFlag, TestFlag> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TestFlag,
        rhs: *const TestFlag,
    ) {
        cmp_helper_eq_test_flag(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<Option_, i32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Option_,
        rhs: *const i32,
    ) {
        cmp_helper_eq_option(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<AddressRegion, AddressRegion> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const AddressRegion,
        rhs: *const AddressRegion,
    ) {
        cmp_helper_eq_address_region(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy> CmpHelperEq<Flags<T, u32, u32>, Flags<T, u32, u32>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Flags<T, u32, u32>,
        rhs: *const Flags<T, u32, u32>,
    ) {
        cmp_helper_eq_flags::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Flags<OperatorProperty, u8>,
        rhs: *const Flags<OperatorProperty, u8>,
    ) {
        cmp_helper_eq_operator_property_flags(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MagicNumbersForDivision<u32>,
        rhs: *const MagicNumbersForDivision<u32>,
    ) {
        cmp_helper_eq_u32_magic_numbers_for_division(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MagicNumbersForDivision<usize>,
        rhs: *const MagicNumbersForDivision<usize>,
    ) {
        cmp_helper_eq_usize_magic_numbers_for_division(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<SmallMapIteratorI8, SmallMapIteratorI8> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SmallMapIteratorI8,
        rhs: *const SmallMapIteratorI8,
    ) {
        cmp_helper_eq_small_map_iterator(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<StackSlot, *const rt::c_void> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const StackSlot,
        rhs: *const *const rt::c_void,
    ) {
        cmp_helper_eq_stack_slot(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl
    CmpHelperEq<
        ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
        ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
    > for *mut AssertionResult
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
        rhs: *const ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
    ) {
        cmp_helper_eq_threaded_list_base_iterator(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<Time, Time> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Time,
        rhs: *const Time,
    ) {
        cmp_helper_eq_time(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<TimeDelta, TimeDelta> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TimeDelta,
        rhs: *const TimeDelta,
    ) {
        cmp_helper_eq_time_delta(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy> CmpHelperEq<UniqueArray<i32, T>, SpanI32_3> for *mut AssertionResult
where
    T: Equal<__wrap_iter<*const i32>>,
    UniqueArray<i32, T>: unique_array::End<T>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const UniqueArray<i32, T>,
        rhs: *const SpanI32_3,
    ) {
        cmp_helper_eq_i32_span::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy> CmpHelperEq<ConstVector<T>, ConstVector<T>> for *mut AssertionResult
where
    *const T: EqualImpl<*const T, __equal_to, __identity>,
    *const ConstVector<T>: PrintTo,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ConstVector<T>,
        rhs: *const ConstVector<T>,
    ) {
        cmp_helper_eq_vector::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<ConstVector<u8>, UniqueArray<u8, *const u8>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ConstVector<u8>,
        rhs: *const UniqueArray<u8, *const u8>,
    ) {
        cmp_helper_eq_u8_vector(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<Vector<i32>, ConstVector<i32>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Vector<i32>,
        rhs: *const ConstVector<i32>,
    ) {
        cmp_helper_eq_i32_vector(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<Vector<i32>, Vector<i32>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Vector<i32>,
        rhs: *const Vector<i32>,
    ) {
        cmp_helper_eq_i32_vector_2(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<AllocationSpace, AllocationSpace> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const AllocationSpace,
        rhs: *const AllocationSpace,
    ) {
        cmp_helper_eq_allocation_space(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<BranchHint, BranchHint> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BranchHint,
        rhs: *const BranchHint,
    ) {
        cmp_helper_eq_branch_hint(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<DwarfOpcodes, DwarfOpcodes> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const DwarfOpcodes,
        rhs: *const DwarfOpcodes,
    ) {
        cmp_helper_eq_dwarf_opcodes(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<ElementsKind, ElementsKind> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ElementsKind,
        rhs: *const ElementsKind,
    ) {
        cmp_helper_eq_elements_kind(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<ExtendedMapKind, ExtendedMapKind> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ExtendedMapKind,
        rhs: *const ExtendedMapKind,
    ) {
        cmp_helper_eq_extended_map_kind(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<FlagValue<u32>, f64> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const FlagValue<u32>,
        rhs: *const f64,
    ) {
        cmp_helper_eq_u32_flag_value(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<FunctionSyntaxKind, FunctionSyntaxKind> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const FunctionSyntaxKind,
        rhs: *const FunctionSyntaxKind,
    ) {
        cmp_helper_eq_function_syntax_kind(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<HeapEntryType, HeapEntryType> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const HeapEntryType,
        rhs: *const HeapEntryType,
    ) {
        cmp_helper_eq_heap_entry_type(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<HeapGraphEdgeType, HeapGraphEdgeType> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const HeapGraphEdgeType,
        rhs: *const HeapGraphEdgeType,
    ) {
        cmp_helper_eq_heap_graph_edge_type(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<InlineCacheState, InlineCacheState> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const InlineCacheState,
        rhs: *const InlineCacheState,
    ) {
        cmp_helper_eq_inline_cache_state(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<LanguageMode, LanguageMode> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const LanguageMode,
        rhs: *const LanguageMode,
    ) {
        cmp_helper_eq_language_mode(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<MachineRepresentation, MachineRepresentation> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MachineRepresentation,
        rhs: *const MachineRepresentation,
    ) {
        cmp_helper_eq_machine_representation(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<MachineType, MachineType> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MachineType,
        rhs: *const MachineType,
    ) {
        cmp_helper_eq_machine_type(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<MemoryReducerId, MemoryReducerId> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MemoryReducerId,
        rhs: *const MemoryReducerId,
    ) {
        cmp_helper_eq_memory_reducer_id(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<ParseRestriction, ParseRestriction> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ParseRestriction,
        rhs: *const ParseRestriction,
    ) {
        cmp_helper_eq_parse_restriction(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<RoundingMode, i32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const RoundingMode,
        rhs: *const i32,
    ) {
        cmp_helper_eq_rounding_mode(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<FunctionId, FunctionId> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const FunctionId,
        rhs: *const FunctionId,
    ) {
        cmp_helper_eq_function_id(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<ScopeInfoFlags, ScopeInfoFlags> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ScopeInfoFlags,
        rhs: *const ScopeInfoFlags,
    ) {
        cmp_helper_eq_scope_info_flags(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<ScopeType, i32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ScopeType,
        rhs: *const i32,
    ) {
        cmp_helper_eq_scope_type_i32(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<ScopeType, ScopeType> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ScopeType,
        rhs: *const ScopeType,
    ) {
        cmp_helper_eq_scope_type_scope_type(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<CompilationKind, CompilationKind> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const CompilationKind,
        rhs: *const CompilationKind,
    ) {
        cmp_helper_eq_compilation_kind(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<SegmentedTableBaseSegmentBase, SegmentedTableBaseSegmentBase> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SegmentedTableBaseSegmentBase,
        rhs: *const SegmentedTableBaseSegmentBase,
    ) {
        cmp_helper_eq_segment_base(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy, U: Copy> CmpHelperEq<Tagged<T>, Tagged<U>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Tagged<T>,
        rhs: *const Tagged<U>,
    ) {
        cmp_helper_eq_tagged_tagged::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<TaggedHeapObject, TaggedHeapObject> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TaggedHeapObject,
        rhs: *const TaggedHeapObject,
    ) {
        cmp_helper_eq_heap_object(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<Tagged<Map>, TaggedMapReadOnly> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Tagged<Map>,
        rhs: *const TaggedMapReadOnly,
    ) {
        cmp_helper_eq_map(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CmpHelperEq<TaggedObject, Tagged<T>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TaggedObject,
        rhs: *const Tagged<T>,
    ) {
        cmp_helper_eq_tagged_object::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<TaggedObject, TaggedObject> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TaggedObject,
        rhs: *const TaggedObject,
    ) {
        cmp_helper_eq_object_object(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<TaggedObject, TaggedSmi> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TaggedObject,
        rhs: *const TaggedSmi,
    ) {
        cmp_helper_eq_object_smi(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<TaggedWeakArrayListReadOnly, TaggedObject> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TaggedWeakArrayListReadOnly,
        rhs: *const TaggedObject,
    ) {
        cmp_helper_eq_weak_array_list(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<TaggedSmi, TaggedSmi> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TaggedSmi,
        rhs: *const TaggedSmi,
    ) {
        cmp_helper_eq_smi_smi(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<TaggedSmi, TaggedNumber> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TaggedSmi,
        rhs: *const TaggedNumber,
    ) {
        cmp_helper_eq_smi_number(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<TaggedMaybeObject, TaggedMaybeObject> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TaggedMaybeObject,
        rhs: *const TaggedMaybeObject,
    ) {
        cmp_helper_eq_maybe_object(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<TryAbortResult, TryAbortResult> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TryAbortResult,
        rhs: *const TryAbortResult,
    ) {
        cmp_helper_eq_try_abort_result(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<VariableAllocationInfo, VariableAllocationInfo> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const VariableAllocationInfo,
        rhs: *const VariableAllocationInfo,
    ) {
        cmp_helper_eq_variable_allocation_info(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<VariableLocation, VariableLocation> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const VariableLocation,
        rhs: *const VariableLocation,
    ) {
        cmp_helper_eq_variable_location(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<VariableMode, VariableMode> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const VariableMode,
        rhs: *const VariableMode,
    ) {
        cmp_helper_eq_variable_mode(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<AddressingMode, AddressingMode> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const AddressingMode,
        rhs: *const AddressingMode,
    ) {
        cmp_helper_eq_addressing_mode(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<ArchOpcode, ArchOpcode> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ArchOpcode,
        rhs: *const ArchOpcode,
    ) {
        cmp_helper_eq_arch_opcode(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<DisplacementMode, DisplacementMode> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const DisplacementMode,
        rhs: *const DisplacementMode,
    ) {
        cmp_helper_eq_displacement_mode(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<FlagsCondition, FlagsCondition> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const FlagsCondition,
        rhs: *const FlagsCondition,
    ) {
        cmp_helper_eq_flags_condition(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<FlagsMode, FlagsMode> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const FlagsMode,
        rhs: *const FlagsMode,
    ) {
        cmp_helper_eq_flags_mode(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<InstructionOperandKind, InstructionOperandKind> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const InstructionOperandKind,
        rhs: *const InstructionOperandKind,
    ) {
        cmp_helper_eq_instruction_operand_kind(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<IrOpcodeValue, u16> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const IrOpcodeValue,
        rhs: *const u16,
    ) {
        cmp_helper_eq_ir_opcode_value_u16(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<IrOpcodeValue, IrOpcodeValue> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const IrOpcodeValue,
        rhs: *const IrOpcodeValue,
    ) {
        cmp_helper_eq_ir_opcode_value_ir_opcode_value(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<LaneSize, LaneSize> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const LaneSize,
        rhs: *const LaneSize,
    ) {
        cmp_helper_eq_lane_size(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<InputsConstIterator, InputsConstIterator> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const InputsConstIterator,
        rhs: *const InputsConstIterator,
    ) {
        cmp_helper_eq_const_iterator(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<UsesConstIterator, UsesConstIterator> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const UsesConstIterator,
        rhs: *const UsesConstIterator,
    ) {
        cmp_helper_eq_const_iterator_2(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<NumberOperationHint, NumberOperationHint> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const NumberOperationHint,
        rhs: *const NumberOperationHint,
    ) {
        cmp_helper_eq_number_operation_hint(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<OperatorProperty, Flags<OperatorProperty, u8>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const OperatorProperty,
        rhs: *const Flags<OperatorProperty, u8>,
    ) {
        cmp_helper_eq_operator_property(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<RecordWriteMode, RecordWriteMode> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const RecordWriteMode,
        rhs: *const RecordWriteMode,
    ) {
        cmp_helper_eq_record_write_mode(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<CanonicalShuffle, CanonicalShuffle> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const CanonicalShuffle,
        rhs: *const CanonicalShuffle,
    ) {
        cmp_helper_eq_canonical_shuffle(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<VectorLength, VectorLength> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const VectorLength,
        rhs: *const VectorLength,
    ) {
        cmp_helper_eq_vector_length(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<WriteBarrierKind, WriteBarrierKind> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const WriteBarrierKind,
        rhs: *const WriteBarrierKind,
    ) {
        cmp_helper_eq_write_barrier_kind(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<BlockIndex, BlockIndex> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BlockIndex,
        rhs: *const BlockIndex,
    ) {
        cmp_helper_eq_block_index(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<ComparisonOpKind, ComparisonOpKind> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ComparisonOpKind,
        rhs: *const ComparisonOpKind,
    ) {
        cmp_helper_eq_comparison_op_kind(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<ConstantOpKind, ConstantOpKind> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ConstantOpKind,
        rhs: *const ConstantOpKind,
    ) {
        cmp_helper_eq_constant_op_kind(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<LoadOpKind, LoadOpKind> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const LoadOpKind,
        rhs: *const LoadOpKind,
    ) {
        cmp_helper_eq_load_op_kind(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<OpIndex, OpIndex> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const OpIndex,
        rhs: *const OpIndex,
    ) {
        cmp_helper_eq_op_index(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<RegisterRepresentation, RegisterRepresentation> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const RegisterRepresentation,
        rhs: *const RegisterRepresentation,
    ) {
        cmp_helper_eq_register_representation(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<SnapshotTableSnapshot<i32>, SnapshotTableSnapshot<i32>> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SnapshotTableSnapshot<i32>,
        rhs: *const SnapshotTableSnapshot<i32>,
    ) {
        cmp_helper_eq_snapshot_table_snapshot(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<SnapshotTableKeyNoKeyData, SnapshotTableKeyNoKeyData> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SnapshotTableKeyNoKeyData,
        rhs: *const SnapshotTableKeyNoKeyData,
    ) {
        cmp_helper_eq_i32_snapshot_table_key(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<Bytecode, Bytecode> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Bytecode,
        rhs: *const Bytecode,
    ) {
        cmp_helper_eq_bytecode(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<KnaMapIteratorI32I32KnaMap, KnaMapConstIteratorI32KnaMap> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const KnaMapIteratorI32I32KnaMap,
        rhs: *const KnaMapConstIteratorI32KnaMap,
    ) {
        cmp_helper_eq_kna_map_iterator(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<LineAndColumn, LineAndColumn> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const LineAndColumn,
        rhs: *const LineAndColumn,
    ) {
        cmp_helper_eq_line_and_column(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<u32, u32> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const u32,
    ) {
        cmp_helper_eq_7(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<CallTarget, CallTarget> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const CallTarget,
        rhs: *const CallTarget,
    ) {
        cmp_helper_eq_call_target(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<CanonicalTypeIndex, CanonicalTypeIndex> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const CanonicalTypeIndex,
        rhs: *const CanonicalTypeIndex,
    ) {
        cmp_helper_eq_canonical_type_index(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<HeapType, HeapType> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const HeapType,
        rhs: *const HeapType,
    ) {
        cmp_helper_eq_heap_type(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<IndependentHeapType, ValueType> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const IndependentHeapType,
        rhs: *const ValueType,
    ) {
        cmp_helper_eq_independent_heap_type(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<IndependentValueType, ValueType> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const IndependentValueType,
        rhs: *const ValueType,
    ) {
        cmp_helper_eq_independent_value_type(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<LiftoffRegList, LiftoffRegList> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const LiftoffRegList,
        rhs: *const LiftoffRegList,
    ) {
        cmp_helper_eq_liftoff_reg_list(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<ValueType, IndependentHeapType> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ValueType,
        rhs: *const IndependentHeapType,
    ) {
        cmp_helper_eq_value_type_independent_heap_type(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<ValueType, ValueType> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ValueType,
        rhs: *const ValueType,
    ) {
        cmp_helper_eq_value_type_value_type(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<WasmDebugSymbolsType, WasmDebugSymbolsType> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const WasmDebugSymbolsType,
        rhs: *const WasmDebugSymbolsType,
    ) {
        cmp_helper_eq_wasm_debug_symbols_type(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
impl CmpHelperEq<CBORTokenTag, CBORTokenTag> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const CBORTokenTag,
        rhs: *const CBORTokenTag,
    ) {
        cmp_helper_eq_cbor_token_tag(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl<T: Copy> CmpHelperEq<Option<T>, Option<T>> for *mut AssertionResult
where
    FunctionPointerPrinter: PrintValue_2<T>,
{
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Option<T>,
        rhs: *const Option<T>,
    ) {
        cmp_helper_eq_fn::<T>(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<ExternKind, ExternKind> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ExternKind,
        rhs: *const ExternKind,
    ) {
        cmp_helper_eq_extern_kind(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<Mutability, Mutability> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Mutability,
        rhs: *const Mutability,
    ) {
        cmp_helper_eq_mutability(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

impl CmpHelperEq<ValKind, ValKind> for *mut AssertionResult {
    #[inline(always)]
    unsafe fn cmp_helper_eq(
        ret: Self,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ValKind,
        rhs: *const ValKind,
    ) {
        cmp_helper_eq_val_kind(ret, lhs_expression, rhs_expression, lhs, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqHelper {
    pub _empty: u8,
}

impl EqHelper {
    /// This templatized version is for the general case.
    #[inline]
    pub unsafe fn compare<T1: Copy, T2: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const T1,
        rhs: *const T2,
    ) where
        *mut AssertionResult: CmpHelperEq<T1, T2>,
    {
        <*mut AssertionResult as CmpHelperEq<T1, T2>>::cmp_helper_eq(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_ptr_mutrtcvoid<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut T,
        rhs: *const *mut rt::c_void,
    ) {
        cmp_helper_eq_mutrtcvoid_ptr::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_2<T1: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const T1,
        rhs: *const T1,
    ) where
        T1: Eq_2,
    {
        cmp_helper_eq::<T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_ptr_void<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut T,
        rhs: *const *mut rt::c_void,
    ) {
        cmp_helper_eq_void_ptr::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_ptr_mutrtcvoid_2<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const T,
        rhs: *const *mut rt::c_void,
    ) {
        cmp_helper_eq_mutrtcvoid_ptr_2::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_derived_g_ced_ptr<T: Copy, U: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut T,
        rhs: *const *mut U,
    ) {
        cmp_helper_eq_g_ced_ptr_derived_g_ced::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_ptr_ptr<T: Copy, U: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut T,
        rhs: *const *const U,
    ) {
        cmp_helper_eq_ptr_ptr_4::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_derived_g_ced_basic_cross_thread_persistent<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BasicCrossThreadPersistent<DerivedGCed, T>,
        rhs: *const BasicCrossThreadPersistent<GCed, T>,
    ) {
        cmp_helper_eq_g_ced_basic_cross_thread_persistent_derived_g_ced::<T>(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compare_sentinel_pointer<T2: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SentinelPointer,
        rhs: *const T2,
    ) where
        T2: ToGCedPtr<GCed>,
        *const T2: PrintTo,
    {
        cmp_helper_eq_sentinel_pointer::<T2>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_optional<T1: Copy, T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const T1,
        rhs: *const optional<T>,
    ) where
        *const T1: Eq_3<T>,
        basic_ostream: Shl<T1> + Shl<T>,
    {
        cmp_helper_eq_optional_2::<T1, T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_optional_2<T2: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const optional<T2>,
        rhs: *const T2,
    ) where
        *const optional<T2>: crate::lib::optional::Eq_2<T2>,
    {
        cmp_helper_eq_optional::<T2>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_ptr_reverse_iterator<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const reverse_iterator<*mut T>,
        rhs: *const reverse_iterator<*mut T>,
    ) {
        cmp_helper_eq_ptr_reverse_iterator::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_set<T: Copy, U: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
        rhs: *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
    ) where
        set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: Begin<
                *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
                __tree_const_iterator<T, *mut U>,
            > + End<
                *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
                __tree_const_iterator<T, *mut U>,
            >,
        __equal_to: Invoke<T, T, bool, *mut __equal_to, *const T, *const T, 0, 0, 0, 0, 0, 0>,
        U: GetValue<T>,
        *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: PrintTo,
    {
        cmp_helper_eq_set::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_vector<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const vector<T, allocator<T>>,
        rhs: *const vector<T, allocator<T>>,
    ) where
        __equal_to: Invoke<T, T, bool, *mut __equal_to, *const T, *const T, 0, 0, 0, 0, 0, 0>,
        *const vector<T, allocator<T>>: PrintTo,
    {
        cmp_helper_eq_vector_2::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_3<T1: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const T1,
        rhs: *const T1,
    ) where
        *const T1: unique_array::Eq<i32>,
    {
        cmp_helper_eq_2::<T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_strong_alias<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const StrongAlias<T, u32>,
        rhs: *const StrongAlias<T, u32>,
    ) {
        cmp_helper_eq_strong_alias::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_4<T1: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const T1,
        rhs: *const T1,
    ) {
        cmp_helper_eq_3::<T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_5<T1: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const T1,
        rhs: *const T1,
    ) where
        T1: external_reference::Eq,
        *const T1: PrintTo,
    {
        cmp_helper_eq_4::<T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_6<T1: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const T1,
        rhs: *const T1,
    ) where
        *const T1: external_reference::Eq + PrintTo,
    {
        cmp_helper_eq_5::<T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_7<T1: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const T1,
        rhs: *const T1,
    ) where
        T1: external_reference::Eq + PrintTo,
    {
        cmp_helper_eq_6::<T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_void_ptr<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const *mut T,
    ) {
        cmp_helper_eq_ptr_void::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_mutrtcvoid_const<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: *const T,
    ) {
        // We already know that 'lhs' is a null pointer.
        cmp_helper_eq_ptr_ptr_2::<T>(ret, lhs_expression, rhs_expression, &std::ptr::null::<T>(), &raw const rhs);
    }

    #[inline]
    pub unsafe fn compare_mutrtcvoid<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: *mut T,
    ) {
        // We already know that 'lhs' is a null pointer.
        cmp_helper_eq_ptr_ptr::<T>(ret, lhs_expression, rhs_expression, &std::ptr::null_mut::<T>(), &raw const rhs);
    }

    #[inline]
    pub unsafe fn compare_u32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const u32,
    ) {
        cmp_helper_eq_u32_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn compare_void_void_3(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const *mut rt::c_void,
    ) {
        cmp_helper_eq_void_void(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    /// With this overloaded version, we allow anonymous enums to be used
    /// in {ASSERT|EXPECT}_EQ when compiled with gcc 4, as anonymous enums can be
    /// implicitly cast to intmax_t.
    ///
    /// Even though its body looks the same as the above version, we
    /// cannot merge the two, as it will make anonymous enums unhappy.
    #[inline]
    pub unsafe fn compare_isize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: isize,
        rhs: isize,
    ) {
        cmp_helper_eq_isize_isize(ret, lhs_expression, rhs_expression, &raw const lhs, &raw const rhs);
    }
}

/// Separate the error generating code from the code path to reduce the stack
/// frame size of CmpHelperOP. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_OP in a tight loop.
pub unsafe fn cmp_helper_op_failure_2<T1: Copy, T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const T1,
    val2: *const T1,
    op: *const i8,
) where
    T: Format<T1, ()>,
{
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                            format_for_comparison_failure_message::<T1, *const T1, T, ()>(t_2.p(), *val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message::<T1, *const T1, T, ()>(t_3.p(), *val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_ptr_mutrtcvoid<T1: Copy, T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const T1,
    val2: *const *mut rt::c_void,
    op: *const i8,
) where
    PointerPrinter: PrintValue<T1, T>,
{
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                                *const T1,
                                *const *mut rt::c_void,
                                FormatForComparison,
                                T,
                            >(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_mutrtcvoid::<T1>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_ptr_ptr<T1: Copy, T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const T1,
    val2: *const T1,
    op: *const i8,
) where
    PointerPrinter: PrintValue<T1, T>,
{
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                            format_for_comparison_failure_message::<*const T1, *const T1, FormatForComparison, T>(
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
                    format_for_comparison_failure_message::<*const T1, *const T1, FormatForComparison, T>(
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

pub unsafe fn cmp_helper_op_failure_3<T1: Copy, T2: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const T1,
    val2: *const T2,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                            format_for_comparison_failure_message_2::<T1, T2>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_2::<T2, T1>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure<T1: Copy, T2: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const T1,
    val2: *const T2,
    op: *const i8,
) where
    basic_ostream: Shl<T1> + Shl<T2>,
{
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                            format_for_comparison_failure_message_6::<T1, T2>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_6::<T2, T1>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_mutrtcvoid_ptr<T2: Copy, T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const T2,
    op: *const i8,
) where
    PointerPrinter: PrintValue<T2, T>,
{
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                            format_for_comparison_failure_message_mutrtcvoid::<T2>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message::<*const T2, *const *mut rt::c_void, FormatForComparison, T>(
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

pub unsafe fn cmp_helper_op_failure_mutrtcvoid_unique_ptr<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const unique_ptr<T, destroyer>,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                            format_for_comparison_failure_message_mutrtcvoid::<unique_ptr<T, destroyer>>(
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
                    format_for_comparison_failure_message_7::<unique_ptr<T, destroyer>, *mut rt::c_void, T, destroyer>(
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

pub unsafe fn cmp_helper_op_failure_unique_ptr<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const unique_ptr<T, U>,
    val2: *const *mut rt::c_void,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                            format_for_comparison_failure_message_7::<unique_ptr<T, U>, *mut rt::c_void, T, U>(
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
                    format_for_comparison_failure_message_mutrtcvoid::<unique_ptr<T, U>>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_4<T1: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const T1,
    val2: *const T1,
    op: *const i8,
) where
    basic_ostream: Shl<T1>,
    *const T1: PrintTo,
{
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                            format_for_comparison_failure_message_6::<T1, T1>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_5::<T1, *const T1, UniversalPrinter>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_5<T1: Copy, T2: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const T1,
    val2: *const T2,
    op: *const i8,
) where
    T1: PrintTo,
    T2: PrintTo,
{
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                            format_for_comparison_failure_message_3::<T1, T2, UniversalPrinter>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message_3::<T2, T1, UniversalPrinter>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn cmp_helper_op_failure_6<T1: Copy, T2: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const T1,
    val2: *const T2,
    op: *const i8,
) where
    *const T1: PrintTo,
    *const T2: PrintTo,
{
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                            format_for_comparison_failure_message_5::<T1, *const T2, UniversalPrinter>(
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
                    format_for_comparison_failure_message_5::<T2, *const T1, UniversalPrinter>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_op_failure_slices<const N: usize>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Slices<WordType<N>>,
    val2: *const WordType<N>,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                            format_for_comparison_failure_message_8::<Slices<WordType<N>>, WordType<N>, WordType<N>>(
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
                    format_for_comparison_failure_message_5::<WordType<N>, *const Slices<WordType<N>>, UniversalPrinter>(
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

pub unsafe fn cmp_helper_op_failure_void<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut T,
    op: *const i8,
) {
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 5]>(
                    AssertionResult::shl::<basic_string<i8>>(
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
                            format_for_comparison_failure_message_void_2::<*mut T>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    rt::literal(b" vs \0"),
                ),
                {
                    format_for_comparison_failure_message::<
                        *const *mut T,
                        *const *mut rt::c_void,
                        FormatForComparison,
                        T,
                    >(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

/// Implements the helper function for {ASSERT|EXPECT}_NE
pub unsafe fn cmp_helper_ne_ptr_mutrtcvoid<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const T,
    val2: *const *mut rt::c_void,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val1).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptr_mutrtcvoid::<*const T, T>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_ptr<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut T,
    val2: *const *mut T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptr_ptr::<*mut T, T>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_some_object(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut SomeObject,
    val2: *const *mut SomeObject,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptr_ptr::<*mut SomeObject, SomeObject>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const i32,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 as isize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure::<isize, i32>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_ptr___wrap_iter<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const __wrap_iter<T>,
    val2: *const __wrap_iter<T>,
) where
    __wrap_iter<T>: unique_array::Eq<T>,
{
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !<__wrap_iter<T> as unique_array::Eq<T>>::eq(*val1, *val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<__wrap_iter<T>, __wrap_iter<T>>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_3<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_mutrtcvoid_ptr::<*mut T, T>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *const T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_mutrtcvoid_ptr::<*const T, T>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_mutrtcvoid<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_mutrtcvoid_ptr::<*mut T, T>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_unique_ptr<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const unique_ptr<T, destroyer>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_unique_ptr::<T, destroyer>(*val2, std::ptr::null_mut::<rt::c_void>()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_mutrtcvoid_unique_ptr::<T>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_4<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_mutrtcvoid_ptr::<*mut T, T>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_mutrtcvoid_2<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const unique_ptr<T, destroyer>,
    val2: *const *mut rt::c_void,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !eq_unique_ptr::<T, destroyer>(*val1, std::ptr::null_mut::<rt::c_void>()) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_unique_ptr::<T, destroyer>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_ne_traced_reference<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TracedReference<T>,
    val2: *const TracedReference<U>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if ne((*val1).base.base, val2 as *const TracedReferenceBase) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<TracedReference<T>, TracedReference<U>>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_2<T1: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const T1,
    val2: *const T1,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !IteratorBase::eq(val1 as *const IteratorBase, val2 as *const IteratorBase) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<T1, T1>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_ptr_ptr<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut T,
    val2: *const *mut T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptr_ptr::<*mut T, T>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_tagged<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Tagged<T>,
    val2: *const Tagged<T>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).base.base.ne((*val2).base.base) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_5::<Tagged<T>, Tagged<T>>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_ptr_mutrtcvoid_2<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut T,
    val2: *const *mut rt::c_void,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val1).is_null() {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptr_mutrtcvoid::<*mut T, T>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_const_iterator<T: Copy, const N: usize, U: Copy, const M: usize>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const KnaMapConstIterator<i32, T, N, U, M>,
    val2: *const KnaMapConstIterator<i32, T, N, U, M>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if KnaMapConstIterator::<i32, T, N, U, M>::ne(val1, val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_3::<KnaMapConstIterator<i32, T, N, U, M>, KnaMapConstIterator<i32, T, N, U, M>>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn cmp_helper_ne_void<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 as *mut rt::c_void {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_void::<T>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_LE
#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_le_float_type<const N: usize>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const FloatType<N>,
    val2: *const Type,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if le(val1 as *const Type, val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_6::<FloatType<N>, Type>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_le_slices<const N: usize>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Slices<WordType<N>>,
    val2: *const WordType<N>,
) where
    WordType<N>: IsSubtypeOf,
{
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if le_slices::<N>(val1, val2) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_slices::<N>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn cmp_helper_le<const N: usize>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const WordType<N>,
    val2: *const WordType<N>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if le(val1 as *const Type, val2 as *const Type) {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_6::<WordType<N>, WordType<N>>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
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
    lhs_value: f64,
    rhs_value: f64,
) {
    let lhs = FloatingPoint::<f64, usize>::new(lhs_value);
    let rhs = FloatingPoint::<f64, usize>::new(rhs_value);
    if lhs.almost_equals(&raw const rhs) {
        assertion_success(ret);
        return;
    }
    rt::object!(lhs_ss = basic_stringstream::construct());
    ios_base::precision_with_prec(rt::virtual_base::<basic_stringstream, ios_base>(lhs_ss, -3), (15i32 + 2) as isize);
    basic_ostream::shl_f64(
        (lhs_ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        lhs_value,
    );
    rt::object!(rhs_ss = basic_stringstream::construct());
    ios_base::precision_with_prec(rt::virtual_base::<basic_stringstream, ios_base>(rhs_ss, -3), (15i32 + 2) as isize);
    basic_ostream::shl_f64(
        (rhs_ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        rhs_value,
    );
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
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

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
/// A class that enables one to stream messages to assertion macros
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertHelper {
    pub data: *mut AssertHelperData,
}

/// We put our data in a struct so that the size of the AssertHelper class can
/// be as small as possible.  This is important because gcc is incapable of
/// re-using stack space even for temporary variables, so every EXPECT_EQ
/// reserves stack space for another AssertHelper.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertHelperData {
    pub type_: TestPartResultType,
    pub file: basic_string_view<i8, CharTraitsI8>,
    pub line: i32,
    pub message: basic_string<i8>,
}

impl AssertHelperData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        t: TestPartResultType,
        srcfile: basic_string_view<i8, CharTraitsI8>,
        line_num: i32,
        msg: basic_string_view<i8, CharTraitsI8>,
    ) {
        (*this).type_ = t;
        (*this).file = srcfile;
        (*this).line = line_num;
        <basic_string<i8>>::construct_with_t(&raw mut (*this).message, msg, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).message); }
}

impl rt::Destroy for AssertHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertHelper) { AssertHelper::destroy(this) }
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
pub struct WithParamInterface_2<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

pub type WithParamInterfaceBool = WithParamInterface_2<tuple_2<bool, bool>>;

#[cfg(feature = "unittests")]
pub type WithParamInterfaceI32 = WithParamInterface_2<tuple_2<i32, TestCaseData>>;

pub type WithParamInterfaceMachineRepresentation = WithParamInterface_2<tuple_2<MachineRepresentation, MachineType>>;

#[cfg(feature = "unittests")]
pub type WithParamInterfaceParameterType = WithParamInterface_2<tuple_2<ParameterType, i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithParamInterface<T> {
    pub destroy: unsafe fn(*mut WithParamInterface_2<T>),
    pub delete: unsafe fn(*mut WithParamInterface_2<T>),
    pub _of: std::marker::PhantomData<T>,
}

pub type WithParamInterfaceVtableBool = WithParamInterface<tuple_2<bool, bool>>;

#[cfg(feature = "unittests")]
pub type WithParamInterfaceVtableI32 = WithParamInterface<tuple_2<i32, TestCaseData>>;

pub type WithParamInterfaceVtableMachineRepresentation =
    WithParamInterface<tuple_2<MachineRepresentation, MachineType>>;

#[cfg(feature = "unittests")]
pub type WithParamInterfaceVtableParameterType = WithParamInterface<tuple_2<ParameterType, i32>>;

pub trait GetParam<T>: Sized {
    unsafe fn get_param() -> *const tuple_2<MachineRepresentation, T>;
}

#[cfg(feature = "unittests")]
impl GetParam<tuple_2<MachineRepresentation, WriteBarrierKind>>
    for WithParamInterface_2<TupleMachineRepresentationTuple>
{
    #[inline(always)]
    unsafe fn get_param() -> *const TupleMachineRepresentationTuple {
        WithParamInterface_2::<TupleMachineRepresentationTuple>::get_param()
    }
}

#[cfg(feature = "unittests")]
impl GetParam<MachineType> for WithParamInterfaceMachineRepresentation {
    #[inline(always)]
    unsafe fn get_param() -> *const tuple_2<MachineRepresentation, MachineType> {
        WithParamInterfaceMachineRepresentation::get_param()
    }
}

// Most value-parameterized classes can ignore the existence of
// WithParamInterface, and can just inherit from ::testing::TestWithParam.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithParam<T> {
    pub base_test: Test,
    pub base_with_param_interface: WithParamInterface_2<T>,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithParam_2<T> {
    pub destroy: unsafe fn(*mut TestWithParam<T>),
    pub delete: unsafe fn(*mut TestWithParam<T>),
    pub set_up: unsafe fn(*mut TestWithParam<T>),
    pub tear_down: unsafe fn(*mut TestWithParam<T>),
    pub test_body: unsafe fn(*mut TestWithParam<T>),
    pub setup: unsafe fn(*mut TestWithParam<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
macro_rules! expect_true {
    ($condition:expr) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".as_ptr(), __size: 61, _of: std::marker::PhantomData }, 698, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"persistent1 == persistent2".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
    ($t:ident, $condition:expr) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::new_2::<crate::test_::unittests::heap::cppgc::heap_unittest::Cloner>($condition), expected_result: true });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(), __size: 48, _of: std::marker::PhantomData }, 391, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"cloner.Get()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
    ($t:ident, $t_2:ident, $a:ident, $condition:expr) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!($t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let $a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), __size: 50, _of: std::marker::PhantomData }, 499, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message($t_2.p(), &raw const gtest_are_.assertion_result, c"v.empty()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                $t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), $a);
                }
            }
        }
    };
    ($condition:expr, $text:literal, $text_2:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: $text.as_ptr(), __size: 50, _of: std::marker::PhantomData }, 57, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, $text_2.as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_true;

macro_rules! expect_true_2 {
    ($condition:expr) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".as_ptr(), __size: 61, _of: std::marker::PhantomData }, 701, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"persistent1 == persistent2".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
    ($t:ident, $t_2:ident, $a:ident, $condition:expr) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!($t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let $a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), __size: 50, _of: std::marker::PhantomData }, 548, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message($t_2.p(), &raw const gtest_are_.assertion_result, c"v.empty()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                $t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), $a);
                }
            }
        }
    };
    ($condition:expr, $text:literal, $text_2:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: $text.as_ptr(), __size: 51, _of: std::marker::PhantomData }, 264, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, $text_2.as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
}
pub(crate) use expect_true_2;

macro_rules! expect_true_3 {
    ($condition:expr) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".as_ptr(), __size: 61, _of: std::marker::PhantomData }, 709, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"persistent1 != persistent2".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
    ($t:ident, $condition:expr, $text:literal, $text_2:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: $text.as_ptr(), __size: 69, _of: std::marker::PhantomData }, 356, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, $text_2.as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
    ($condition:expr, $text:literal, $text_2:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: $text.as_ptr(), __size: 56, _of: std::marker::PhantomData }, 17, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, $text_2.as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
}
pub(crate) use expect_true_3;

macro_rules! expect_true_4 {
    ($condition:expr) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: c"../../test/unittests/compiler/typer-unittest.cc".as_ptr(), __size: 47, _of: std::marker::PhantomData }, 235, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"result_type.Is(expected_type)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
    ($t:ident, $condition:expr, $text:literal, $text_2:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: true });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: $text.as_ptr(), __size: 69, _of: std::marker::PhantomData }, 357, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, $text_2.as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
}
pub(crate) use expect_true_4;

#[cfg(feature = "unittests")]
macro_rules! expect_false {
    ($condition:expr) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: false });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".as_ptr(), __size: 61, _of: std::marker::PhantomData }, 699, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"persistent1 != persistent2".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
    ($t:ident, $condition:expr) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::new_2::<crate::test_::unittests::heap::cppgc::heap_unittest::Cloner>($condition), expected_result: false });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(), __size: 48, _of: std::marker::PhantomData }, 393, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"cloner.Get()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_false;

macro_rules! expect_false_2 {
    ($condition:expr) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: false });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".as_ptr(), __size: 61, _of: std::marker::PhantomData }, 702, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"persistent1 != persistent2".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
}
pub(crate) use expect_false_2;

macro_rules! expect_false_3 {
    ($condition:expr) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: false });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".as_ptr(), __size: 61, _of: std::marker::PhantomData }, 710, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"persistent1 == persistent2".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
}
pub(crate) use expect_false_3;

macro_rules! expect_false_4 {
    ($condition:expr) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($condition), expected_result: false });
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                    rt::temp!(t_3, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(t_3.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, crate::lib::string_view::basic_string_view::<i8, crate::lib::string::CharTraitsI8> { __data: c"../../test/unittests/wasm/decoder-unittest.cc".as_ptr(), __size: 45, _of: std::marker::PhantomData }, 712, <crate::lib::string::basic_string<i8>>::to_string_view({
                                crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"decoder.ok()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_2.live()
                    }));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    };
}
pub(crate) use expect_false_4;

macro_rules! expect_eq {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize>(&raw mut gtest_ar, $text.as_ptr(), $text_2.as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.as_ptr(), 39, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<bool, bool>(&raw mut gtest_ar, c"expected".as_ptr(), c"Is<To>(value)".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/objects/casting-unittest.cc".as_ptr(), 30, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"1u".as_ptr(), $text.as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.as_ptr(), 301, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($t:ident, $val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"h(v1)".as_ptr(), c"h(v2)".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 191, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($gtest_ar:ident, $_gtest_ar:ident, $t:ident, $t_2:ident, $a:ident, $val1:expr, $val2:expr) => {
        {
            let mut $gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<*mut i32, *mut i32>(&raw mut $gtest_ar, c"v.begin()".as_ptr(), c"v.end()".as_ptr(), $val1, $val2);
            let $_gtest_ar = rt::guard(&raw mut $gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const $gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!($t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let $a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct($t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 500, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const $gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign($t_2.live(), $a);
                }
            }
        }
    };
    ($t:ident, $val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<i32, i32>(&raw mut gtest_ar, $text.as_ptr(), $text_2.as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.as_ptr(), 60, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
}
pub(crate) use expect_eq;

macro_rules! expect_eq_2 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize>(&raw mut gtest_ar, $text.as_ptr(), $text_2.as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.as_ptr(), 35, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<bool, bool>(&raw mut gtest_ar, c"expected".as_ptr(), c"CastTraitsImpl<To>::AllowFrom(value)".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/objects/casting-unittest.cc".as_ptr(), 31, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"0u".as_ptr(), $text.as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.as_ptr(), 529, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($t:ident, $val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"h(v1)".as_ptr(), c"h(v2)".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 77, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($gtest_ar:ident, $_gtest_ar:ident, $t:ident, $t_2:ident, $a:ident, $val1:expr, $val2:expr) => {
        {
            let mut $gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<*mut i32, *mut i32>(&raw mut $gtest_ar, c"v.begin()".as_ptr(), c"v.end()".as_ptr(), $val1, $val2);
            let $_gtest_ar = rt::guard(&raw mut $gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const $gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!($t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let $a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct($t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 549, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const $gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign($t_2.live(), $a);
                }
            }
        }
    };
    ($t:ident, $val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<i32, i32>(&raw mut gtest_ar, $text.as_ptr(), $text_2.as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.as_ptr(), 63, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
}
pub(crate) use expect_eq_2;

#[cfg(feature = "unittests")]
macro_rules! expect_eq_3 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize>(&raw mut gtest_ar, $text.as_ptr(), $text_2.as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.as_ptr(), 36, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<*mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>(&raw mut gtest_ar, c"m.Get()".as_ptr(), c"p.Get()".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".as_ptr(), 299, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($val1:expr, $v:expr, $i:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"i + 1".as_ptr(), c"v[i]".as_ptr(), $val1, <crate::src::base::small_vector::SmallVector<i32, 10>>::index($v, $i as usize));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 651, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"0u".as_ptr(), $text.as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.as_ptr(), 324, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($gtest_ar:ident, $_gtest_ar:ident, $t:ident, $t_2:ident, $a:ident, $val1:expr, $v:expr) => {
        {
            let mut $gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<i32, i32>(&raw mut $gtest_ar, c"1000 + iadded - 1".as_ptr(), c"v.back()".as_ptr(), $val1, <crate::src::base::small_vector::SmallVector<i32, 10>>::back($v));
            let $_gtest_ar = rt::guard(&raw mut $gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const $gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!($t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let $a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct($t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 483, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const $gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign($t_2.live(), $a);
                }
            }
        }
    };
    ($a:ident, $val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<i32, i32>(&raw mut gtest_ar, $text.as_ptr(), $text_2.as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let $a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.as_ptr(), 132, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), $a);
                }
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_eq_3;

#[cfg(feature = "unittests")]
macro_rules! expect_eq_4 {
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize>(&raw mut gtest_ar, $text.as_ptr(), $text_2.as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.as_ptr(), 37, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<*mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>(&raw mut gtest_ar, c"m.Get()".as_ptr(), c"p.Get()".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".as_ptr(), 525, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($val1:expr, $v:expr, $i:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"1000 + i - ipos".as_ptr(), c"v[i]".as_ptr(), $val1, <crate::src::base::small_vector::SmallVector<i32, 10>>::index($v, $i as usize));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 652, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($val1:expr, $val2:expr, $text:literal, $text_2:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"0u".as_ptr(), $text.as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.as_ptr(), 121, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($gtest_ar:ident, $_gtest_ar:ident, $t:ident, $t_2:ident, $a:ident, $val1:expr, $v:expr) => {
        {
            let mut $gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<i32, i32>(&raw mut $gtest_ar, c"1000 + iadded - 2".as_ptr(), c"v.back()".as_ptr(), $val1, <crate::src::base::small_vector::SmallVector<i32, 10>>::back($v));
            let $_gtest_ar = rt::guard(&raw mut $gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const $gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!($t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let $a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct($t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 487, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const $gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign($t_2.live(), $a);
                }
            }
        }
    };
    ($a:ident, $val1:expr, $val2:expr, $text:literal, $text_2:literal, $text_3:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<i32, i32>(&raw mut gtest_ar, $text.as_ptr(), $text_2.as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let $a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_3.as_ptr(), 185, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), $a);
                }
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_eq_4;

#[cfg(feature = "unittests")]
macro_rules! expect_ne {
    ($val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_3::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>(&raw mut gtest_ar, c"nullptr".as_ptr(), c"p.Get()".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".as_ptr(), 554, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_ne;

#[cfg(feature = "unittests")]
macro_rules! expect_ne_2 {
    ($val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_3::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>(&raw mut gtest_ar, c"nullptr".as_ptr(), c"p.Get()".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".as_ptr(), 574, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_ne_2;

#[cfg(feature = "unittests")]
macro_rules! expect_le {
    ($val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize(&raw mut gtest_ar, c"vs.size() / 4u".as_ptr(), c"hs.size()".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 113, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($gtest_ar:ident, $_gtest_ar:ident, $t:ident, $t_2:ident, $a:ident, $val1:expr, $val2:expr) => {
        {
            let mut $gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize(&raw mut $gtest_ar, c"size + i + 1".as_ptr(), c"v.capacity()".as_ptr(), $val1, $val2);
            let $_gtest_ar = rt::guard(&raw mut $gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const $gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!($t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let $a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct($t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 478, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const $gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign($t_2.live(), $a);
                }
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_le;

#[cfg(feature = "unittests")]
macro_rules! expect_le_2 {
    ($val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize(&raw mut gtest_ar, c"size + added".as_ptr(), c"v.capacity()".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 650, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($gtest_ar:ident, $_gtest_ar:ident, $t:ident, $t_2:ident, $a:ident, $val1:expr, $val2:expr) => {
        {
            let mut $gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize(&raw mut $gtest_ar, c"size + added - 1".as_ptr(), c"v.capacity()".as_ptr(), $val1, $val2);
            let $_gtest_ar = rt::guard(&raw mut $gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const $gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!($t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let $a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct($t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 486, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const $gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign($t_2.live(), $a);
                }
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_le_2;

#[cfg(feature = "unittests")]
macro_rules! expect_le_3 {
    ($val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize(&raw mut gtest_ar, c"size + added".as_ptr(), c"v.capacity()".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 693, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($gtest_ar:ident, $_gtest_ar:ident, $t:ident, $t_2:ident, $a:ident, $val1:expr, $val2:expr) => {
        {
            let mut $gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize(&raw mut $gtest_ar, c"size".as_ptr(), c"v.capacity()".as_ptr(), $val1, $val2);
            let $_gtest_ar = rt::guard(&raw mut $gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const $gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!($t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let $a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct($t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 492, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const $gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign($t_2.live(), $a);
                }
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_le_3;

#[cfg(feature = "unittests")]
macro_rules! expect_le_4 {
    ($val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize(&raw mut gtest_ar, c"size + added".as_ptr(), c"v.capacity()".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 608, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
    ($gtest_ar:ident, $_gtest_ar:ident, $t:ident, $t_2:ident, $a:ident, $val1:expr, $val2:expr) => {
        {
            let mut $gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize(&raw mut $gtest_ar, c"size".as_ptr(), c"v.capacity()".as_ptr(), $val1, $val2);
            let $_gtest_ar = rt::guard(&raw mut $gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const $gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!($t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let $a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct($t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(), 498, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const $gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign($t_2.live(), $a);
                }
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_le_4;

macro_rules! assert_eq {
    ($val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<bool, bool>(&raw mut gtest_ar, c"expected".as_ptr(), c"TryCast<To>(value, &result)".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, c"../../test/unittests/objects/casting-unittest.cc".as_ptr(), 33, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    };
}
pub(crate) use assert_eq;

macro_rules! assert_eq_2 {
    ($val1:expr, $val2:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<bool, bool>(&raw mut gtest_ar, c"op.template Is<Head>()".as_ptr(), c"(std::is_same_v<Expected, Head>)".as_ptr(), $val1, $val2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(), 63, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    };
}
pub(crate) use assert_eq_2;

/// Causes a trace (including the given source file path and line number,
/// and the given message) to be included in every test failure message generated
/// by code in the scope of the lifetime of an instance of this class. The effect
/// is undone with the destruction of the instance.
///
/// The message argument can be anything streamable to std::ostream.
///
/// Example:
///   testing::ScopedTrace trace("file.cc", 123, "message");
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedTrace {
    pub _empty: u8,
}

impl ScopedTrace {
    /// Optimize for some known types.
    #[inline]
    pub unsafe fn construct_str(this: *mut Self, file: *const i8, line: i32, message: *const i8) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                if !message.is_null() { message } else { c"(null)".as_ptr() },
                rt::zeroed!(allocator<i8>),
            );
            Self::push_trace(this, file, line, t.live());
        }
    }

    #[inline]
    pub unsafe fn construct_string(this: *mut Self, file: *const i8, line: i32, message: *const basic_string<i8>) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_copy(t.p(), message);
            Self::push_trace(this, file, line, t.live());
        }
    }
}

impl rt::Destroy for ScopedTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedTrace) { ScopedTrace::destroy(this) }
}

pub trait RegisterTest<T, Factory>: Sized {
    unsafe fn register_test(
        test_suite_name: *const i8,
        test_name: *const i8,
        type_param: *const i8,
        value_param: *const i8,
        file: *const i8,
        line: i32,
        factory: *mut Factory,
    ) -> *mut TestInfo;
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
///
pub unsafe fn register_test<Factory: Copy>(
    test_suite_name: *const i8,
    test_name: *const i8,
    type_param: *const i8,
    value_param: *const i8,
    file: *const i8,
    line: i32,
    factory: *mut Factory,
) -> *mut TestInfo
where
    Factory: rt::Destroy + ConstructMove,
    FactoryImpl<Factory>: Construct<Factory>,
{
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    rt::temp!(t_2, CodeLocation);
    rt::temp!(t_4, Factory);
    <basic_string<i8>>::construct_with_s(t.p(), test_suite_name, rt::zeroed!(allocator<i8>));
    make_and_register_test_info(
        t.live(),
        test_name,
        type_param,
        value_param,
        {
            CodeLocation::construct(
                t_2.p(),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), file, rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                line,
            );
            t_2.live()
        },
        get_type_id_failure_test(),
        SuiteApiResolver::<FailureTest>::get_set_up_case_or_suite(file, line),
        SuiteApiResolver::<FailureTest>::get_tear_down_case_or_suite(file, line),
        {
            let p = rt::operator_new(size_of::<FactoryImpl<Factory>>()) as *mut FactoryImpl<Factory>;
            <Factory as ConstructMove>::construct_move(t_4.p(), factory);
            <FactoryImpl<Factory> as Construct<Factory>>::construct(p, t_4.live());
            p
        } as *mut TestFactoryBase,
    )
}

#[cfg(feature = "unittests")]
impl RegisterTest<Test, RegisterFuzzTestAsGTestClosure<Test>> for *const i8 {
    #[inline(always)]
    unsafe fn register_test(
        test_suite_name: Self,
        test_name: Self,
        type_param: Self,
        value_param: Self,
        file: Self,
        line: i32,
        factory: *mut RegisterFuzzTestAsGTestClosure<Test>,
    ) -> *mut TestInfo {
        gtest::register_test(test_suite_name, test_name, type_param, value_param, file, line, factory)
    }
}

#[cfg(feature = "unittests")]
impl RegisterTest<GTestTestAdaptor, RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>> for *const i8 {
    #[inline(always)]
    unsafe fn register_test(
        test_suite_name: Self,
        test_name: Self,
        type_param: Self,
        value_param: Self,
        file: Self,
        line: i32,
        factory: *mut RegisterFuzzTestAsGTestClosure<GTestTestAdaptor>,
    ) -> *mut TestInfo {
        register_test_2(test_suite_name, test_name, type_param, value_param, file, line, factory)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryImpl<Factory> {
    pub base: TestFactoryBase,
    pub factory: Factory,
}

impl FactoryImpl<InsertSyntheticTestCaseClosure> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr =
            &raw const FACTORY_IMPL_INSERT_SYNTHETIC_TEST_CASE_CLOSURE_VTABLE.0.0.slots as *const rt::Table;
        InsertSyntheticTestCaseClosure::destroy(&raw mut (*this).factory);
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, f: *mut InsertSyntheticTestCaseClosure) {
        *(this as *mut TestFactoryBase) = TestFactoryBase::new();
        (*this).base.vptr =
            &raw const FACTORY_IMPL_INSERT_SYNTHETIC_TEST_CASE_CLOSURE_VTABLE.0.0.slots as *const rt::Table;
        InsertSyntheticTestCaseClosure::construct_move(&raw mut (*this).factory, f);
    }

    #[inline]
    pub unsafe fn create_test(this: *mut Self) -> *mut Test {
        InsertSyntheticTestCaseClosure::call(&raw const (*this).factory) as *mut Test
    }
}

impl FactoryImpl<CheckForInstantiationsClosure> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr =
            &raw const FACTORY_IMPL_CHECK_FOR_INSTANTIATIONS_CLOSURE_VTABLE.0.0.slots as *const rt::Table;
        CheckForInstantiationsClosure::destroy(&raw mut (*this).factory);
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, f: *mut CheckForInstantiationsClosure) {
        *(this as *mut TestFactoryBase) = TestFactoryBase::new();
        (*this).base.vptr =
            &raw const FACTORY_IMPL_CHECK_FOR_INSTANTIATIONS_CLOSURE_VTABLE.0.0.slots as *const rt::Table;
        CheckForInstantiationsClosure::construct_move(&raw mut (*this).factory, f);
    }

    #[inline]
    pub unsafe fn create_test(this: *mut Self) -> *mut Test {
        CheckForInstantiationsClosure::call(&raw const (*this).factory) as *mut Test
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryImplVtable<Factory> {
    pub destroy: unsafe fn(*mut FactoryImpl<Factory>),
    pub delete: unsafe fn(*mut FactoryImpl<Factory>),
    pub create_test: unsafe fn(*mut FactoryImpl<Factory>) -> *mut Test,
}

pub static FACTORY_IMPL_INSERT_SYNTHETIC_TEST_CASE_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<FactoryImplVtable<InsertSyntheticTestCaseClosure>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FactoryImplVtable::<InsertSyntheticTestCaseClosure> {
        destroy: FactoryImpl::<InsertSyntheticTestCaseClosure>::destroy,
        delete: |p0| unsafe {
            FactoryImpl::<InsertSyntheticTestCaseClosure>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: FactoryImpl::<InsertSyntheticTestCaseClosure>::create_test,
    },
},));

pub static FACTORY_IMPL_CHECK_FOR_INSTANTIATIONS_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<FactoryImplVtable<CheckForInstantiationsClosure>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FactoryImplVtable::<CheckForInstantiationsClosure> {
        destroy: FactoryImpl::<CheckForInstantiationsClosure>::destroy,
        delete: |p0| unsafe {
            FactoryImpl::<CheckForInstantiationsClosure>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: FactoryImpl::<CheckForInstantiationsClosure>::create_test,
    },
},));

pub trait Construct<Factory>: Sized {
    unsafe fn construct(this: *mut Self, f: *mut Factory);
}

impl Construct<InsertSyntheticTestCaseClosure> for FactoryImpl<InsertSyntheticTestCaseClosure> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, f: *mut InsertSyntheticTestCaseClosure) {
        FactoryImpl::<InsertSyntheticTestCaseClosure>::construct(this, f)
    }
}

impl Construct<CheckForInstantiationsClosure> for FactoryImpl<CheckForInstantiationsClosure> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, f: *mut CheckForInstantiationsClosure) {
        FactoryImpl::<CheckForInstantiationsClosure>::construct(this, f)
    }
}

#[inline]
pub unsafe fn run_all_tests() -> i32 { UnitTest::run(UnitTest::get_instance()) }
