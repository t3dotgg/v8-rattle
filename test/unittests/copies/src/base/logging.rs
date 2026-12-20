// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_inspector::EvaluateResultResultType;
use crate::include::v8_isolate::IsolatePriority;
use crate::include::v8_local_handle::Local;
use crate::include::v8_script::{CompatibilityCheckResult, ModuleStatus};
use crate::include::v8_value::Value;
use crate::lib::atomic::{AtomicBaseTrue, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::map::{MapIteratorAssessment, eq, ne};
use crate::lib::memory::{allocator, eq_shared_ptr, shared_ptr};
use crate::lib::ostream::{ostream, print_str, print_string_view};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{TreeNodeAssessment, __tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::vector::{eq_2, vector};
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::logging::{CheckMessageStream, cmp_ne_impl_i32};
use crate::src::base::region_allocator::RegionAllocatorRegion;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::threaded_list::ThreadedListBaseIterator;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::tnode::{Int32T, TNode};
use crate::src::common::globals::{
    AliasingKind, AllocationSpace, BinaryOperationFeedbackType, BranchHint, CallFeedbackContent,
    CompareOperationFeedbackType, HeapObjectReferenceType, LanguageMode, MaybeAssignedFlag, PtrComprCageBase,
    SpeculationMode, VariableLocation,
};
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::instruction_codes::ArchOpcode;
use crate::src::compiler::backend::register_allocator_verifier::Assessment;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::copies::base::logging::{cmp_ge_impl_u32_2, cmp_le_impl_i32_u16};
use crate::src::debug::debug_interface::ScopeIteratorScopeType;
use crate::src::flags::flags::FlagValue;
use crate::src::flags::flags_impl::Flag;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::spaces::Space;
use crate::src::interpreter::bytecode_operands::OperandSize;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::hole::TheHole;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_regexp::RegExpDataType;
use crate::src::objects::objects::{ComparisonResult, print_object};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::script::ScriptType;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion,
    TaggedUnionSwissNameDictionary, TaggedWeak, Weak,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Number, Union};
use crate::src::parsing::preparser::PreParseResult;
use crate::src::parsing::token::TokenValue;
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::regexp::regexp_error::Error;
use crate::src::regexp::regexp_interpreter::IrregexpInterpreterResult;
use crate::src::regexp::regexp_macro_assembler::NativeRegExpMacroAssemblerResult;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::value_type::{CanonicalTypeIndex, HeapType};
use crate::src::wasm::wasm_debug::EntryValue;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_tier::ExecutionTier;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::test_::common::value_helper::FloatCompareWrapper;
use crate::test_::shared::copies::src::base::logging;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_i32_2;
use crate::test_::unittests::base::logging_unittest::{
    TestClass1, TestClass2, TestEnum1, TestEnum2, TestEnum3, TestEnum4, TestEnum5, TestEnum6, TestEnum7, TestEnum8,
};
use crate::test_::unittests::base::small_vector_unittest::CounterType;
use crate::test_::unittests::base::threaded_list_unittest::{OtherTraits, ThreadedListTestNode};
use crate::test_::unittests::copies::lib::vector::{eq_debug_side_table_entry, eq_number_format_span, eq_u8};
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::CheckGCedWithMixinInConstructionBeforeInitializerList;
use crate::test_::unittests::interpreter::interpreter_unittest::{StringType, WhichSideString};
use crate::test_::unittests::sandbox::pointer_table_unittest::DummyAddress;
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::wasm_metrics_unittest::CompilationStatus;
use crate::tools::debug_helper::debug_helper::TypeCheckResult;

pub unsafe fn print_to_string(ret: *mut string, ts: *mut TaggedSmi) {
    rt::object!(oss = CheckMessageStream::construct());
    print_object(oss as *mut ostream, TaggedObject::from_tagged_impl((*ts).base));
    ostringstream::str(ret, oss as *const ostringstream);
}

/// Define PrintCheckOperand<T> for each T which defines operator<< for ostream,
/// except types explicitly specialized below.
pub unsafe fn print_check_operand(ret: *mut string, mut val: TaggedSmi) { print_to_string(ret, &raw mut val); }

/// Build the error message string.  This is separate from the "Impl"
/// function template because it is not performance critical and so can
/// be out of line, while the "Impl" code should be inline. Caller
/// takes ownership of the returned string.
#[inline(never)]
pub unsafe fn make_check_op_string(lhs: *const TaggedSmi, rhs: *const TaggedSmi, msg: *const i8) -> *mut string {
    let lhs_is_printable = true;
    let rhs_is_printable = true;
    rt::object!(ss = CheckMessageStream::construct());
    print_str(ss as *mut ostream, msg);
    {
        rt::scoped!(string, tmp_lhs_str = string::new());
        rt::scoped!(string, tmp_rhs_str = string::new());
        {
            rt::temp!(t, string);
            print_check_operand(t.p(), *lhs);
            string::assign_move(&raw mut tmp_lhs_str, t.live());
        }
        {
            rt::temp!(t, string);
            print_check_operand(t.p(), *rhs);
            string::assign_move(&raw mut tmp_rhs_str, t.live());
        }
        let lhs_str: string_view = if lhs_is_printable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view::of(c"<unprintable>")
        };
        let rhs_str: string_view = if rhs_is_printable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view::of(c"<unprintable>")
        };
        let max_inline_length: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= max_inline_length {
            print_str(
                print_string_view(
                    print_str(
                        print_string_view(print_str(ss as *mut ostream, c" (".as_ptr()), lhs_str),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            print_str(
                print_string_view(
                    print_str(
                        print_string_view(print_str(ss as *mut ostream, c"\n   ".as_ptr()), lhs_str),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str(p, ss as *const ostringstream);
    p
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_string_type(lhs: StringType, rhs: StringType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_which_side_string(lhs: WhichSideString, rhs: WhichSideString) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_instruction_operand(lhs: MapIteratorAssessment, rhs: MapIteratorAssessment) -> bool {
    eq::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_i8_ptr(lhs: *const string, rhs: *mut i8) -> bool { eq_str(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_string_2(lhs: *const string, rhs: *const i8) -> bool { eq_str(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_string(lhs: string_view, rhs: *const string) -> bool {
    crate::lib::string_view::eq(lhs, string::to_string_view(rhs))
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8_2(lhs: *const vector<u8, allocator<u8>>, rhs: *const vector<u8, allocator<u8>>) -> bool {
    eq_u8(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_number_format_span(
    lhs: *const vector<NumberFormatSpan, allocator<NumberFormatSpan>>,
    rhs: *const vector<NumberFormatSpan, allocator<NumberFormatSpan>>,
) -> bool {
    eq_number_format_span(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_debug_side_table_entry(
    lhs: *const vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>,
    rhs: *const vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>,
) -> bool {
    eq_debug_side_table_entry(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_value(lhs: *const Local<Value>, rhs: *const Local<Value>) -> bool {
    Local::<Value>::eq::<Value>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_threaded_list_base_iterator(
    lhs: ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
    rhs: ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
) -> bool {
    lhs.eq(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_entry_value(lhs: ConstVector<EntryValue>, rhs: ConstVector<EntryValue>) -> bool {
    lhs.eq_entry_value(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8_vector(lhs: Vector<u8>, rhs: Vector<u8>) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_class1_test_class1(lhs: TestClass1, rhs: TestClass1) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_class1_test_class2(lhs: TestClass2, rhs: TestClass1) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_usize_dummy_address(lhs: *const DummyAddress, rhs: usize) -> bool {
    DummyAddress::to_usize(lhs) == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_feedback_slot(lhs: FeedbackSlot, rhs: FeedbackSlot) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_bool(lhs: FlagValue<bool>, rhs: bool) -> bool { lhs.to_bool() == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_i32(lhs: FlagValue<i32>, rhs: i32) -> bool { lhs.to_i32() == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_float32(lhs: Float32, rhs: Float32) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_property_details(lhs: PropertyDetails, rhs: PropertyDetails) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_compr_cage_base(lhs: PtrComprCageBase, rhs: PtrComprCageBase) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_heap_object_heap_object(lhs: TaggedHeapObject, rhs: TaggedHeapObject) -> bool {
    lhs.base.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_object_heap_object(lhs: TaggedHeapObject, rhs: TaggedObject) -> bool { lhs.base.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_undefined(
    lhs: TaggedHeapObject,
    rhs: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
) -> bool {
    lhs.base.eq(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_heap_object_object(lhs: TaggedObject, rhs: TaggedHeapObject) -> bool { lhs.base.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_the_hole(lhs: TaggedObject, rhs: TaggedReadOnly<ReadOnly<TheHole>, Tagged<TheHole>>) -> bool {
    lhs.base.eq(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_smi_fixed_array(
    lhs: TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>,
    rhs: TaggedUnionSwissNameDictionary,
) -> bool {
    lhs.base.base.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_object_undefined(
    lhs: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
    rhs: TaggedObject,
) -> bool {
    lhs.base.base.base.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_smi_smi(lhs: TaggedSmi, rhs: TaggedUnionSwissNameDictionary) -> bool {
    lhs.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_f64_float_compare_wrapper(
    lhs: FloatCompareWrapper<f64>,
    rhs: FloatCompareWrapper<f64>,
) -> bool {
    lhs.eq(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_f32_float_compare_wrapper(
    lhs: FloatCompareWrapper<f32>,
    rhs: FloatCompareWrapper<f32>,
) -> bool {
    lhs.eq(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_rpo_number(lhs: RpoNumber, rhs: RpoNumber) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_canonical_type_index(lhs: CanonicalTypeIndex, rhs: CanonicalTypeIndex) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_heap_type(lhs: HeapType, rhs: HeapType) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_wasm_detected_features(lhs: WasmDetectedFeatures, rhs: WasmDetectedFeatures) -> bool {
    lhs.base.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_embedder_stack_state(lhs: EmbedderStackState, rhs: EmbedderStackState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_f64_flag_value(lhs: f64, rhs: FlagValue<f64>) -> bool { lhs == rhs.to_f64() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_f32(lhs: f64, rhs: f32) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_isize_f64(lhs: f64, rhs: isize) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_f32(lhs: f32, rhs: i32) -> bool { lhs == rhs as f32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_flag_value(lhs: i32, rhs: FlagValue<i32>) -> bool { lhs == rhs.to_i32() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i8_i32(lhs: i32, rhs: i8) -> bool { lhs == rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_isize_i64(lhs: i64, rhs: isize) -> bool { lhs == rhs as i64 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_i16(lhs: i16, rhs: i32) -> bool { lhs as i32 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i16(lhs: i16, rhs: i16) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i8_i8(lhs: i8, rhs: i8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_str(lhs: *mut rt::c_void, rhs: FlagValue<*const i8>) -> bool { rhs.to_str().is_null() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_flag(lhs: *mut rt::c_void, rhs: *mut Flag) -> bool { rhs.is_null() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u32(lhs: u8, rhs: u32) -> bool { lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_usize_u8(lhs: u8, rhs: usize) -> bool { lhs as usize == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u32_atomic(lhs: u32, rhs: *const atomic<u32, AtomicBaseTrue<u32>>) -> bool {
    lhs == __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::to_u32(&raw const (*rhs).base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_u32_flag_value(lhs: u32, rhs: FlagValue<u32>) -> bool { lhs == rhs.to_u32() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u16_u32(lhs: u32, rhs: u16) -> bool { lhs == rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8(lhs: usize, rhs: u8) -> bool { lhs == rhs as usize }

#[inline(always)]
pub unsafe fn cmp_eq_impl_crash_key_size(lhs: CrashKeySize, rhs: CrashKeySize) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_isolate_priority(lhs: IsolatePriority, rhs: IsolatePriority) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_compatibility_check_result(
    lhs: CompatibilityCheckResult,
    rhs: CompatibilityCheckResult,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_enum1(lhs: TestEnum1, rhs: TestEnum1) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_enum3(lhs: TestEnum3, rhs: TestEnum3) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_enum4(lhs: TestEnum4, rhs: TestEnum4) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_enum5(lhs: TestEnum5, rhs: TestEnum5) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_scope_type(lhs: ScopeIteratorScopeType, rhs: ScopeIteratorScopeType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_type_check_result(lhs: TypeCheckResult, rhs: TypeCheckResult) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_aliasing_kind(lhs: AliasingKind, rhs: AliasingKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_binary_operation_feedback_type(
    lhs: BinaryOperationFeedbackType,
    rhs: BinaryOperationFeedbackType,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_branch_hint(lhs: BranchHint, rhs: BranchHint) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_builtin(lhs: Builtin, rhs: Builtin) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_call_feedback_content(lhs: CallFeedbackContent, rhs: CallFeedbackContent) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_compare_operation_feedback_type(
    lhs: CompareOperationFeedbackType,
    rhs: CompareOperationFeedbackType,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_comparison_result(lhs: ComparisonResult, rhs: ComparisonResult) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_language_mode(lhs: LanguageMode, rhs: LanguageMode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_maybe_assigned_flag(lhs: MaybeAssignedFlag, rhs: MaybeAssignedFlag) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_pre_parse_result(lhs: PreParseResult, rhs: PreParseResult) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_regexp_data_type(lhs: RegExpDataType, rhs: RegExpDataType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_root_index(lhs: RootIndex, rhs: RootIndex) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_function_id(lhs: FunctionId, rhs: FunctionId) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_script_type(lhs: ScriptType, rhs: ScriptType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_speculation_mode(lhs: SpeculationMode, rhs: SpeculationMode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_token_value(lhs: TokenValue, rhs: TokenValue) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_variable_location(lhs: VariableLocation, rhs: VariableLocation) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_arch_opcode(lhs: ArchOpcode, rhs: ArchOpcode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_check_for_minus_zero_mode(lhs: CheckForMinusZeroMode, rhs: CheckForMinusZeroMode) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_u16_ir_opcode_value(lhs: IrOpcodeValue, rhs: u16) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_number(lhs: *mut Node, rhs: TNode<Number>) -> bool { lhs == rhs.to_node_ptr() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_operand_size(lhs: OperandSize, rhs: OperandSize) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_node_type(lhs: NodeType, rhs: NodeType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_bytecode(lhs: Bytecode, rhs: Bytecode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_error(lhs: Error, rhs: Error) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_irregexp_interpreter_result(
    lhs: IrregexpInterpreterResult,
    rhs: IrregexpInterpreterResult,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_native_regexp_macro_assembler_result(
    lhs: NativeRegExpMacroAssemblerResult,
    rhs: NativeRegExpMacroAssemblerResult,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_compilation_status(lhs: CompilationStatus, rhs: CompilationStatus) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_execution_tier(lhs: ExecutionTier, rhs: ExecutionTier) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_result_type(lhs: EvaluateResultResultType, rhs: EvaluateResultResultType) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_str(lhs: *const i8, rhs: *const i8) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_instruction_operand(lhs: MapIteratorAssessment, rhs: MapIteratorAssessment) -> bool {
    ne::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_region_allocator_region(
    lhs: __tree_const_iterator<
        *mut RegionAllocatorRegion,
        *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
    >,
    rhs: __tree_const_iterator<
        *mut RegionAllocatorRegion,
        *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
    >,
) -> bool {
    ne_tree_const_iterator::<
        *mut RegionAllocatorRegion,
        __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
    >(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_wasm_wrapper_handle(
    lhs: shared_ptr<WasmWrapperHandle>,
    rhs: shared_ptr<WasmWrapperHandle>,
) -> bool {
    !eq_shared_ptr::<WasmWrapperHandle>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_test_class1_vector(
    lhs: *const vector<TestClass1, allocator<TestClass1>>,
    rhs: *const vector<TestClass1, allocator<TestClass1>>,
) -> bool {
    !eq_2::<TestClass1>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_thread_id(lhs: ThreadId, rhs: ThreadId) -> bool { lhs.ne(rhs) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_test_class1(lhs: TestClass1, rhs: TestClass1) -> bool { !lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_int32_t(lhs: TNode<Int32T>, rhs: TNode<Int32T>) -> bool {
    lhs.to_node_ptr() != rhs.to_node_ptr()
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_heap_object(lhs: TaggedHeapObject, rhs: TaggedHeapObject) -> bool { lhs.base.ne(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_js_array_buffer(
    lhs: Tagged<JSArrayBuffer>,
    rhs: TaggedUnion<Union<JSArrayBuffer, Undefined>>,
) -> bool {
    lhs.base.base.ne(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_object_heap_object(lhs: TaggedObject, rhs: TaggedHeapObject) -> bool { lhs.base.ne(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_object_object(lhs: TaggedObject, rhs: TaggedObject) -> bool { lhs.base.ne(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_smi(lhs: TaggedSmi, rhs: TaggedSmi) -> bool { lhs.base.ne(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_shared_function_info(
    lhs: TaggedWeak<Weak<SharedFunctionInfo>>,
    rhs: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    lhs.base.base.ne(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_check_g_ced_with_mixin_in_construction_before_initializer_list(
    lhs: *mut CheckGCedWithMixinInConstructionBeforeInitializerList,
    rhs: *mut rt::c_void,
) -> bool {
    lhs as *mut rt::c_void != rhs
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_f64(lhs: f64, rhs: f64) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_f32(lhs: f32, rhs: f32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_i16(lhs: i16, rhs: i16) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_u8(lhs: u8, rhs: u8) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_u32(lhs: u32, rhs: usize) -> bool { lhs as usize != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_module_status(lhs: ModuleStatus, rhs: ModuleStatus) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_compatibility_check_result(
    lhs: CompatibilityCheckResult,
    rhs: CompatibilityCheckResult,
) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_allocation_space(lhs: AllocationSpace, rhs: AllocationSpace) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_space(lhs: *mut Space, rhs: *mut BaseSpace) -> bool { lhs as *mut BaseSpace != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_error(lhs: Error, rhs: Error) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_fn(
    lhs: Option<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>,
    rhs: Option<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>,
) -> bool {
    rt::fn_address(lhs) != rt::fn_address(rhs)
}

#[inline(always)]
pub unsafe fn cmp_le_impl(lhs: f64, rhs: i32) -> bool { lhs <= rhs as f64 }

#[inline(always)]
pub unsafe fn cmp_lt_impl_test_class2(lhs: TestClass2, rhs: TestClass2) -> bool { lhs.lt(rhs) }

#[inline(always)]
pub unsafe fn cmp_lt_impl_u8(lhs: u8, rhs: usize) -> bool { (lhs as usize) < rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_counter_type(lhs: CounterType, rhs: CounterType) -> bool { (lhs as i32) < rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_lt_impl_test_enum1(lhs: TestEnum1, rhs: TestEnum1) -> bool { (lhs as i32) < rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_lt_impl_test_enum2(lhs: TestEnum2, rhs: TestEnum2) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_test_enum3(lhs: TestEnum3, rhs: TestEnum3) -> bool { (lhs as i32) < rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_lt_impl_test_enum4(lhs: TestEnum4, rhs: TestEnum4) -> bool { (lhs as u8) < rhs as u8 }

#[inline(always)]
pub unsafe fn cmp_ge_impl_f32(lhs: f32, rhs: f32) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn cmp_ge_impl_i8(lhs: i8, rhs: i32) -> bool { lhs as i32 >= rhs }

#[inline(always)]
pub unsafe fn cmp_ge_impl_test_enum4(lhs: TestEnum4, rhs: TestEnum4) -> bool { lhs as u8 >= rhs as u8 }

#[inline(always)]
pub unsafe fn cmp_ge_impl_test_enum6(lhs: TestEnum6, rhs: TestEnum6) -> bool { lhs as i32 >= rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_ge_impl_test_enum8(lhs: TestEnum8, rhs: TestEnum8) -> bool { lhs as i8 >= rhs as i8 }

#[inline(always)]
pub unsafe fn cmp_ge_impl_maybe_assigned_flag(lhs: MaybeAssignedFlag, rhs: MaybeAssignedFlag) -> bool {
    lhs as i32 >= rhs as i32
}

#[inline(always)]
pub unsafe fn cmp_gt_impl_f64(lhs: f64, rhs: f64) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn cmp_gt_impl_u32(lhs: u32, rhs: usize) -> bool { lhs as usize > rhs }

#[inline(always)]
pub unsafe fn cmp_gt_impl_u16(lhs: u16, rhs: u32) -> bool { lhs as u32 > rhs }

#[inline(always)]
pub unsafe fn cmp_gt_impl_test_enum7(lhs: TestEnum7, rhs: TestEnum7) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_enum2(lhs: i32, rhs: TestEnum2) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_binary_operation_feedback_type_2(lhs: i32, rhs: BinaryOperationFeedbackType) -> bool {
    lhs >= 0 && lhs as u32 == rhs as u32
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_context_field(lhs: i32, rhs: ContextField) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8_isize(lhs: isize, rhs: u8) -> bool { lhs >= 0 && lhs as usize == rhs as usize }

#[inline(always)]
pub unsafe fn cmp_eq_impl_usize(lhs: isize, rhs: usize) -> bool { lhs >= 0 && lhs as usize == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8_i16(lhs: i16, rhs: u8) -> bool { lhs >= 0 && lhs as u16 as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u16(lhs: i16, rhs: u16) -> bool { lhs >= 0 && lhs as u16 == rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_i32(lhs: i32, rhs: u8) -> bool { lhs < 0 || (lhs as u32) < rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_lt_impl_i8(lhs: i8, rhs: u32) -> bool { lhs < 0 || (lhs as u8 as u32) < rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl_isize(lhs: isize, rhs: u8) -> bool { lhs <= 0 || lhs as usize <= rhs as usize }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8_3(lhs: u8, rhs: i32) -> bool { cmp_eq_impl_i32_2(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_test_enum2(lhs: TestEnum2, rhs: i32) -> bool { cmp_ne_impl_i32::<TestEnum2>(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_ge_impl_u16(lhs: u16, rhs: i32) -> bool { cmp_le_impl_i32_u16(rhs, lhs) }

#[inline(always)]
pub unsafe fn check_eq_impl(lhs: TaggedSmi, rhs: TaggedSmi, msg: *const i8) -> *mut string {
    let cmp = logging::cmp_eq_impl_smi_smi(lhs, rhs);
    if cmp { std::ptr::null_mut::<string>() } else { make_check_op_string(&raw const lhs, &raw const rhs, msg) }
}

#[inline(always)]
pub unsafe fn check_ge_impl(lhs: u32, rhs: i32, msg: *const i8) -> *mut string {
    let cmp = cmp_ge_impl_u32_2(lhs, rhs);
    if cmp {
        std::ptr::null_mut::<string>()
    } else {
        crate::src::base::logging::make_check_op_string::<u32, i32>(lhs, rhs, msg)
    }
}
