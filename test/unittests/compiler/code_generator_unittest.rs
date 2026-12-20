// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/code-generator-unittest.cc

use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_internal::KB;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{any_of_2, find_if, find_if_ptr___wrap_iter, shuffle};
use crate::lib::functional::less;
use crate::lib::initializer_list::{InitializerListMachineRepresentation, initializer_list};
use crate::lib::iterator::{WrapIterLocationOperand, __wrap_iter, distance_4, eq_wrap_iter};
use crate::lib::map::{
    MapAllocatedOperandVector, MapConstantOperand, MapI32MachineRepresentation, __map_const_iterator, __map_iterator,
    eq, ne,
};
use crate::lib::memory::{
    ConstUniquePtr, UniquePtrCodeGeneratorTestAssembleTailCallGapTest,
    UniquePtrCodeGeneratorTestFuzzAssembleMoveAndSwapTest, UniquePtrCodeGeneratorTestFuzzAssembleMoveTest,
    UniquePtrCodeGeneratorTestFuzzAssembleParallelMoveTest, UniquePtrCodeGeneratorTestFuzzAssembleSwapTest,
    UniquePtrCodeGeneratorTestGapMoveCycleMixedGpRepTest, UniquePtrCodeGeneratorTestGapMoveCycleMixedRepTest,
    UniquePtrCodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest,
    UniquePtrCodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest,
    UniquePtrCodeGeneratorTestPopTempStackSlotsTest, UniquePtrCodeGeneratorTestRegress1171759Test,
    UniquePtrCodeGeneratorTestTurboFanFrameSlotAlignmentTest, UniquePtrWasmModule, allocator, make_unique, shared_ptr,
    shared_ptr_shared_ptr_default_delete,
};
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::source_location::source_location;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeConstIteratorMachineRepresentation, TreeIteratorAllocatedOperandVector, TreeIteratorConstantOperand,
    TreeIteratorI32MachineRepresentation, TreeNodeAllocatedOperandVector, TreeNodeConstantOperand,
    TreeNodeI32MachineRepresentation,
};
use crate::lib::utility::{pair, swap_ref};
use crate::lib::vector::{
    VectorAllocatedOperand, VectorConstantOperand, VectorLocationOperand, VectorMachineRepresentation,
    VectorNodePtrAllocator_2,
};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_5, BitFieldI32_0_5_2, BitFieldI32_23_9, BitFieldI32_5_5,
};
use crate::src::base::build_config::RETURN_ADDRESS_STACK_SLOT_COUNT;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, check_eq_2, check_eq_3, check_le_2, check_ne, unreachable, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineType, element_size_in_bytes, print_machine_representation,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reglist_base::{RegListBase, RegListBaseIterator};
use crate::src::codegen::safepoint_table::SafepointTableBuilder;
use crate::src::codegen::signature::{
    Signature, SignatureBuilderFunctionSig, SignatureBuilderLocationSignature, SignatureBuilderMachineSignature,
};
use crate::src::codegen::tnode::{Float64T, Int32T, IntPtrT, TNode};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{FP_ALIASING, RETURN_REGISTER0, Register};
use crate::src::common::globals::{
    AliasingKind, AllocationHint, AllocationType, DOUBLE_SIZE, INVALID_WASM_SIGNATURE_HASH, NO_SOURCE_POSITION,
    SIMD128_SIZE, SYSTEM_POINTER_SIZE, js_parameter_count, kDontAdaptArgumentsSentinel,
};
use crate::src::compiler::backend::code_generator::{CodeGenerator, CodeGeneratorVtable};
use crate::src::compiler::backend::gap_resolver::GapResolver;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, ConstantOperand, ConstantType, GapPosition, ImmediateOperand, ImmediateType,
    Instruction, InstructionBlock, InstructionOperand, InstructionSequence, LocationKind, LocationOperand,
    MoveOperands, ParallelMove, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::ArchOpcode;
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::code_assembler::{CheckBounds, CodeAssembler, CodeAssemblerCheckedNode};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::frame::{Frame, FrameAccessState};
use crate::src::compiler::linkage::{
    CallDescriptor, CallDescriptorFlag, CallDescriptorKind, Linkage, NO_CALLEE_SAVED, NO_CALLEE_SAVED_FP,
};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::copies::base::logging::cmp_eq_impl_isize_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::GeneratedCode_3;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::double_to_float32;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_impl::print;
use crate::src::sandbox::code_entrypoint_tag::{CODE_ENTRYPOINT_TAG_FOR_TESTING, CODE_ENTRYPOINT_TAG_SHIFT};
use crate::src::utils::bit_vector::BitVector;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTable, get_process_wide_wasm_code_pointer_table};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::codegen_tester::RawMachineAssemblerTesterVtable;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_121_VALUE, SOURCE_LOCATION_IMPL_342_VALUE, SOURCE_LOCATION_IMPL_499_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context_and_zone;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub static GET_REG_CONFIG: rt::Const<Option<unsafe fn() -> *const RegisterConfiguration>> =
    rt::Const::new(Some(RegisterConfiguration::default));

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MoveMode {
    ParallelMoves,
    SequentialMoves,
}

/// Whether the layout before and after the moves must be the same.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    PreserveLayout,
    ChangeLayout,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OperandLifetime {
    Input,
    Output,
}

pub unsafe fn get_slot_size_in_bytes(rep: MachineRepresentation) -> i32 {
    match rep {
        MachineRepresentation::Tagged => {
            // Spill slots for tagged values are always uncompressed.
            return SYSTEM_POINTER_SIZE;
        }
        MachineRepresentation::Float32 => return SYSTEM_POINTER_SIZE,
        MachineRepresentation::Float64 => return DOUBLE_SIZE,
        MachineRepresentation::Simd128 => return SIMD128_SIZE,
        _ => {}
    }
    unreachable!()
}

/// Build the `setup` function. It takes a code object and a FixedArray as
/// parameters and calls the former while passing it each element of the array as
/// arguments:
/// ~~~
/// FixedArray setup(code_object* test, FixedArray state_in) {
///   FixedArray state_out = AllocateZeroedFixedArray(state_in.length());
///   // `test` will tail-call to its first parameter which will be `teardown`.
///   return test(teardown, state_out, state_in[0], state_in[1],
///               state_in[2], ...);
/// }
/// ~~~
///
/// This function needs to convert each element of the FixedArray to raw unboxed
/// values to pass to the `test` function. The array will have been created using
/// `generate_initial_state()` and needs to be converted in the following way:
///
/// | Parameter type | FixedArray element  | Conversion                         |
/// |----------------+---------------------+------------------------------------|
/// | Tagged        | Smi                 | None.                              |
/// | Float32       | HeapNumber          | Load value and convert to Float32. |
/// | Float64       | HeapNumber          | Load value.                        |
/// | Simd128       | FixedArray<Smi>[4]  | Untag each Smi and write the       |
/// |                |                     | results into lanes of a new        |
/// |                |                     | 128-bit vector.                    |
///
pub unsafe fn build_setup_function(
    isolate: *mut Isolate,
    test_call_descriptor: *mut CallDescriptor,
    teardown_call_descriptor: *mut CallDescriptor,
    parameters: *mut VectorAllocatedOperand,
    results: *const VectorAllocatedOperand,
) -> DirectHandle<Code> {
    rt::object!(
        tester = CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(2), c"setup".as_ptr())
    );
    rt::object!(assembler = CodeStubAssembler::construct(CodeAssemblerTester::state(tester)));
    rt::scoped!(VectorNodePtrAllocator_2, params = VectorNodePtrAllocator_2::new());
    // The first parameter is always the callee.
    VectorNodePtrAllocator_2::push_back_move_move(
        &raw mut params,
        CodeAssembler::parameter_object(
            assembler as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_121_VALUE.p() }),
        )
        .to_node_ptr(),
    );
    // The parameters of the teardown function are the results of the test
    // function.
    VectorNodePtrAllocator_2::push_back_move_move(
        &raw mut params,
        CodeAssembler::heap_constant_no_hole::<Code>(
            assembler as *mut CodeAssembler,
            build_teardown_function(isolate, teardown_call_descriptor, results),
        )
        .to_node_ptr(),
    );
    // First allocate the FixedArray which will hold the final results. Here we
    // should take care of all allocations, meaning we allocate HeapNumbers and
    // FixedArrays representing Simd128 values.
    let state_out = CodeStubAssembler::allocate_zeroed_fixed_array(
        assembler,
        CodeAssembler::int_ptr_constant(
            assembler as *mut CodeAssembler,
            VectorAllocatedOperand::size(results) as isize,
        ),
    );
    let mut i: i32 = 0;
    while i < VectorAllocatedOperand::size(results) as i32 {
        match (*VectorAllocatedOperand::index_const(results, i as usize)).base.representation() {
            MachineRepresentation::Tagged => {}
            MachineRepresentation::Float32 | MachineRepresentation::Float64 => {
                CodeStubAssembler::store_fixed_array_element_object(
                    assembler,
                    state_out,
                    i,
                    TNode::<Object>::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number(assembler)),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    CheckBounds::Always,
                );
            }
            MachineRepresentation::Simd128 => {
                let mut vector = CodeStubAssembler::allocate_zeroed_fixed_array(
                    assembler,
                    CodeAssembler::int_ptr_constant(assembler as *mut CodeAssembler, 4),
                );
                for lane in 0..4i32 {
                    CodeStubAssembler::store_fixed_array_element(
                        assembler,
                        vector,
                        lane,
                        CodeAssembler::smi_constant_i32(assembler as *mut CodeAssembler, 0),
                        CheckBounds::Always,
                    );
                }
                CodeStubAssembler::store_fixed_array_element_object(
                    assembler,
                    state_out,
                    i,
                    TNode::<Object>::from_t_node_fixed_array(vector),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    CheckBounds::Always,
                );
            }
            _ => {
                unreachable!();
            }
        }
        i += 1;
    }
    VectorNodePtrAllocator_2::push_back_move_move(&raw mut params, state_out.to_node_ptr());
    // Then take each element of the initial state and pass them as arguments.
    let state_in = CodeAssembler::parameter_fixed_array(
        assembler as *mut CodeAssembler,
        2,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_342_VALUE.p() }),
    );
    let mut i: i32 = 0;
    while i < VectorAllocatedOperand::size(parameters) as i32 {
        let mut element = CodeStubAssembler::load_fixed_array_element_t_node::<IntPtrT>(
            assembler,
            state_in,
            CodeAssembler::int_ptr_constant(assembler as *mut CodeAssembler, i as isize),
            0,
            CheckBounds::Always,
        )
        .to_node_ptr();
        // Unbox all elements before passing them as arguments.
        match (*VectorAllocatedOperand::index(parameters, i as usize)).base.representation() {
            // Tagged parameters are Smis, they do not need unboxing.
            MachineRepresentation::Tagged => {}
            MachineRepresentation::Float32 => {
                element = CodeAssembler::truncate_float64_to_float32(
                    assembler as *mut CodeAssembler,
                    CodeStubAssembler::load_heap_number_value(
                        assembler,
                        <CodeAssemblerCheckedNode<Object, false>>::to_heap_object_t_node(&mut CodeAssembler::cast(
                            assembler as *mut CodeAssembler,
                            element,
                            rt::EMPTY.as_ptr(),
                        )),
                    ),
                )
                .to_node_ptr();
            }
            MachineRepresentation::Float64 => {
                element = CodeStubAssembler::load_heap_number_value(
                    assembler,
                    <CodeAssemblerCheckedNode<Object, false>>::to_heap_object_t_node(&mut CodeAssembler::cast(
                        assembler as *mut CodeAssembler,
                        element,
                        rt::EMPTY.as_ptr(),
                    )),
                )
                .to_node_ptr();
            }
            MachineRepresentation::Simd128 => {
                let mut vector = RawMachineAssembler::add_node_with_n1(
                    CodeAssemblerTester::raw_assembler_for_testing(tester),
                    MachineOperatorBuilder::i32x4_splat(RawMachineAssembler::machine(
                        CodeAssemblerTester::raw_assembler_for_testing(tester),
                    )),
                    CodeAssembler::int32_constant(assembler as *mut CodeAssembler, 0).to_node_ptr(),
                );
                for lane in 0..4i32 {
                    let lane_value = CodeStubAssembler::load_and_untag_to_word32_fixed_array_element(
                        assembler,
                        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_array_t_node(&mut CodeAssembler::cast(
                            assembler as *mut CodeAssembler,
                            element,
                            rt::EMPTY.as_ptr(),
                        )),
                        CodeAssembler::int_ptr_constant(assembler as *mut CodeAssembler, lane as isize),
                        0,
                    );
                    vector = RawMachineAssembler::add_node_with_n1_int32_t(
                        CodeAssemblerTester::raw_assembler_for_testing(tester),
                        MachineOperatorBuilder::i32x4_replace_lane(
                            RawMachineAssembler::machine(CodeAssemblerTester::raw_assembler_for_testing(tester)),
                            lane,
                        ),
                        vector,
                        lane_value,
                    );
                }
                element = vector;
            }
            _ => {
                unreachable!();
            }
        }
        VectorNodePtrAllocator_2::push_back(&raw mut params, element);
        i += 1;
    }
    CodeAssembler::return_(
        assembler as *mut CodeAssembler,
        CodeAssembler::unchecked_cast::<Object>(
            assembler as *mut CodeAssembler,
            RawMachineAssembler::add_node_with_input_count(
                CodeAssemblerTester::raw_assembler_for_testing(tester),
                CommonOperatorBuilder::call(
                    RawMachineAssembler::common(CodeAssemblerTester::raw_assembler_for_testing(tester)),
                    test_call_descriptor,
                ),
                VectorNodePtrAllocator_2::size(&raw const params) as i32,
                VectorNodePtrAllocator_2::data(&raw mut params),
            ),
        ),
    );
    DirectHandle::from_handle(CodeAssemblerTester::generate_code_close_and_escape(tester))
}

/// Forward declaration.
/// Build the `teardown` function. It takes a FixedArray as argument, fills it
/// with the rest of its parameters and returns it. The parameters need to be
/// consistent with `parameters`.
/// ~~~
/// FixedArray teardown(code_object* /* unused  */, FixedArray result,
///                     // Tagged registers.
///                     Object r0, Object r1, ...,
///                     // FP registers.
///                     Float32 s0, Float64 d1, ...,
///                     // Mixed stack slots.
///                     Float64 mem0, Object mem1, Float32 mem2, ...) {
///   result[0] = r0;
///   result[1] = r1;
///   ...
///   result[..] = s0;
///   ...
///   result[..] = mem0;
///   ...
///   return result;
/// }
/// ~~~
///
/// This function needs to convert its parameters into values fit for a
/// FixedArray, essentially reverting what the `setup` function did:
///
/// | Parameter type | Parameter value   | Conversion                           |
/// |----------------+-------------------+--------------------------------------|
/// | Tagged        | Smi or HeapNumber | None.                                |
/// | Float32       | Raw Float32       | Convert to Float64.                  |
/// | Float64       | Raw Float64       | None.                                |
/// | Simd128       | Raw Simd128       | Split into 4 Word32 values and tag   |
/// |                |                   | them.                                |
///
/// Note that it is possible for a `Tagged` value to go from a Smi to a
/// HeapNumber. This is because `assemble_move` will allocate a new HeapNumber if
/// it is asked to move a FP constant to a tagged register or slot.
///
/// Finally, it is important that this function does not call `record_write` which
/// is why "setup" is in charge of all allocations and we are using
/// UNSAFE_SKIP_WRITE_BARRIER. The reason for this is that `record_write` may
/// clobber the top 64 bits of Simd128 registers. This is the case on x64, ia32
/// and Arm64 for example.
pub unsafe fn build_teardown_function(
    isolate: *mut Isolate,
    call_descriptor: *mut CallDescriptor,
    parameters: *const VectorAllocatedOperand,
) -> Handle<Code> {
    rt::object!(
        tester = CodeAssemblerTester::construct_with_call_descriptor(isolate, call_descriptor, c"teardown".as_ptr())
    );
    rt::object!(assembler = CodeStubAssembler::construct(CodeAssemblerTester::state(tester)));
    let result_array = CodeAssembler::parameter_fixed_array(
        assembler as *mut CodeAssembler,
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_499_VALUE.p() }),
    );
    let mut i: i32 = 0;
    while i < VectorAllocatedOperand::size(parameters) as i32 {
        // The first argument is not used and the second is "result_array".
        let mut param = CodeAssembler::untyped_parameter(assembler as *mut CodeAssembler, i.wrapping_add(2));
        let on = (*VectorAllocatedOperand::index_const(parameters, i as usize)).base.representation();
        match on {
            MachineRepresentation::Tagged => {
                CodeStubAssembler::store_fixed_array_element_object(
                    assembler,
                    result_array,
                    i,
                    <CodeAssemblerCheckedNode<Object, false>>::to_object_t_node(&mut CodeAssembler::cast(
                        assembler as *mut CodeAssembler,
                        param,
                        rt::EMPTY.as_ptr(),
                    )),
                    WriteBarrierMode::UNSAFE_SKIP_WRITE_BARRIER,
                    CheckBounds::Always,
                );
            }
            // Box FP values into HeapNumbers.
            MachineRepresentation::Float32 | MachineRepresentation::Float64 => {
                if on == MachineRepresentation::Float32 {
                    param = RawMachineAssembler::change_float32_to_float64(
                        CodeAssemblerTester::raw_assembler_for_testing(tester),
                        param,
                    );
                }
                CodeStubAssembler::store_heap_number_value(
                    assembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_heap_number_union_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            assembler as *mut CodeAssembler,
                            CodeStubAssembler::load_fixed_array_element(assembler, result_array, i, 0),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    CodeAssembler::unchecked_cast::<Float64T>(assembler as *mut CodeAssembler, param),
                );
            }
            MachineRepresentation::Simd128 => {
                let vector =
                    <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        assembler as *mut CodeAssembler,
                        CodeStubAssembler::load_fixed_array_element(assembler, result_array, i, 0),
                        rt::EMPTY.as_ptr(),
                    ));
                for lane in 0..4i32 {
                    let lane_value = CodeStubAssembler::smi_from_int32(
                        assembler,
                        CodeAssembler::unchecked_cast::<Int32T>(
                            assembler as *mut CodeAssembler,
                            RawMachineAssembler::add_node_with_n1(
                                CodeAssemblerTester::raw_assembler_for_testing(tester),
                                MachineOperatorBuilder::i32x4_extract_lane(
                                    RawMachineAssembler::machine(CodeAssemblerTester::raw_assembler_for_testing(
                                        tester,
                                    )),
                                    lane,
                                ),
                                param,
                            ),
                        ),
                    );
                    CodeStubAssembler::store_fixed_array_element_object(
                        assembler,
                        vector,
                        lane,
                        TNode::<Object>::from_t_node_smi(lane_value),
                        WriteBarrierMode::UNSAFE_SKIP_WRITE_BARRIER,
                        CheckBounds::Always,
                    );
                }
            }
            _ => {
                unreachable!();
            }
        }
        i += 1;
    }
    CodeAssembler::return_(assembler as *mut CodeAssembler, TNode::<Object>::from_t_node_fixed_array(result_array));
    CodeAssemblerTester::generate_code_close_and_escape(tester)
}

/// Print the content of `value`, representing the register or stack slot
/// described by `operand`.
pub unsafe fn print_state_value(
    os: *mut basic_ostream,
    isolate: *mut Isolate,
    value: DirectHandle<Object>,
    operand: AllocatedOperand,
) {
    match operand.base.representation() {
        MachineRepresentation::Tagged => {
            if is_smi_object(value.deref_object()) {
                basic_ostream::shl_i32(os, cast::<TaggedObject, TaggedSmi, Smi, Object>(value.deref_object()).value());
            } else {
                basic_ostream::shl_f64(os, Object::number_value_object(value.deref_object()));
            }
        }
        MachineRepresentation::Float32 | MachineRepresentation::Float64 => {
            basic_ostream::shl_f64(os, Object::number_value_object(value.deref_object()));
        }
        MachineRepresentation::Simd128 => {
            let vector = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(value.deref_object());
            print_str(os, c"[".as_ptr());
            for lane in 0..4i32 {
                basic_ostream::shl_i32(
                    os,
                    cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                        vector.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        lane as u32,
                    ))
                    .value(),
                );
                if lane < 3 {
                    print_str(os, c", ".as_ptr());
                }
            }
            print_str(os, c"]".as_ptr());
        }
        _ => {
            unreachable!();
        }
    }
    print_str(
        print_machine_representation(print_str(os, c" (".as_ptr()), operand.base.representation()),
        c" ".as_ptr(),
    );
    if matches!(operand.base.location_kind(), LocationKind::REGISTER) {
        print_str(os, c"register".as_ptr());
    } else {
        print_str(os, c"stack slot".as_ptr());
    }
    print_str(os, c")".as_ptr());
}

pub unsafe fn test_simd128_moves() -> bool { CpuFeatures::supports_simd128() }

// Representation of a test environment. It describes a set of registers, stack
// slots and constants available to the CodeGeneratorTester to perform moves
// with. It has the ability to randomly generate lists of moves and run the code
// generated by the CodeGeneratorTester.
//
// The following representations are tested:
//   - kTagged
//   - kFloat32
//   - kFloat64
//   - kSimd128 (if supported)
// There is no need to test using Word32 or Word64 as they are the same as
// Tagged as far as the code generator is concerned.
//
// Testing the generated code is achieved by wrapping it around `setup` and
// `teardown` functions, written using the CodeStubAssembler. The key idea here
// is that `teardown` and the generated code share the same custom
// CallDescriptor. This descriptor assigns parameters to either registers or
// stack slot of a given representation and therefore essentially describes the
// environment.
//
// What happens is the following:
//
//   - The `setup` function receives a FixedArray as the initial state. It
//     unpacks it and passes each element as arguments to the generated code
//     `test`. We also pass the `teardown` function as a first argument as well
//     as a newly allocated FixedArray as a second argument which will hold the
//     final results. Thanks to the custom CallDescriptor, registers and stack
//     slots get initialised according to the content of the initial FixedArray.
//
//   - The `test` function performs the list of moves on its parameters and
//     eventually tail-calls to its first parameter, which is the `teardown`
//     function.
//
//   - The `teardown` function receives the final results as a FixedArray, fills
//     it with the rest of its arguments and returns it. Thanks to the
//     tail-call, this is as if the `setup` function called `teardown` directly,
//     except now moves were performed!
//
// .----------------setup--------------------------.
// | Take a FixedArray as parameters with          |
// | all the initial values of registers           |
// | and stack slots.                              | <- CodeStubAssembler
// |                                               |
// | Allocate a new FixedArray `result` with       |
// | initial values.                               |
// |                                               |
// | Call test(teardown, result, state[0],         |
// |           state[1], state[2], ...);           |
// '-----------------------------------------------'
//   |
//   V
// .----------------test-------------------------------.
// | - Move(param3, param42);                          |
// | - Swap(param64, param4);                          |
// | - Move(param2, param6);                           | <- CodeGeneratorTester
// | ...                                               |
// |                                                   |
// | // "teardown" is the first parameter as well as   |
// | // the callee.                                    |
// | tail_call teardown(teardown, result, param2, ...); |
// '---------------------------------------------------'
//   |
//   V
// .----------------teardown---------------------------.
// | Fill in the incoming `result` FixedArray with all |
// | parameters and return it.                         | <- CodeStubAssembler
// '---------------------------------------------------'

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEnvironment {
    pub main_isolate: *mut Isolate,
    pub main_zone: *mut Zone,
    pub blocks: ZoneVector<*mut InstructionBlock>,
    pub instructions: InstructionSequence,
    pub rng: *mut RandomNumberGenerator,
    /// The layout describes the type of each element in the environment, in order.
    pub layout_mode: LayoutMode,
    pub setup_layout: VectorAllocatedOperand,
    pub teardown_layout: VectorAllocatedOperand,
    pub test_descriptor: *mut CallDescriptor,
    pub teardown_descriptor: *mut CallDescriptor,
    /// Allocated constants, registers and stack slots that we can generate moves
    /// with. Each per compatible representation.
    pub supported_reps: VectorMachineRepresentation,
    pub allocated_constants: MapConstantOperand,
    pub allocated_registers: MapAllocatedOperandVector,
    pub allocated_slots_in: MapAllocatedOperandVector,
    pub allocated_slots_out: MapAllocatedOperandVector,
    pub stack_slot_count: i32,
}

impl TestEnvironment {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapAllocatedOperandVector::destroy::<TreeNodeAllocatedOperandVector, ()>(&raw mut (*this).allocated_slots_out);
        MapAllocatedOperandVector::destroy::<TreeNodeAllocatedOperandVector, ()>(&raw mut (*this).allocated_slots_in);
        MapAllocatedOperandVector::destroy::<TreeNodeAllocatedOperandVector, ()>(&raw mut (*this).allocated_registers);
        MapConstantOperand::destroy::<TreeNodeConstantOperand, ()>(&raw mut (*this).allocated_constants);
        VectorMachineRepresentation::destroy(&raw mut (*this).supported_reps);
        VectorAllocatedOperand::destroy(&raw mut (*this).teardown_layout);
        VectorAllocatedOperand::destroy(&raw mut (*this).setup_layout);
        InstructionSequence::destroy(&raw mut (*this).instructions);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestEnvironmentOperandConstraint {
    None,
    /// Restrict operands to non-constants. This is useful when generating a
    /// destination.
    CannotBeConstant,
}

impl TestEnvironment {
    pub const GENERAL_REGISTER_COUNT: i32 = 4;

    pub const DOUBLE_REGISTER_COUNT: i32 = 6;

    pub const TAGGED_SLOT_COUNT: i32 = 64;

    pub const FLOAT32_SLOT_COUNT: i32 = 64;

    pub const FLOAT64_SLOT_COUNT: i32 = 64;

    pub const SIMD128_SLOT_COUNT: i32 = 16;
}

pub static SIMD128_SLOT_COUNT_STATIC: rt::Const<i32> = rt::Const::new(TestEnvironment::SIMD128_SLOT_COUNT);

impl TestEnvironment {
    /// TODO(all): Test all types of constants (e.g. ExternalReference and
    /// HeapObject).
    pub const SMI_CONSTANT_COUNT: i32 = 4;

    pub const FLOAT_CONSTANT_COUNT: i32 = 4;

    pub const DOUBLE_CONSTANT_COUNT: i32 = 4;

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, layout_mode: LayoutMode) {
        (*this).main_isolate = isolate;
        (*this).main_zone = zone;
        (*this).blocks = ZoneVector::<*mut InstructionBlock>::with_size_and_def(
            1,
            Self::new_block(Self::main_zone(this), RpoNumber::from_int(0)),
            Self::main_zone(this),
        );
        InstructionSequence::construct(
            &raw mut (*this).instructions,
            Self::main_isolate(this),
            Self::main_zone(this),
            &raw mut (*this).blocks,
        );
        (*this).rng = Isolate::random_number_generator(Self::main_isolate(this));
        (*this).layout_mode = layout_mode;
        (*this).setup_layout = VectorAllocatedOperand::new();
        (*this).teardown_layout = VectorAllocatedOperand::new();
        VectorMachineRepresentation::construct_from_initializer_list_initializer_list_2(
            &raw mut (*this).supported_reps,
            initializer_list::<MachineRepresentation> {
                __begin: &[
                    MachineRepresentation::Tagged,
                    MachineRepresentation::Float32,
                    MachineRepresentation::Float64,
                ] as *const [MachineRepresentation; 3] as *const MachineRepresentation,
                __size: 3,
            },
        );
        MapConstantOperand::construct(&raw mut (*this).allocated_constants);
        MapAllocatedOperandVector::construct(&raw mut (*this).allocated_registers);
        MapAllocatedOperandVector::construct(&raw mut (*this).allocated_slots_in);
        MapAllocatedOperandVector::construct(&raw mut (*this).allocated_slots_out);
        (*this).stack_slot_count = Self::TAGGED_SLOT_COUNT + Self::FLOAT32_SLOT_COUNT + Self::FLOAT64_SLOT_COUNT;
        if test_simd128_moves() {
            (*this).stack_slot_count = (*this).stack_slot_count.wrapping_add(Self::SIMD128_SLOT_COUNT);
            VectorMachineRepresentation::push_back_move_move_4(
                &raw mut (*this).supported_reps,
                MachineRepresentation::Simd128,
            );
        }
        // The "teardown" and "test" functions share the same descriptor with the
        // following signature:
        // ~~~
        // FixedArray f(code_object* teardown, FixedArray preallocated_result,
        //              // Tagged registers.
        //              Object, Object, ...,
        //              // FP registers.
        //              Float32, Float64, Simd128, ...,
        //              // Mixed stack slots.
        //              Float64, Object, Float32, Simd128, ...);
        // ~~~
        let mut test_signature = SignatureBuilderLocationSignature::new(
            Self::main_zone(this),
            1,
            (2 + Self::GENERAL_REGISTER_COUNT + Self::DOUBLE_REGISTER_COUNT).wrapping_add((*this).stack_slot_count)
                as usize,
        );
        let mut teardown_signature = SignatureBuilderLocationSignature::new(
            Self::main_zone(this),
            1,
            (2 + Self::GENERAL_REGISTER_COUNT + Self::DOUBLE_REGISTER_COUNT).wrapping_add((*this).stack_slot_count)
                as usize,
        );
        {
            let mut t = rt::room!([*mut SignatureBuilderLocationSignature; 2]);
            *(&raw mut t as *mut *mut SignatureBuilderLocationSignature) = &raw mut test_signature;
            *(&raw mut t as *mut *mut SignatureBuilderLocationSignature).add(1) = &raw mut teardown_signature;
            let range = initializer_list::<*mut SignatureBuilderLocationSignature> {
                __begin: &raw mut t as *const *mut SignatureBuilderLocationSignature,
                __size: 2,
            };
            for sig in rt::values(range.begin(), range.end()) {
                // The first parameter will be the code object of the "teardown"
                // function. This way, the "test" function can tail-call to it.
                SignatureBuilderLocationSignature::add_param_location_signature(
                    sig,
                    LinkageLocation::for_register(RETURN_REGISTER0.base.code() as i32, MachineType::AnyTagged()),
                );
                // The second parameter will be a pre-allocated FixedArray that the
                // "teardown" function will fill with result and then return. We place
                // this parameter on the first stack argument slot which is always -1. And
                // therefore slots to perform moves on start at -2.
                SignatureBuilderLocationSignature::add_param_location_signature(
                    sig,
                    LinkageLocation::for_caller_frame_slot(-1, MachineType::AnyTagged()),
                );
            }
        }
        // Initialise registers.

        // Make sure that the target has enough general purpose registers to
        // generate a call to a code_object using this descriptor. We have reserved
        // RETURN_REGISTER0 as the first parameter, and the call will need a
        // register to hold the code_object address. So the maximum number of
        // registers left to test with is the number of available registers minus 2.
        Self::generate_layout(
            this,
            &raw mut (*this).setup_layout,
            &raw mut (*this).allocated_slots_in,
            &raw mut test_signature,
        );
        (*this).test_descriptor =
            Self::make_call_descriptor(this, SignatureBuilderLocationSignature::get(&raw const test_signature));
        if matches!((*this).layout_mode, LayoutMode::ChangeLayout) {
            Self::generate_layout(
                this,
                &raw mut (*this).teardown_layout,
                &raw mut (*this).allocated_slots_out,
                &raw mut teardown_signature,
            );
            (*this).teardown_descriptor =
                Self::make_call_descriptor(this, SignatureBuilderLocationSignature::get(&raw const teardown_signature));
        }
        // Else, we just reuse the layout and signature of the setup function for
        // the teardown function since they are the same.
    }

    #[inline]
    pub unsafe fn main_isolate(this: *mut Self) -> *mut Isolate { (*this).main_isolate }

    #[inline]
    pub unsafe fn main_zone(this: *mut Self) -> *mut Zone { (*this).main_zone }

    #[inline]
    pub unsafe fn add_stack_slots(
        this: *mut Self,
        layout: *mut VectorAllocatedOperand,
        slots: *mut MapAllocatedOperandVector,
        sig: *mut SignatureBuilderLocationSignature,
    ) {
        // The first stack slot is the FixedArray, start at -2.
        let mut slot_parameter_n: i32 = -2;
        rt::object!(
            slot_count = MapI32MachineRepresentation::construct_with_il(
                InitializerListMachineRepresentation {
                    __begin: &[
                        pair::<MachineRepresentation, i32>::with_u1(
                            MachineRepresentation::Tagged,
                            Self::TAGGED_SLOT_COUNT
                        ),
                        pair::<MachineRepresentation, i32>::with_u1(
                            MachineRepresentation::Float32,
                            Self::FLOAT32_SLOT_COUNT
                        ),
                        pair::<MachineRepresentation, i32>::with_u1(
                            MachineRepresentation::Float64,
                            Self::FLOAT64_SLOT_COUNT
                        )
                    ] as *const [pair<MachineRepresentation, i32>; 3]
                        as *const pair<MachineRepresentation, i32>,
                    __size: 3
                },
                rt::zeroed!(less<MachineRepresentation>)
            )
        );
        if test_simd128_moves() {
            MapI32MachineRepresentation::emplace::<
                *mut MachineRepresentation,
                *const i32,
                TreeNodeI32MachineRepresentation,
                MachineRepresentation,
                *const i32,
                (),
                (),
                (),
            >(slot_count, &mut MachineRepresentation::Simd128, SIMD128_SLOT_COUNT_STATIC.p());
        }
        // Allocate new slots until we run out of them.
        while any_of_2::<
            __map_const_iterator<TreeConstIteratorMachineRepresentation>,
            AddStackSlotsClosure,
            TreeConstIteratorMachineRepresentation,
        >(
            MapI32MachineRepresentation::cbegin_machine_representation(slot_count),
            MapI32MachineRepresentation::cend::<TreeNodeI32MachineRepresentation>(slot_count),
            AddStackSlotsClosure { _empty: 0 },
        ) {
            // Pick a random MachineRepresentation from supported_reps.
            let rep = Self::create_random_machine_representation(this);
            let entry = MapI32MachineRepresentation::find_2(slot_count, &raw const rep);
            // We may have picked a representation for which all slots have already
            // been allocated.
            if (*__map_iterator::<TreeIteratorI32MachineRepresentation>::arrow(&raw const entry)).second > 0 {
                // Keep a map of (MachineRepresentation . std::vector<int>) with
                // allocated slots to pick from for each representation.
                let slot = slot_parameter_n;
                slot_parameter_n = slot_parameter_n.wrapping_sub(get_slot_size_in_bytes(rep) / SYSTEM_POINTER_SIZE);
                Self::add_stack_slot(this, layout, slots, sig, rep, slot);
                let p =
                    &raw mut (*__map_iterator::<TreeIteratorI32MachineRepresentation>::arrow(&raw const entry)).second;
                *p = (*p).wrapping_sub(1);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddStackSlotsClosure {
    pub _empty: u8,
}

impl AddStackSlotsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: pair<MachineRepresentation, i32>) -> bool {
        // True if there are slots left to allocate for this
        // representation.
        entry.second > 0
    }
}

impl TestEnvironment {
    #[inline]
    pub unsafe fn generate_layout(
        this: *mut Self,
        layout: *mut VectorAllocatedOperand,
        slots: *mut MapAllocatedOperandVector,
        sig: *mut SignatureBuilderLocationSignature,
    ) {
        let mut general_mask = RegListBase::<Register>::from_bits(
            RegisterConfiguration::allocatable_general_codes_mask(rt::known(*GET_REG_CONFIG.p())()) as u16,
        );
        // RETURN_REGISTER0 is used to hold the "teardown" code object, do not
        // generate moves using it.
        RegListBase::<Register>::clear(&raw mut general_mask, RETURN_REGISTER0);
        rt::scoped!(
            ConstUniquePtr<RegisterConfiguration>,
            registers = ConstUniquePtr::<RegisterConfiguration>::with_p(
                RegisterConfiguration::restrict_general_registers(general_mask)
            )
        );
        for i in 0..Self::GENERAL_REGISTER_COUNT {
            let code = RegisterConfiguration::get_allocatable_general_code(registers.arrow(), i);
            Self::add_register(this, layout, sig, MachineRepresentation::Tagged, code);
        }
        // We assume that Double, Float and Simd128 registers alias, depending on
        // kSimpleFPAliasing. For this reason, we allocate a Float, Double and
        // Simd128 together, hence the reason why `DOUBLE_REGISTER_COUNT` should be a
        // multiple of 3 and 2 in case Simd128 is not supported.
        const {
            assert!(
                Self::DOUBLE_REGISTER_COUNT % 2 == 0 && Self::DOUBLE_REGISTER_COUNT % 3 == 0,
                "kDoubleRegisterCount should be a multiple of two and three."
            )
        };
        let mut i: i32 = 0;
        while i < Self::DOUBLE_REGISTER_COUNT {
            if !matches!(FP_ALIASING, AliasingKind::Combine) {
                // Allocate three registers at once if Simd128 is supported, else
                // allocate in pairs.
                Self::add_register(
                    this,
                    layout,
                    sig,
                    MachineRepresentation::Float32,
                    RegisterConfiguration::get_allocatable_float_code(registers.arrow(), i),
                );
                Self::add_register(
                    this,
                    layout,
                    sig,
                    MachineRepresentation::Float64,
                    RegisterConfiguration::get_allocatable_double_code(registers.arrow(), i.wrapping_add(1)),
                );
                if test_simd128_moves() {
                    Self::add_register(
                        this,
                        layout,
                        sig,
                        MachineRepresentation::Simd128,
                        RegisterConfiguration::get_allocatable_simd128_code(registers.arrow(), i.wrapping_add(2)),
                    );
                    i = i.wrapping_add(1);
                }
            } else {
                // Make sure we do not allocate FP registers which alias. To do this, we
                // allocate three 128-bit registers and then convert two of them to a
                // float and a double. With this aliasing scheme, a Simd128 register
                // aliases two Double registers and four Float registers, so we need to
                // scale indexes accordingly:
                //
                //   Simd128 register: q0, q1, q2, q3,  q4, q5
                //                      |   |       |    |
                //                      V   V       V    V
                //   Aliases:          s0, d2, q2, s12, d8, q5
                //
                // This isn't space efficient at all but suits our need.
                const {
                    assert!(
                        Self::DOUBLE_REGISTER_COUNT < 8,
                        "Arm has a q8 and a d16 register but no overlapping s32 register."
                    )
                };
                let first_simd128 = RegisterConfiguration::get_allocatable_simd128_code(registers.arrow(), i);
                let second_simd128 =
                    RegisterConfiguration::get_allocatable_simd128_code(registers.arrow(), i.wrapping_add(1));
                Self::add_register(this, layout, sig, MachineRepresentation::Float32, first_simd128.wrapping_mul(4));
                Self::add_register(this, layout, sig, MachineRepresentation::Float64, second_simd128.wrapping_mul(2));
                if test_simd128_moves() {
                    let third_simd128 =
                        RegisterConfiguration::get_allocatable_simd128_code(registers.arrow(), i.wrapping_add(2));
                    Self::add_register(this, layout, sig, MachineRepresentation::Simd128, third_simd128);
                    i = i.wrapping_add(1);
                }
            }
            i = i.wrapping_add(2);
        }
        // Initialise random constants.

        // While constants do not know about Smis, we need to be able to
        // differentiate between a pointer to a HeapNumber and an integer. For this
        // reason, we make sure all integers are Smis, including constants.
        for _ in 0..Self::SMI_CONSTANT_COUNT {
            let smi_value = Smi::from_int(RandomNumberGenerator::next_int_with_max((*this).rng, Smi::MAX_VALUE))
                .base
                .ptr() as isize;
            let mut constant = rt::room!(Constant);
            if SYSTEM_POINTER_SIZE == 8 {
                constant = Constant::new(smi_value);
            } else {
                Constant::construct(&raw mut constant, smi_value as i32);
            }
            Self::add_constant(this, MachineRepresentation::Tagged, Self::allocate_constant(this, constant));
        }
        // Float and Double constants can be moved to both Tagged and FP registers
        // or slots. Register them as compatible with both FP and Tagged
        // destinations.
        for _ in 0..Self::FLOAT_CONSTANT_COUNT {
            let virtual_register = Self::allocate_constant(
                this,
                Constant::from_f32(double_to_float32(RandomNumberGenerator::next_double((*this).rng))),
            );
            Self::add_constant(this, MachineRepresentation::Tagged, virtual_register);
            Self::add_constant(this, MachineRepresentation::Float32, virtual_register);
        }
        for _ in 0..Self::DOUBLE_CONSTANT_COUNT {
            let virtual_register =
                Self::allocate_constant(this, Constant::from_f64(RandomNumberGenerator::next_double((*this).rng)));
            Self::add_constant(this, MachineRepresentation::Tagged, virtual_register);
            Self::add_constant(this, MachineRepresentation::Float64, virtual_register);
        }
        // The "teardown" function returns a FixedArray with the resulting state.
        SignatureBuilderLocationSignature::add_return_location_signature(
            sig,
            LinkageLocation::for_register(RETURN_REGISTER0.base.code() as i32, MachineType::AnyTagged()),
        );
        Self::add_stack_slots(this, layout, slots, sig);
    }

    #[inline]
    pub unsafe fn make_call_descriptor(this: *mut Self, sig: *mut Signature<LinkageLocation>) -> *mut CallDescriptor {
        let total_stack_parameter_count = (*this).stack_slot_count.wrapping_add(1);
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // callee-saved registers
        // callee-saved fp
        // flags
        Zone::make_call_descriptor_2(
            Self::main_zone(this),
            CallDescriptorKind::CallCodeObject,
            CODE_ENTRYPOINT_TAG_FOR_TESTING,
            MachineType::AnyTagged(),
            LinkageLocation::for_any_register(MachineType::AnyTagged()),
            sig,
            total_stack_parameter_count as usize,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            NO_CALLEE_SAVED,
            NO_CALLEE_SAVED_FP,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            rt::EMPTY.as_ptr(),
            RegListBase::<Register>::new(),
            0,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }

    #[inline]
    pub unsafe fn allocate_constant(this: *mut Self, constant: Constant) -> i32 {
        let virtual_register = InstructionSequence::next_virtual_register(&raw mut (*this).instructions);
        InstructionSequence::add_constant(&raw mut (*this).instructions, virtual_register, constant);
        virtual_register
    }

    /// Register a constant referenced by `virtual_register` as compatible with
    /// `rep`.
    #[inline]
    pub unsafe fn add_constant(this: *mut Self, mut rep: MachineRepresentation, virtual_register: i32) {
        let entry = MapConstantOperand::find(&raw mut (*this).allocated_constants, &raw const rep);
        if eq::<MachineRepresentation, VectorConstantOperand, TreeNodeConstantOperand>(
            entry,
            MapConstantOperand::end(&raw mut (*this).allocated_constants),
        ) {
            {
                let mut t = rt::room!([ConstantOperand; 1]);
                rt::temp!(t_2, VectorConstantOperand);
                VectorConstantOperand::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<ConstantOperand> {
                        __begin: {
                            t = [ConstantOperand::new(virtual_register)];
                            &raw const t
                        } as *const ConstantOperand,
                        __size: 1,
                    },
                );
                MapConstantOperand::emplace_move::<MachineRepresentation>(
                    &raw mut (*this).allocated_constants,
                    &raw mut rep,
                    t_2.live(),
                );
            }
        } else {
            VectorConstantOperand::emplace_back_13::<i32>(
                &raw mut (*__map_iterator::<TreeIteratorConstantOperand>::arrow(&raw const entry)).second,
                virtual_register,
            );
        }
    }

    // Register a new register or stack slot as compatible with `rep`. As opposed
    // to constants, registers and stack slots are written to on `setup` and read
    // from on `teardown`. Therefore they are part of the environment's layout,
    // and are parameters of the `test` function.

    #[inline]
    pub unsafe fn add_register(
        this: *mut Self,
        layout: *mut VectorAllocatedOperand,
        test_signature: *mut SignatureBuilderLocationSignature,
        mut rep: MachineRepresentation,
        code: i32,
    ) {
        let operand = AllocatedOperand::new(LocationKind::REGISTER, rep, code);
        VectorAllocatedOperand::push_back(layout, operand);
        SignatureBuilderLocationSignature::add_param_location_signature(
            test_signature,
            LinkageLocation::for_register(code, MachineType::TypeForRepresentation(rep, true)),
        );
        let entry = MapAllocatedOperandVector::find(&raw mut (*this).allocated_registers, &raw const rep);
        if eq::<MachineRepresentation, VectorAllocatedOperand, TreeNodeAllocatedOperandVector>(
            entry,
            MapAllocatedOperandVector::end(&raw mut (*this).allocated_registers),
        ) {
            {
                let mut t = rt::room!([AllocatedOperand; 1]);
                rt::temp!(t_2, VectorAllocatedOperand);
                VectorAllocatedOperand::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<AllocatedOperand> {
                        __begin: {
                            t = [operand];
                            &raw const t
                        } as *const AllocatedOperand,
                        __size: 1,
                    },
                );
                MapAllocatedOperandVector::emplace_move::<MachineRepresentation>(
                    &raw mut (*this).allocated_registers,
                    &raw mut rep,
                    t_2.live(),
                );
            }
        } else {
            VectorAllocatedOperand::push_back(
                &raw mut (*__map_iterator::<TreeIteratorAllocatedOperandVector>::arrow(&raw const entry)).second,
                operand,
            );
        }
    }

    #[inline]
    pub unsafe fn add_stack_slot(
        this: *mut Self,
        layout: *mut VectorAllocatedOperand,
        slots: *mut MapAllocatedOperandVector,
        sig: *mut SignatureBuilderLocationSignature,
        mut rep: MachineRepresentation,
        slot: i32,
    ) {
        let operand = AllocatedOperand::new(LocationKind::STACK_SLOT, rep, slot);
        VectorAllocatedOperand::push_back(layout, operand);
        SignatureBuilderLocationSignature::add_param_location_signature(
            sig,
            LinkageLocation::for_caller_frame_slot(slot, MachineType::TypeForRepresentation(rep, true)),
        );
        let entry = MapAllocatedOperandVector::find(slots, &raw const rep);
        if eq::<MachineRepresentation, VectorAllocatedOperand, TreeNodeAllocatedOperandVector>(
            entry,
            MapAllocatedOperandVector::end(slots),
        ) {
            {
                let mut t = rt::room!([AllocatedOperand; 1]);
                rt::temp!(t_2, VectorAllocatedOperand);
                VectorAllocatedOperand::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<AllocatedOperand> {
                        __begin: {
                            t = [operand];
                            &raw const t
                        } as *const AllocatedOperand,
                        __size: 1,
                    },
                );
                MapAllocatedOperandVector::emplace_move::<MachineRepresentation>(slots, &raw mut rep, t_2.live());
            }
        } else {
            VectorAllocatedOperand::push_back(
                &raw mut (*__map_iterator::<TreeIteratorAllocatedOperandVector>::arrow(&raw const entry)).second,
                operand,
            );
        }
    }

    /// Generate a random initial state to test moves against. A "state" is a
    /// packed FixedArray with Smis and HeapNumbers, according to the layout of the
    /// environment.
    #[inline]
    pub unsafe fn generate_initial_state(this: *mut Self) -> Handle<FixedArray> {
        let state = FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
            VectorAllocatedOperand::size(&raw const (*this).setup_layout) as u32,
            AllocationType::Young,
            AllocationHint::new(),
        );
        let state_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            state.arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..state_len {
            match (*VectorAllocatedOperand::index(&raw mut (*this).setup_layout, i as usize)).base.representation() {
                MachineRepresentation::Tagged => {
                    <TaggedArrayBase<FixedArray, Object>>::set(
                        state.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        Smi::from_int(RandomNumberGenerator::next_int_with_max((*this).rng, Smi::MAX_VALUE)),
                    );
                }
                MachineRepresentation::Float32 => {
                    // HeapNumbers are Float64 values. However, we will convert it to a
                    // Float32 and back inside `setup` and `teardown`. Make sure the value
                    // we pick fits in a Float32.
                    let num = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_young(
                        Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                        double_to_float32(RandomNumberGenerator::next_double((*this).rng)) as f64,
                    ));
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        state.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(num.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
                MachineRepresentation::Float64 => {
                    let num = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_young(
                        Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                        RandomNumberGenerator::next_double((*this).rng),
                    ));
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        state.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(num.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
                MachineRepresentation::Simd128 => {
                    let vector = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                        Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                        4,
                        AllocationType::Young,
                        AllocationHint::new(),
                    ));
                    for lane in 0..4i32 {
                        <TaggedArrayBase<FixedArray, Object>>::set(
                            vector.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            lane as u32,
                            Smi::from_int(RandomNumberGenerator::next_int_with_max((*this).rng, Smi::MAX_VALUE)),
                        );
                    }
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        state.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(vector.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        state
    }

    /// Run the code generated by a CodeGeneratorTester against `state_in` and
    /// return a new resulting state.
    #[inline]
    pub unsafe fn run(this: *mut Self, test: Handle<Code>, state_in: Handle<FixedArray>) -> DirectHandle<FixedArray> {
        let state_out = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
            VectorAllocatedOperand::size(Self::teardown_layout(this)) as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        {
            let setup: DirectHandle<Code> = {
                rt::temp!(t, VectorAllocatedOperand);
                build_setup_function(
                    Self::main_isolate(this),
                    (*this).test_descriptor,
                    Self::teardown_call_descriptor(this),
                    {
                        VectorAllocatedOperand::construct_copy(t.p(), &raw const (*this).setup_layout);
                        t.live()
                    },
                    Self::teardown_layout(this),
                )
            };
            // FunctionTester's return value is allocated in this inner HandleScope
            // and will be freed along with it. Copy the result into state_out.
            let _scope = rt::scoped(HandleScope::new(Self::main_isolate(this)));
            rt::local!(ft = FunctionTester::construct_with_code(Self::main_isolate(this), setup, 2));
            let result =
                FunctionTester::call_checked_2::<Handle<Code>, Handle<FixedArray>, FixedArray>(ft, test, state_in);
            let result_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                result.arrow().arrow().arrow() as *const FixedArrayBase,
            ));
            check_eq_2!(
                result_len,
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                    state_in.arrow().arrow() as *const FixedArrayBase
                )),
                c"result_len == state_in->length().value()"
            );
            <TaggedArrayBase<FixedArray, Object>>::copy_elements::<CompressedObjectSlot>(
                Self::main_isolate(this),
                state_out.deref(),
                0,
                result.deref(),
                0,
                result_len,
                DEFAULT_MODE,
            );
        }
        state_out
    }

    #[inline]
    pub unsafe fn teardown_layout(this: *mut Self) -> *mut VectorAllocatedOperand {
        if matches!((*this).layout_mode, LayoutMode::PreserveLayout) {
            &raw mut (*this).setup_layout
        } else {
            &raw mut (*this).teardown_layout
        }
    }

    #[inline]
    pub unsafe fn teardown_call_descriptor(this: *mut Self) -> *mut CallDescriptor {
        if matches!((*this).layout_mode, LayoutMode::PreserveLayout) {
            (*this).test_descriptor
        } else {
            (*this).teardown_descriptor
        }
    }

    /// For a given operand representing either a register or a stack slot, return
    /// what position it should live in inside a FixedArray state.
    #[inline]
    pub unsafe fn operand_to_state_position(
        this: *const Self,
        layout: *mut VectorAllocatedOperand,
        operand: AllocatedOperand,
    ) -> i32 {
        // Search `layout` for `operand`.
        let it = find_if_ptr___wrap_iter::<*const AllocatedOperand, OperandToStatePositionClosure>(
            VectorAllocatedOperand::cbegin(layout),
            VectorAllocatedOperand::cend(layout),
            OperandToStatePositionClosure { operand },
        );
        distance_4::<__wrap_iter<*const AllocatedOperand>, *const AllocatedOperand>(
            VectorAllocatedOperand::cbegin(layout),
            it,
        ) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandToStatePositionClosure {
    pub operand: AllocatedOperand,
}

impl OperandToStatePositionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, this_operand: *const AllocatedOperand) -> bool {
        InstructionOperand::equals(&raw const (*this_operand).base.base, &raw const (*this).operand.base.base)
    }
}

impl TestEnvironment {
    #[inline]
    pub unsafe fn get_move_source(
        this: *mut Self,
        state: DirectHandle<FixedArray>,
        move_: *mut MoveOperands,
    ) -> TaggedObject {
        let from = *MoveOperands::source_mut(move_);
        if from.is_constant() {
            let constant = InstructionSequence::get_constant(
                &raw const (*this).instructions,
                ConstantOperand::cast_instruction_operand(&raw const from).virtual_register(),
            );
            let constant_value: DirectHandle<Object> = match constant.type_() {
                ConstantType::Int32 => {
                    DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                        TaggedSmi::with_ptr(constant.to_int32() as usize),
                        Self::main_isolate(this),
                    ))
                }
                ConstantType::Int64 => {
                    DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                        TaggedSmi::with_ptr(constant.to_int64() as usize),
                        Self::main_isolate(this),
                    ))
                }
                ConstantType::Float32 => {
                    DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
                        Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                        constant.to_float32() as f64,
                    ))
                }
                ConstantType::Float64 => {
                    DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
                        Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                        Constant::to_float64(&raw const constant).value(),
                    ))
                }
                _ => unreachable!(),
            };
            constant_value.deref_object()
        } else {
            let from_index = Self::operand_to_state_position(
                this,
                &raw mut (*this).setup_layout,
                AllocatedOperand::cast_instruction_operand(&raw const from),
            );
            <TaggedArrayBase<FixedArray, Object>>::get(
                state.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                from_index as u32,
            )
        }
    }

    /// Perform the given list of sequential moves on `state_in` and return a newly
    /// allocated state with the results.
    #[inline]
    pub unsafe fn simulate_sequential_moves(
        this: *mut Self,
        moves: *mut ParallelMove,
        state_in: DirectHandle<FixedArray>,
    ) -> DirectHandle<FixedArray> {
        let state_out = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
            VectorAllocatedOperand::size(&raw const (*this).setup_layout) as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // We do not want to modify `state_in` in place so perform the moves on a
        // copy.
        let state_in_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            state_in.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        <TaggedArrayBase<FixedArray, Object>>::copy_elements::<CompressedObjectSlot>(
            Self::main_isolate(this),
            state_out.deref(),
            0,
            state_in.deref(),
            0,
            state_in_len,
            DEFAULT_MODE,
        );
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            let to_index = Self::operand_to_state_position(
                this,
                Self::teardown_layout(this),
                AllocatedOperand::cast_instruction_operand(MoveOperands::destination_mut(move_)),
            );
            let source = Self::get_move_source(this, state_out, move_);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                state_out.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                to_index as u32,
                source,
                DEFAULT_MODE,
            );
        }
        state_out
    }

    /// Perform the given list of parallel moves on `state_in` and return a newly
    /// allocated state with the results.
    #[inline]
    pub unsafe fn simulate_parallel_moves(
        this: *mut Self,
        moves: *mut ParallelMove,
        state_in: DirectHandle<FixedArray>,
    ) -> DirectHandle<FixedArray> {
        let state_out = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
            VectorAllocatedOperand::size(&raw const (*this).teardown_layout) as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            let to_index = Self::operand_to_state_position(
                this,
                Self::teardown_layout(this),
                AllocatedOperand::cast_instruction_operand(MoveOperands::destination_mut(move_)),
            );
            let source = Self::get_move_source(this, state_in, move_);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                state_out.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                to_index as u32,
                source,
                DEFAULT_MODE,
            );
        }
        // If we generated redundant moves, they were eliminated automatically and
        // don't appear in the parallel move. Simulate them now.
        for operand in rt::each(
            VectorAllocatedOperand::begin(&raw mut (*this).teardown_layout).__i,
            VectorAllocatedOperand::end(&raw mut (*this).teardown_layout).__i,
        ) {
            let to_index = Self::operand_to_state_position(this, Self::teardown_layout(this), *operand);
            if is_undefined_object(<TaggedArrayBase<FixedArray, Object>>::get(
                state_out.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                to_index as u32,
            )) {
                let from_index = Self::operand_to_state_position(this, &raw mut (*this).setup_layout, *operand);
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    state_out.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    to_index as u32,
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        state_in.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        from_index as u32,
                    ),
                    DEFAULT_MODE,
                );
            }
        }
        state_out
    }

    /// Perform the given list of swaps on `state_in` and return a newly allocated
    /// state with the results.
    #[inline]
    pub unsafe fn simulate_swaps(
        this: *mut Self,
        swaps: *mut ParallelMove,
        state_in: DirectHandle<FixedArray>,
    ) -> DirectHandle<FixedArray> {
        let state_out = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
            VectorAllocatedOperand::size(&raw const (*this).setup_layout) as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // We do not want to modify `state_in` in place so perform the swaps on a
        // copy.
        let state_in_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            state_in.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        <TaggedArrayBase<FixedArray, Object>>::copy_elements::<CompressedObjectSlot>(
            Self::main_isolate(this),
            state_out.deref(),
            0,
            state_in.deref(),
            0,
            state_in_len,
            DEFAULT_MODE,
        );
        for swap in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(swaps as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(swaps as *mut ZoneVector<*mut MoveOperands>),
        ) {
            let lhs_index = Self::operand_to_state_position(
                this,
                &raw mut (*this).setup_layout,
                AllocatedOperand::cast_instruction_operand(MoveOperands::destination_mut(swap)),
            );
            let rhs_index = Self::operand_to_state_position(
                this,
                &raw mut (*this).setup_layout,
                AllocatedOperand::cast_instruction_operand(MoveOperands::source_mut(swap)),
            );
            let lhs = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    state_out.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    lhs_index as u32,
                ),
                Self::main_isolate(this),
            );
            let rhs = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    state_out.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    rhs_index as u32,
                ),
                Self::main_isolate(this),
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                state_out.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                lhs_index as u32,
                rhs.deref_object(),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                state_out.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                rhs_index as u32,
                lhs.deref_object(),
                DEFAULT_MODE,
            );
        }
        state_out
    }

    /// Compare the given state with a reference.
    #[inline]
    pub unsafe fn check_state(this: *mut Self, actual: DirectHandle<FixedArray>, expected: DirectHandle<FixedArray>) {
        let mut i: i32 = 0;
        while i < VectorAllocatedOperand::size(Self::teardown_layout(this)) as i32 {
            let actual_value = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    actual.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                ),
                Self::main_isolate(this),
            );
            let expected_value = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    expected.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                ),
                Self::main_isolate(this),
            );
            if !Self::compare_values(
                this,
                actual_value,
                expected_value,
                (*VectorAllocatedOperand::index(Self::teardown_layout(this), i as usize)).base.representation(),
            ) {
                rt::object!(expected_str = basic_ostringstream::construct());
                print_state_value(
                    expected_str as *mut basic_ostream,
                    Self::main_isolate(this),
                    expected_value,
                    *VectorAllocatedOperand::index(Self::teardown_layout(this), i as usize),
                );
                rt::object!(actual_str = basic_ostringstream::construct());
                print_state_value(
                    actual_str as *mut basic_ostream,
                    Self::main_isolate(this),
                    actual_value,
                    *VectorAllocatedOperand::index(Self::teardown_layout(this), i as usize),
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    v8_fatal(
                        c"Expected: '%s' but got '%s'".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::c_str({
                                basic_ostringstream::str(t.p(), expected_str);
                                t.live()
                            }),
                            <basic_string<i8>>::c_str({
                                basic_ostringstream::str(t_2.p(), actual_str);
                                t_2.live()
                            })
                        ),
                    )
                }
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn compare_values(
        this: *mut Self,
        actual: DirectHandle<Object>,
        expected: DirectHandle<Object>,
        rep: MachineRepresentation,
    ) -> bool {
        match rep {
            MachineRepresentation::Tagged | MachineRepresentation::Float32 | MachineRepresentation::Float64 => {
                Object::strict_equals(actual.deref_object(), expected.deref_object())
            }
            MachineRepresentation::Simd128 => {
                for lane in 0..4i32 {
                    let actual_lane =
                        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                            cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(actual.deref_object()).arrow()
                                as *const TaggedArrayBase<FixedArray, Object>,
                            lane as u32,
                        ))
                        .value();
                    let expected_lane =
                        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                            cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(expected.deref_object())
                                .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            lane as u32,
                        ))
                        .value();
                    if actual_lane != expected_lane {
                        return false;
                    }
                }
                true
            }
            _ => unreachable!(),
        }
    }

    /// Generate sequential moves at random. Note that they may not be compatible
    /// between each other as this doesn't matter to the code generator.
    #[inline]
    pub unsafe fn generate_random_moves(this: *mut Self, size: i32, move_mode: MoveMode) -> *mut ParallelMove {
        let parallel_move = Zone::make::<ParallelMove>(Self::main_zone(this), ParallelMove::new(Self::main_zone(this)));
        let mut i: i32 = 0;
        while i < size {
            let rep = Self::create_random_machine_representation(this);
            let source =
                Self::create_random_operand(this, TestEnvironmentOperandConstraint::None, rep, OperandLifetime::Input);
            let mut mo = MoveOperands::new(
                source,
                Self::create_random_operand(
                    this,
                    TestEnvironmentOperandConstraint::CannotBeConstant,
                    rep,
                    OperandLifetime::Output,
                ),
            );
            // It isn't valid to call `assemble_move` and `assemble_swap` with redundant
            // moves.
            if MoveOperands::is_redundant(&raw const mo) {
                continue;
            }
            ParallelMove::add_move(
                parallel_move,
                MoveOperands::source_mut(&raw mut mo),
                MoveOperands::destination_mut(&raw mut mo),
            );
            i += 1;
        }
        parallel_move
    }

    /// Generate parallel moves at random. Generate exactly one move for each
    /// available destination operand. Since the output layout is different from
    /// the input layout, this ensures that each destination operand is initialized
    /// with one of the values in the input fixed array.
    #[inline]
    pub unsafe fn generate_random_parallel_moves(this: *mut Self) -> *mut ParallelMove {
        let parallel_move = Zone::make::<ParallelMove>(Self::main_zone(this), ParallelMove::new(Self::main_zone(this)));
        rt::object!(destinations = VectorAllocatedOperand::construct_copy(&raw const (*this).teardown_layout));
        shuffle::<AllocatedOperand, RandomNumberGenerator, u32>(
            VectorAllocatedOperand::begin(destinations),
            VectorAllocatedOperand::end(destinations),
            (*this).rng,
        );
        let mut i: usize = 0;
        while i < VectorAllocatedOperand::size(destinations) {
            let rep = (*VectorAllocatedOperand::index(destinations, i)).base.representation();
            let source =
                Self::create_random_operand(this, TestEnvironmentOperandConstraint::None, rep, OperandLifetime::Input);
            let mut mo = MoveOperands::new(source, (*VectorAllocatedOperand::index(destinations, i)).base.base);
            ParallelMove::add_move(
                parallel_move,
                MoveOperands::source_mut(&raw mut mo),
                MoveOperands::destination_mut(&raw mut mo),
            );
            i += 1;
        }
        parallel_move
    }

    #[inline]
    pub unsafe fn generate_random_swaps(this: *mut Self, size: i32) -> *mut ParallelMove {
        let parallel_move = Zone::make::<ParallelMove>(Self::main_zone(this), ParallelMove::new(Self::main_zone(this)));
        let mut i: i32 = 0;
        while i < size {
            let rep = Self::create_random_machine_representation(this);
            let mut lhs = Self::create_random_operand(
                this,
                TestEnvironmentOperandConstraint::CannotBeConstant,
                rep,
                OperandLifetime::Output,
            );
            let mut rhs = Self::create_random_operand(
                this,
                TestEnvironmentOperandConstraint::CannotBeConstant,
                rep,
                OperandLifetime::Input,
            );
            let mo = MoveOperands::new(lhs, rhs);
            // It isn't valid to call `assemble_move` and `assemble_swap` with redundant
            // moves.
            if MoveOperands::is_redundant(&raw const mo) {
                continue;
            }
            // Canonicalize the swap: the register operand has to be the left hand
            // side.
            if InstructionOperand::is_stack_slot(&raw const lhs) || InstructionOperand::is_fp_stack_slot(&raw const lhs)
            {
                swap_ref::<InstructionOperand>(&raw mut lhs, &raw mut rhs);
            }
            ParallelMove::add_move(parallel_move, &raw const lhs, &raw const rhs);
            // Iterate only when a swap was created.
            i += 1;
        }
        parallel_move
    }

    #[inline]
    pub unsafe fn create_random_machine_representation(this: *mut Self) -> MachineRepresentation {
        let index = RandomNumberGenerator::next_int_with_max(
            (*this).rng,
            VectorMachineRepresentation::size(&raw const (*this).supported_reps) as i32,
        );
        *VectorMachineRepresentation::index(&raw mut (*this).supported_reps, index as usize)
    }

    #[inline]
    pub unsafe fn create_random_operand(
        this: *mut Self,
        constraint: TestEnvironmentOperandConstraint,
        rep: MachineRepresentation,
        operand_lifetime: OperandLifetime,
    ) -> InstructionOperand {
        // Only generate a Constant if the operand is a source and we have a
        // constant with a compatible representation in stock.
        let generate_constant = !matches!(constraint, TestEnvironmentOperandConstraint::CannotBeConstant)
            && ne::<MachineRepresentation, VectorConstantOperand, TreeNodeConstantOperand>(
                MapConstantOperand::find(&raw mut (*this).allocated_constants, &raw const rep),
                MapConstantOperand::end(&raw mut (*this).allocated_constants),
            );
        match RandomNumberGenerator::next_int_with_max((*this).rng, if generate_constant { 3 } else { 2 }) {
            0 => return Self::create_random_stack_slot_operand_operand_lifetime(this, rep, operand_lifetime).base.base,
            1 => return Self::create_random_register_operand(this, rep).base.base,
            2 => return Self::create_random_constant(this, rep).base,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn create_random_register_operand(this: *mut Self, rep: MachineRepresentation) -> AllocatedOperand {
        let index = RandomNumberGenerator::next_int_with_max(
            (*this).rng,
            VectorAllocatedOperand::size(MapAllocatedOperandVector::index(
                &raw mut (*this).allocated_registers,
                &raw const rep,
            )) as i32,
        );
        *VectorAllocatedOperand::index(
            MapAllocatedOperandVector::index(&raw mut (*this).allocated_registers, &raw const rep),
            index as usize,
        )
    }

    #[inline]
    pub unsafe fn allocated_slots_in(this: *mut Self) -> *mut MapAllocatedOperandVector {
        &raw mut (*this).allocated_slots_in
    }

    #[inline]
    pub unsafe fn allocated_slots_out(this: *mut Self) -> *mut MapAllocatedOperandVector {
        if matches!((*this).layout_mode, LayoutMode::PreserveLayout) {
            &raw mut (*this).allocated_slots_in
        } else {
            &raw mut (*this).allocated_slots_out
        }
    }

    #[inline]
    pub unsafe fn create_random_stack_slot_operand(
        this: *mut Self,
        rep: MachineRepresentation,
        slots: *mut MapAllocatedOperandVector,
    ) -> AllocatedOperand {
        let index = RandomNumberGenerator::next_int_with_max(
            (*this).rng,
            VectorAllocatedOperand::size(MapAllocatedOperandVector::index(
                Self::allocated_slots_in(this),
                &raw const rep,
            )) as i32,
        );
        *VectorAllocatedOperand::index(MapAllocatedOperandVector::index(slots, &raw const rep), index as usize)
    }

    #[inline]
    pub unsafe fn create_random_stack_slot_operand_operand_lifetime(
        this: *mut Self,
        rep: MachineRepresentation,
        operand_lifetime: OperandLifetime,
    ) -> AllocatedOperand {
        Self::create_random_stack_slot_operand(
            this,
            rep,
            if matches!(operand_lifetime, OperandLifetime::Input) {
                Self::allocated_slots_in(this)
            } else {
                Self::allocated_slots_out(this)
            },
        )
    }

    #[inline]
    pub unsafe fn create_random_constant(this: *mut Self, rep: MachineRepresentation) -> ConstantOperand {
        let index = RandomNumberGenerator::next_int_with_max(
            (*this).rng,
            VectorConstantOperand::size(MapConstantOperand::index(&raw mut (*this).allocated_constants, &raw const rep))
                as i32,
        );
        *VectorConstantOperand::index(
            MapConstantOperand::index(&raw mut (*this).allocated_constants, &raw const rep),
            index as usize,
        )
    }

    #[inline]
    pub unsafe fn new_block(zone: *mut Zone, rpo: RpoNumber) -> *mut InstructionBlock {
        Zone::make_instruction_block(
            zone,
            zone,
            rpo,
            RpoNumber::invalid(),
            RpoNumber::invalid(),
            RpoNumber::invalid(),
            false,
            false,
        )
    }

    #[inline]
    pub unsafe fn rng(this: *const Self) -> *mut RandomNumberGenerator { (*this).rng }

    #[inline]
    pub unsafe fn instructions(this: *mut Self) -> *mut InstructionSequence { &raw mut (*this).instructions }

    #[inline]
    pub unsafe fn test_descriptor(this: *mut Self) -> *mut CallDescriptor { (*this).test_descriptor }

    #[inline]
    pub unsafe fn stack_slot_count(this: *const Self) -> i32 { (*this).stack_slot_count }

    #[inline]
    pub unsafe fn layout_mode(this: *const Self) -> LayoutMode { (*this).layout_mode }
}

impl rt::Destroy for TestEnvironment {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestEnvironment) { TestEnvironment::destroy(this) }
}

impl Call<*const AllocatedOperand, bool, 0, (), 0> for OperandToStatePositionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, this_operand: *const AllocatedOperand) -> bool {
        OperandToStatePositionClosure::call(this, this_operand)
    }
}

/// Wrapper around the CodeGenerator. Code generated by this can
/// only be called using the given `TestEnvironment`.
/// Kept in `v8::internal::compiler` because `CodeGenerator` friends
/// `class CodeGeneratorTester`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTester {
    pub zone: *mut Zone,
    pub info: OptimizedCompilationInfo,
    pub linkage: Linkage,
    pub frame: Frame,
    pub generator: *mut CodeGenerator,
    /// List of operands to be moved from stack parameters to spill slots.
    pub spill_slots: VectorLocationOperand,
    pub first_scratch_spill_slot: i32,
}

pub type CodeGeneratorTesterPushTypeFlag = u32;
impl CodeGeneratorTester {
    pub const REGISTER_PUSH: CodeGeneratorTesterPushTypeFlag = CodeGenerator::REGISTER_PUSH;
    pub const STACK_SLOT_PUSH: CodeGeneratorTesterPushTypeFlag = CodeGenerator::STACK_SLOT_PUSH;
    pub const SCALAR_PUSH: CodeGeneratorTesterPushTypeFlag = CodeGenerator::SCALAR_PUSH;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        environment: *mut TestEnvironment,
        extra_stack_space: i32,
        scratch_spill_slots: i32,
    ) {
        (*this).zone = TestEnvironment::main_zone(environment);
        OptimizedCompilationInfo::construct(
            &raw mut (*this).info,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"test".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            TestEnvironment::main_zone(environment),
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        (*this).linkage = Linkage::new(TestEnvironment::test_descriptor(environment));
        Frame::construct(
            &raw mut (*this).frame,
            CallDescriptor::calculate_fixed_frame_size(
                TestEnvironment::test_descriptor(environment),
                CodeKind::FOR_TESTING,
            ),
            TestEnvironment::main_zone(environment),
        );
        (*this).spill_slots = VectorLocationOperand::new();
        (*this).first_scratch_spill_slot = 0;
        // Pick half of the stack parameters at random and move them into spill
        // slots, separated by `extra_stack_space` bytes.
        // When testing a move with stack slots using check_assemble_move or
        // check_assemble_swap, we'll transparently make use of local spill slots
        // instead of stack parameters for those that were picked. This allows us to
        // test negative, positive, far and near ranges.
        if matches!(TestEnvironment::layout_mode(environment), LayoutMode::PreserveLayout) {
            let mut i: i32 = 0;
            while i < TestEnvironment::stack_slot_count(environment) / 2 {
                let rep = TestEnvironment::create_random_machine_representation(environment);
                let mut old_slot = LocationOperand::cast_instruction_operand(
                    &TestEnvironment::create_random_stack_slot_operand_operand_lifetime(
                        environment,
                        rep,
                        OperandLifetime::Input,
                    )
                    .base
                    .base,
                );
                // Do not pick the same slot twice.
                if !eq_wrap_iter::<pair<LocationOperand, LocationOperand>>(
                    Self::get_spill_slot(this, &raw mut old_slot as *mut InstructionOperand),
                    VectorLocationOperand::end(&raw mut (*this).spill_slots),
                ) {
                    continue;
                }
                let new_slot = AllocatedOperand::new(
                    LocationKind::STACK_SLOT,
                    rep,
                    Frame::allocate_spill_slot(&raw mut (*this).frame, get_slot_size_in_bytes(rep), 0, false),
                )
                .base;
                // Artificially create space on the stack by allocating a new slot.
                if extra_stack_space > 0 {
                    Frame::allocate_spill_slot(&raw mut (*this).frame, extra_stack_space, 0, false);
                }
                VectorLocationOperand::emplace_back::<
                    LocationOperand,
                    LocationOperand,
                    *mut LocationOperand,
                    *mut LocationOperand,
                >(&raw mut (*this).spill_slots, old_slot, new_slot);
                i += 1;
            }
        }
        if scratch_spill_slots > 0 {
            let end_slot = Frame::allocate_spill_slot(
                &raw mut (*this).frame,
                scratch_spill_slots.wrapping_mul(SYSTEM_POINTER_SIZE),
                SIMD128_SIZE,
                false,
            );
            (*this).first_scratch_spill_slot = end_slot.wrapping_sub(scratch_spill_slots).wrapping_add(1);
        }
        let max_unoptimized_frame_height: usize = 0;
        let max_pushed_argument_count: usize = 0;
        let p = rt::operator_new(size_of::<CodeGenerator>()) as *mut CodeGenerator;
        CodeGenerator::construct(
            p,
            TestEnvironment::main_zone(environment),
            &raw mut (*this).frame,
            &raw mut (*this).linkage,
            TestEnvironment::instructions(environment),
            &raw mut (*this).info,
            TestEnvironment::main_isolate(environment),
            optional::<OsrHelper>::new(),
            NO_SOURCE_POSITION,
            std::ptr::null_mut::<JumpOptimizationInfo>(),
            &AssemblerOptions::default(TestEnvironment::main_isolate(environment)),
            builtin::NoBuiltinId,
            max_unoptimized_frame_height,
            max_pushed_argument_count,
            std::ptr::null::<i8>(),
        );
        (*this).generator = p;
        MacroAssembler::code_entry(CodeGenerator::masm((*this).generator));
        // Force a frame to be created.
        FrameAccessState::mark_has_frame(CodeGenerator::frame_access_state((*this).generator), true);
        CodeGenerator::assemble_construct_frame((*this).generator);
        // TODO(all): Generate a stack check here so that we fail gracefully if the
        // frame is too big.

        // Move chosen stack parameters into spill slots.
        for mut move_ in rt::values(
            VectorLocationOperand::begin(&raw mut (*this).spill_slots).__i,
            VectorLocationOperand::end(&raw mut (*this).spill_slots).__i,
        ) {
            CodeGenerator::assemble_move(
                (*this).generator,
                &raw mut move_.first as *mut InstructionOperand,
                &raw mut move_.second as *mut InstructionOperand,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).generator.is_null() {
            ((**((*this).generator as *const *const CodeGeneratorVtable)).delete)((*this).generator);
        }
        VectorLocationOperand::destroy(&raw mut (*this).spill_slots);
        OptimizedCompilationInfo::destroy(&raw mut (*this).info);
    }

    #[inline]
    pub unsafe fn assemble_construct_frame_for_test(generator: *mut CodeGenerator) {
        MacroAssembler::code_entry(CodeGenerator::masm(generator));
        FrameAccessState::mark_has_frame(CodeGenerator::frame_access_state(generator), true);
        CodeGenerator::assemble_construct_frame(generator);
    }

    #[inline]
    pub unsafe fn get_spill_slot(this: *mut Self, op: *mut InstructionOperand) -> WrapIterLocationOperand {
        if InstructionOperand::is_any_stack_slot(op) {
            let slot = LocationOperand::cast_instruction_operand(op);
            find_if::<WrapIterLocationOperand, GetSpillSlotClosure, 0>(
                VectorLocationOperand::begin(&raw mut (*this).spill_slots),
                VectorLocationOperand::end(&raw mut (*this).spill_slots),
                GetSpillSlotClosure { slot },
            )
        } else {
            VectorLocationOperand::end(&raw mut (*this).spill_slots)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetSpillSlotClosure {
    pub slot: LocationOperand,
}

impl GetSpillSlotClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, moved_pair: pair<LocationOperand, LocationOperand>) -> bool {
        moved_pair.first.index() == (*this).slot.index()
    }
}

impl CodeGeneratorTester {
    /// If the operand corresponds to a spill slot, return it. Else just pass it
    /// through.
    #[inline]
    pub unsafe fn maybe_translate_slot(this: *mut Self, op: *mut InstructionOperand) -> *mut InstructionOperand {
        let it = Self::get_spill_slot(this, op);
        if !eq_wrap_iter::<pair<LocationOperand, LocationOperand>>(
            it,
            VectorLocationOperand::end(&raw mut (*this).spill_slots),
        ) {
            // The second element is the spill slot associated with op.
            &raw mut (*it.arrow()).second as *mut InstructionOperand
        } else {
            op
        }
    }

    #[inline]
    pub unsafe fn create_tail_call(this: *mut Self, first_unused_stack_slot: i32) -> *mut Instruction {
        let unpadded_stack_param_slots = first_unused_stack_slot.wrapping_sub(RETURN_ADDRESS_STACK_SLOT_COUNT);
        let mut callee: [InstructionOperand; 3] = [
            AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineRepresentation::Tagged,
                RETURN_REGISTER0.base.code() as i32,
            )
            .base
            .base,
            ImmediateOperand::new(ImmediateType::INLINE_INT32, unpadded_stack_param_slots).base,
            ImmediateOperand::new(ImmediateType::INLINE_INT32, first_unused_stack_slot).base,
        ];
        let tail_call = Instruction::make_with_output_count(
            (*this).zone,
            ArchOpcode::ArchTailCallCodeObject as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            arraysize!(callee),
            &raw mut callee as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        tail_call
    }

    #[inline]
    pub unsafe fn check_assemble_tail_call_gaps(
        this: *mut Self,
        instr: *mut Instruction,
        first_unused_stack_slot: i32,
        push_type: CodeGeneratorTesterPushTypeFlag,
    ) {
        CodeGenerator::assemble_tail_call_before_gap((*this).generator, instr, first_unused_stack_slot);
        let supported = (push_type & CodeGenerator::SCALAR_PUSH) == push_type;
        if supported {
            // Architectures supporting folding adjacent pushes should now have
            // resolved all moves.
            let range = *Instruction::parallel_moves_mut(instr).offset(GapPosition::FIRST_GAP_POSITION as isize);
            for move_ in rt::each(
                ZoneVector::<*mut MoveOperands>::begin(range as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(range as *mut ZoneVector<*mut MoveOperands>),
            ) {
                check!(MoveOperands::is_eliminated(*move_), c"move->IsEliminated()");
            }
        }
        CodeGenerator::assemble_gaps((*this).generator, instr);
        CodeGenerator::assemble_tail_call_after_gap((*this).generator, instr, first_unused_stack_slot);
    }

    #[inline]
    pub unsafe fn check_assemble_move(
        this: *mut Self,
        source: *mut InstructionOperand,
        destination: *mut InstructionOperand,
    ) {
        let start = AssemblerBase::pc_offset(CodeGenerator::masm((*this).generator) as *const AssemblerBase);
        CodeGenerator::assemble_move(
            (*this).generator,
            Self::maybe_translate_slot(this, source),
            Self::maybe_translate_slot(this, destination),
        );
        check!(
            AssemblerBase::pc_offset(CodeGenerator::masm((*this).generator) as *const AssemblerBase) > start,
            c"generator_->masm()->pc_offset() > start"
        );
    }

    #[inline]
    pub unsafe fn check_assemble_moves(this: *mut Self, moves: *mut ParallelMove) {
        for m in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            MoveOperands::set_source(m, *Self::maybe_translate_slot(this, MoveOperands::source_mut(m)));
            MoveOperands::set_destination(m, *Self::maybe_translate_slot(this, MoveOperands::destination_mut(m)));
        }
        GapResolver::resolve(CodeGenerator::resolver((*this).generator), moves);
    }

    #[inline]
    pub unsafe fn check_assemble_swap(
        this: *mut Self,
        source: *mut InstructionOperand,
        destination: *mut InstructionOperand,
    ) {
        let start = AssemblerBase::pc_offset(CodeGenerator::masm((*this).generator) as *const AssemblerBase);
        CodeGenerator::assemble_swap(
            (*this).generator,
            Self::maybe_translate_slot(this, source),
            Self::maybe_translate_slot(this, destination),
        );
        check!(
            AssemblerBase::pc_offset(CodeGenerator::masm((*this).generator) as *const AssemblerBase) > start,
            c"generator_->masm()->pc_offset() > start"
        );
    }

    #[inline]
    pub unsafe fn finalize(this: *mut Self) -> Handle<Code> {
        CodeGenerator::finish_code((*this).generator);
        SafepointTableBuilder::emit(
            CodeGenerator::safepoints((*this).generator),
            CodeGenerator::masm((*this).generator) as *mut Assembler,
            Frame::get_total_frame_slot_count(&raw const (*this).frame),
        );
        CodeGenerator::maybe_emit_out_of_line_constant_pool((*this).generator);
        CodeGenerator::finalize_code((*this).generator).to_handle_checked()
    }

    #[inline]
    pub unsafe fn finalize_for_executing(this: *mut Self) -> Handle<Code> {
        // The test environment expects us to have performed moves on stack
        // parameters. However, some of them are mapped to local spill slots. They
        // should be moved back into stack parameters so their values are passed
        // along to the `teardown` function.
        for mut move_ in rt::values(
            VectorLocationOperand::begin(&raw mut (*this).spill_slots).__i,
            VectorLocationOperand::end(&raw mut (*this).spill_slots).__i,
        ) {
            CodeGenerator::assemble_move(
                (*this).generator,
                &raw mut move_.second as *mut InstructionOperand,
                &raw mut move_.first as *mut InstructionOperand,
            );
        }
        let sequence = CodeGenerator::instructions((*this).generator);
        InstructionSequence::start_block(sequence, RpoNumber::from_int(0));
        // The environment expects this code to tail-call to its first parameter
        // placed in `RETURN_REGISTER0`.
        InstructionSequence::add_instruction(
            sequence,
            Instruction::make((*this).zone, ArchOpcode::ArchPrepareTailCall as u32),
        );
        let unpadded_stack_param_slots = CallDescriptor::get_offset_to_first_unused_stack_slot(
            Linkage::get_incoming_descriptor(&raw const (*this).linkage),
        )
        .wrapping_sub(1);
        let mut callee: [InstructionOperand; 4] = [
            AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineRepresentation::Tagged,
                RETURN_REGISTER0.base.code() as i32,
            )
            .base
            .base,
            ImmediateOperand::new(
                ImmediateType::INLINE_INT32,
                (CODE_ENTRYPOINT_TAG_FOR_TESTING >> CODE_ENTRYPOINT_TAG_SHIFT) as i32,
            )
            .base,
            ImmediateOperand::new(ImmediateType::INLINE_INT32, unpadded_stack_param_slots).base,
            ImmediateOperand::new(ImmediateType::INLINE_INT32, FIRST_UNUSED_STACK_SLOT).base,
        ];
        let tail_call = Instruction::make_with_output_count(
            (*this).zone,
            ArchOpcode::ArchTailCallCodeObject as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            arraysize!(callee),
            &raw mut callee as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        InstructionSequence::add_instruction(sequence, tail_call);
        InstructionSequence::end_block(sequence, RpoNumber::from_int(0));
        CodeGenerator::assemble_block(
            (*this).generator,
            InstructionSequence::instruction_block_at(sequence, RpoNumber::from_int(0)),
        );
        Self::finalize(this)
    }
}

pub const FIRST_UNUSED_STACK_SLOT: i32 = RETURN_ADDRESS_STACK_SLOT_COUNT;

impl CodeGeneratorTester {
    #[inline]
    pub unsafe fn first_scratch_spill_slot(this: *const Self) -> i32 { (*this).first_scratch_spill_slot }
}

impl rt::Destroy for CodeGeneratorTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeGeneratorTester) { CodeGeneratorTester::destroy(this) }
}

impl Call<pair<LocationOperand, LocationOperand>, bool, 0, (), 0> for GetSpillSlotClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, moved_pair: pair<LocationOperand, LocationOperand>) -> bool {
        GetSpillSlotClosure::call(this, moved_pair)
    }
}

pub const EXTRA_SPACE: i32 = 1 * KB;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestFuzzAssembleMoveTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl CodeGeneratorTestFuzzAssembleMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = TestEnvironment::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), LayoutMode::PreserveLayout));
        let state_in = TestEnvironment::generate_initial_state(env);
        let moves = TestEnvironment::generate_random_moves(env, 1000, MoveMode::SequentialMoves);
        let expected =
            TestEnvironment::simulate_sequential_moves(env, moves, DirectHandle::<FixedArray>::from_handle(state_in));
        // Test small and potentially large ranges separately.
        {
            let mut t = rt::room!([i32; 2]);
            *(&raw mut t as *mut i32) = 0;
            *(&raw mut t as *mut i32).add(1) = EXTRA_SPACE;
            let range = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 2 };
            for extra_space in rt::values(range.begin(), range.end()) {
                rt::object!(c = CodeGeneratorTester::construct(env, extra_space, 0));
                for m in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
                    ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
                ) {
                    CodeGeneratorTester::check_assemble_move(
                        c,
                        MoveOperands::source_mut(m),
                        MoveOperands::destination_mut(m),
                    );
                }
                let test = CodeGeneratorTester::finalize_for_executing(c);
                if FlagValues::PRINT_CODE.to_bool() {
                    print(test.deref().base.base);
                }
                let actual = TestEnvironment::run(env, test, state_in);
                TestEnvironment::check_state(env, actual, expected);
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeGeneratorTestFuzzAssembleMoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FuzzAssembleMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1428,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1428,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1428,
            ),
            UniquePtrCodeGeneratorTestFuzzAssembleMoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeGeneratorTestFuzzAssembleMoveTest>>(TestFactoryImplVtable::<CodeGeneratorTestFuzzAssembleMoveTest>::new_code_generator_test_fuzz_assemble_move_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTestFuzzAssembleMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_MOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestFuzzAssembleMoveTestVtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTestFuzzAssembleMoveTest),
    pub delete: unsafe fn(*mut CodeGeneratorTestFuzzAssembleMoveTest),
    pub set_up: unsafe fn(*mut CodeGeneratorTestFuzzAssembleMoveTest),
    pub tear_down: unsafe fn(*mut CodeGeneratorTestFuzzAssembleMoveTest),
    pub test_body: unsafe fn(*mut CodeGeneratorTestFuzzAssembleMoveTest),
    pub setup: unsafe fn(*mut CodeGeneratorTestFuzzAssembleMoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_MOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTestFuzzAssembleMoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTestFuzzAssembleMoveTestVtable {
        destroy: CodeGeneratorTestFuzzAssembleMoveTest::destroy,
        delete: |p0| unsafe {
            CodeGeneratorTestFuzzAssembleMoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGeneratorTestFuzzAssembleMoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test integration with the gap resolver by resolving parallel moves first.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestFuzzAssembleParallelMoveTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl CodeGeneratorTestFuzzAssembleParallelMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = TestEnvironment::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), LayoutMode::ChangeLayout));
        let state_in = TestEnvironment::generate_initial_state(env);
        let moves = TestEnvironment::generate_random_parallel_moves(env);
        let state_out =
            TestEnvironment::simulate_parallel_moves(env, moves, DirectHandle::<FixedArray>::from_handle(state_in));
        rt::object!(c = CodeGeneratorTester::construct(env, 0, 0));
        // The gap resolver modifies the parallel move in-place. Copy and restore
        // it after assembling.
        CodeGeneratorTester::check_assemble_moves(c, moves);
        let test = CodeGeneratorTester::finalize_for_executing(c);
        if FlagValues::PRINT_CODE.to_bool() {
            print(test.deref().base.base);
        }
        let actual = TestEnvironment::run(env, test, state_in);
        TestEnvironment::check_state(env, actual, state_out);
    }
}

pub static CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_PARALLEL_MOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_fuzz_assemble_parallel_move_test_test_info() {
    *CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_PARALLEL_MOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeGeneratorTestFuzzAssembleParallelMoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FuzzAssembleParallelMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1456,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1456,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1456,
            ),
            UniquePtrCodeGeneratorTestFuzzAssembleParallelMoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeGeneratorTestFuzzAssembleParallelMoveTest>>(TestFactoryImplVtable::<CodeGeneratorTestFuzzAssembleParallelMoveTest>::new_code_generator_test_fuzz_assemble_parallel_move_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTestFuzzAssembleParallelMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_PARALLEL_MOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test integration with the gap resolver by resolving parallel moves first.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestFuzzAssembleParallelMoveTestVtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTestFuzzAssembleParallelMoveTest),
    pub delete: unsafe fn(*mut CodeGeneratorTestFuzzAssembleParallelMoveTest),
    pub set_up: unsafe fn(*mut CodeGeneratorTestFuzzAssembleParallelMoveTest),
    pub tear_down: unsafe fn(*mut CodeGeneratorTestFuzzAssembleParallelMoveTest),
    pub test_body: unsafe fn(*mut CodeGeneratorTestFuzzAssembleParallelMoveTest),
    pub setup: unsafe fn(*mut CodeGeneratorTestFuzzAssembleParallelMoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_PARALLEL_MOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTestFuzzAssembleParallelMoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTestFuzzAssembleParallelMoveTestVtable {
        destroy: CodeGeneratorTestFuzzAssembleParallelMoveTest::destroy,
        delete: |p0| unsafe {
            CodeGeneratorTestFuzzAssembleParallelMoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGeneratorTestFuzzAssembleParallelMoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestFuzzAssembleSwapTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl CodeGeneratorTestFuzzAssembleSwapTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = TestEnvironment::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), LayoutMode::PreserveLayout));
        let state_in = TestEnvironment::generate_initial_state(env);
        let swaps = TestEnvironment::generate_random_swaps(env, 1000);
        let expected = TestEnvironment::simulate_swaps(env, swaps, DirectHandle::<FixedArray>::from_handle(state_in));
        // Test small and potentially large ranges separately.
        {
            let mut t = rt::room!([i32; 2]);
            *(&raw mut t as *mut i32) = 0;
            *(&raw mut t as *mut i32).add(1) = EXTRA_SPACE;
            let range = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 2 };
            for extra_space in rt::values(range.begin(), range.end()) {
                rt::object!(c = CodeGeneratorTester::construct(env, extra_space, 0));
                for s in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(swaps as *mut ZoneVector<*mut MoveOperands>),
                    ZoneVector::<*mut MoveOperands>::end(swaps as *mut ZoneVector<*mut MoveOperands>),
                ) {
                    CodeGeneratorTester::check_assemble_swap(
                        c,
                        MoveOperands::source_mut(s),
                        MoveOperands::destination_mut(s),
                    );
                }
                let test = CodeGeneratorTester::finalize_for_executing(c);
                if FlagValues::PRINT_CODE.to_bool() {
                    print(test.deref().base.base);
                }
                let actual = TestEnvironment::run(env, test, state_in);
                TestEnvironment::check_state(env, actual, expected);
            }
        }
    }
}

pub static CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_SWAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_fuzz_assemble_swap_test_test_info() {
    *CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_SWAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeGeneratorTestFuzzAssembleSwapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FuzzAssembleSwap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1479,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1479,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1479,
            ),
            UniquePtrCodeGeneratorTestFuzzAssembleSwapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeGeneratorTestFuzzAssembleSwapTest>>(TestFactoryImplVtable::<CodeGeneratorTestFuzzAssembleSwapTest>::new_code_generator_test_fuzz_assemble_swap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTestFuzzAssembleSwapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_SWAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestFuzzAssembleSwapTestVtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTestFuzzAssembleSwapTest),
    pub delete: unsafe fn(*mut CodeGeneratorTestFuzzAssembleSwapTest),
    pub set_up: unsafe fn(*mut CodeGeneratorTestFuzzAssembleSwapTest),
    pub tear_down: unsafe fn(*mut CodeGeneratorTestFuzzAssembleSwapTest),
    pub test_body: unsafe fn(*mut CodeGeneratorTestFuzzAssembleSwapTest),
    pub setup: unsafe fn(*mut CodeGeneratorTestFuzzAssembleSwapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_SWAP_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTestFuzzAssembleSwapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTestFuzzAssembleSwapTestVtable {
        destroy: CodeGeneratorTestFuzzAssembleSwapTest::destroy,
        delete: |p0| unsafe {
            CodeGeneratorTestFuzzAssembleSwapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGeneratorTestFuzzAssembleSwapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestFuzzAssembleMoveAndSwapTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl CodeGeneratorTestFuzzAssembleMoveAndSwapTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = TestEnvironment::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), LayoutMode::PreserveLayout));
        let state_in = TestEnvironment::generate_initial_state(env);
        let state_in_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            state_in.arrow().arrow() as *const FixedArrayBase,
        ));
        let mut expected = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(TestEnvironment::main_isolate(env)) as *mut FactoryBase<Factory>,
            state_in_len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // Test small and potentially large ranges separately.
        {
            let mut t = rt::room!([i32; 2]);
            *(&raw mut t as *mut i32) = 0;
            *(&raw mut t as *mut i32).add(1) = EXTRA_SPACE;
            let range = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 2 };
            for extra_space in rt::values(range.begin(), range.end()) {
                rt::object!(c = CodeGeneratorTester::construct(env, extra_space, 0));
                <TaggedArrayBase<FixedArray, Object>>::copy_elements::<CompressedObjectSlot>(
                    TestEnvironment::main_isolate(env),
                    expected.deref(),
                    0,
                    state_in.deref(),
                    0,
                    state_in_len,
                    DEFAULT_MODE,
                );
                for _ in 0..1000i32 {
                    // Randomly alternate between swaps and moves.
                    if RandomNumberGenerator::next_int_with_max(TestEnvironment::rng(env), 2) == 0 {
                        let move_ = TestEnvironment::generate_random_moves(env, 1, MoveMode::SequentialMoves);
                        expected = TestEnvironment::simulate_sequential_moves(env, move_, expected);
                        CodeGeneratorTester::check_assemble_move(
                            c,
                            MoveOperands::source_mut(*ZoneVector::<*mut MoveOperands>::at(
                                move_ as *mut ZoneVector<*mut MoveOperands>,
                                0,
                            )),
                            MoveOperands::destination_mut(*ZoneVector::<*mut MoveOperands>::at(
                                move_ as *mut ZoneVector<*mut MoveOperands>,
                                0,
                            )),
                        );
                    } else {
                        let swap = TestEnvironment::generate_random_swaps(env, 1);
                        expected = TestEnvironment::simulate_swaps(env, swap, expected);
                        CodeGeneratorTester::check_assemble_swap(
                            c,
                            MoveOperands::source_mut(*ZoneVector::<*mut MoveOperands>::at(
                                swap as *mut ZoneVector<*mut MoveOperands>,
                                0,
                            )),
                            MoveOperands::destination_mut(*ZoneVector::<*mut MoveOperands>::at(
                                swap as *mut ZoneVector<*mut MoveOperands>,
                                0,
                            )),
                        );
                    }
                }
                let test = CodeGeneratorTester::finalize_for_executing(c);
                if FlagValues::PRINT_CODE.to_bool() {
                    print(test.deref().base.base);
                }
                let actual = TestEnvironment::run(env, test, state_in);
                TestEnvironment::check_state(env, actual, expected);
            }
        }
    }
}

pub static CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_MOVE_AND_SWAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_fuzz_assemble_move_and_swap_test_test_info() {
    *CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_MOVE_AND_SWAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeGeneratorTestFuzzAssembleMoveAndSwapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FuzzAssembleMoveAndSwap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1505,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1505,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1505,
            ),
            UniquePtrCodeGeneratorTestFuzzAssembleMoveAndSwapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeGeneratorTestFuzzAssembleMoveAndSwapTest>>(TestFactoryImplVtable::<CodeGeneratorTestFuzzAssembleMoveAndSwapTest>::new_code_generator_test_fuzz_assemble_move_and_swap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTestFuzzAssembleMoveAndSwapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_MOVE_AND_SWAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestFuzzAssembleMoveAndSwapTestVtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTestFuzzAssembleMoveAndSwapTest),
    pub delete: unsafe fn(*mut CodeGeneratorTestFuzzAssembleMoveAndSwapTest),
    pub set_up: unsafe fn(*mut CodeGeneratorTestFuzzAssembleMoveAndSwapTest),
    pub tear_down: unsafe fn(*mut CodeGeneratorTestFuzzAssembleMoveAndSwapTest),
    pub test_body: unsafe fn(*mut CodeGeneratorTestFuzzAssembleMoveAndSwapTest),
    pub setup: unsafe fn(*mut CodeGeneratorTestFuzzAssembleMoveAndSwapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_MOVE_AND_SWAP_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTestFuzzAssembleMoveAndSwapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTestFuzzAssembleMoveAndSwapTestVtable {
        destroy: CodeGeneratorTestFuzzAssembleMoveAndSwapTest::destroy,
        delete: |p0| unsafe {
            CodeGeneratorTestFuzzAssembleMoveAndSwapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGeneratorTestFuzzAssembleMoveAndSwapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestAssembleTailCallGapTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl CodeGeneratorTestAssembleTailCallGapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let conf: *const RegisterConfiguration = rt::known(*GET_REG_CONFIG.p())();
        rt::object!(env = TestEnvironment::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), LayoutMode::PreserveLayout));
        // This test assumes at least 4 registers are allocatable.
        check_le_2!(
            4,
            RegisterConfiguration::num_allocatable_general_registers(conf),
            c"4 <= conf->num_allocatable_general_registers()"
        );
        let r0 = AllocatedOperand::new(
            LocationKind::REGISTER,
            MachineRepresentation::Tagged,
            RegisterConfiguration::get_allocatable_general_code(conf, 0),
        );
        let r1 = AllocatedOperand::new(
            LocationKind::REGISTER,
            MachineRepresentation::Tagged,
            RegisterConfiguration::get_allocatable_general_code(conf, 1),
        );
        let r2 = AllocatedOperand::new(
            LocationKind::REGISTER,
            MachineRepresentation::Tagged,
            RegisterConfiguration::get_allocatable_general_code(conf, 2),
        );
        let r3 = AllocatedOperand::new(
            LocationKind::REGISTER,
            MachineRepresentation::Tagged,
            RegisterConfiguration::get_allocatable_general_code(conf, 3),
        );
        let slot_minus_4 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Tagged, -4);
        let slot_minus_3 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Tagged, -3);
        let slot_minus_2 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Tagged, -2);
        let slot_minus_1 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Tagged, -1);
        // Avoid slot 0 for architectures which use it store the return address.
        let slot_0 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Tagged, FIRST_SLOT);
        let slot_1 = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            MachineRepresentation::Tagged,
            RETURN_ADDRESS_STACK_SLOT_COUNT + 1,
        );
        let slot_2 = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            MachineRepresentation::Tagged,
            RETURN_ADDRESS_STACK_SLOT_COUNT + 2,
        );
        let slot_3 = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            MachineRepresentation::Tagged,
            RETURN_ADDRESS_STACK_SLOT_COUNT + 3,
        );
        // These tests all generate series of moves that the code generator should
        // detect as adjacent pushes. Depending on the architecture, we make sure
        // these moves get eliminated.
        // Also, disassembling with `--print-code` is useful when debugging.

        {
            // Generate a series of register pushes only.
            rt::object!(c = CodeGeneratorTester::construct(env, 0, 0));
            let instr = CodeGeneratorTester::create_tail_call(c, RETURN_ADDRESS_STACK_SLOT_COUNT + 4);
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(
                    instr,
                    GapPosition::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const r3.base.base,
                &raw const slot_0.base.base,
            );
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(
                    instr,
                    GapPosition::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const r2.base.base,
                &raw const slot_1.base.base,
            );
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(
                    instr,
                    GapPosition::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const r1.base.base,
                &raw const slot_2.base.base,
            );
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(
                    instr,
                    GapPosition::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const r0.base.base,
                &raw const slot_3.base.base,
            );
            CodeGeneratorTester::check_assemble_tail_call_gaps(
                c,
                instr,
                RETURN_ADDRESS_STACK_SLOT_COUNT + 4,
                CodeGeneratorTester::REGISTER_PUSH,
            );
            let code = DirectHandle::<Code>::from_handle(CodeGeneratorTester::finalize(c));
            if FlagValues::PRINT_CODE.to_bool() {
                print(code.deref().base.base);
            }
        }
        {
            // Generate a series of stack pushes only.
            rt::object!(c = CodeGeneratorTester::construct(env, 0, 0));
            let instr = CodeGeneratorTester::create_tail_call(c, RETURN_ADDRESS_STACK_SLOT_COUNT + 4);
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(
                    instr,
                    GapPosition::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const slot_minus_4.base.base,
                &raw const slot_0.base.base,
            );
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(
                    instr,
                    GapPosition::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const slot_minus_3.base.base,
                &raw const slot_1.base.base,
            );
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(
                    instr,
                    GapPosition::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const slot_minus_2.base.base,
                &raw const slot_2.base.base,
            );
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(
                    instr,
                    GapPosition::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const slot_minus_1.base.base,
                &raw const slot_3.base.base,
            );
            CodeGeneratorTester::check_assemble_tail_call_gaps(
                c,
                instr,
                RETURN_ADDRESS_STACK_SLOT_COUNT + 4,
                CodeGeneratorTester::STACK_SLOT_PUSH,
            );
            let code = DirectHandle::<Code>::from_handle(CodeGeneratorTester::finalize(c));
            if FlagValues::PRINT_CODE.to_bool() {
                print(code.deref().base.base);
            }
        }
        {
            // Generate a mix of stack and register pushes.
            rt::object!(c = CodeGeneratorTester::construct(env, 0, 0));
            let instr = CodeGeneratorTester::create_tail_call(c, RETURN_ADDRESS_STACK_SLOT_COUNT + 4);
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(
                    instr,
                    GapPosition::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const slot_minus_2.base.base,
                &raw const slot_0.base.base,
            );
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(
                    instr,
                    GapPosition::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const r1.base.base,
                &raw const slot_1.base.base,
            );
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(
                    instr,
                    GapPosition::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const slot_minus_1.base.base,
                &raw const slot_2.base.base,
            );
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(
                    instr,
                    GapPosition::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const r0.base.base,
                &raw const slot_3.base.base,
            );
            CodeGeneratorTester::check_assemble_tail_call_gaps(
                c,
                instr,
                RETURN_ADDRESS_STACK_SLOT_COUNT + 4,
                CodeGeneratorTester::SCALAR_PUSH,
            );
            let code = DirectHandle::<Code>::from_handle(CodeGeneratorTester::finalize(c));
            if FlagValues::PRINT_CODE.to_bool() {
                print(code.deref().base.base);
            }
        }
    }
}

pub static CODE_GENERATOR_TEST_ASSEMBLE_TAIL_CALL_GAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_assemble_tail_call_gap_test_test_info() {
    *CODE_GENERATOR_TEST_ASSEMBLE_TAIL_CALL_GAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeGeneratorTestAssembleTailCallGapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssembleTailCallGap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1545,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1545,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1545,
            ),
            UniquePtrCodeGeneratorTestAssembleTailCallGapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeGeneratorTestAssembleTailCallGapTest>>(TestFactoryImplVtable::<CodeGeneratorTestAssembleTailCallGapTest>::new_code_generator_test_assemble_tail_call_gap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Avoid slot 0 for architectures which use it store the return address.
pub const FIRST_SLOT: i32 = RETURN_ADDRESS_STACK_SLOT_COUNT;

impl CodeGeneratorTestAssembleTailCallGapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_GENERATOR_TEST_ASSEMBLE_TAIL_CALL_GAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestAssembleTailCallGapTestVtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTestAssembleTailCallGapTest),
    pub delete: unsafe fn(*mut CodeGeneratorTestAssembleTailCallGapTest),
    pub set_up: unsafe fn(*mut CodeGeneratorTestAssembleTailCallGapTest),
    pub tear_down: unsafe fn(*mut CodeGeneratorTestAssembleTailCallGapTest),
    pub test_body: unsafe fn(*mut CodeGeneratorTestAssembleTailCallGapTest),
    pub setup: unsafe fn(*mut CodeGeneratorTestAssembleTailCallGapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GENERATOR_TEST_ASSEMBLE_TAIL_CALL_GAP_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTestAssembleTailCallGapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTestAssembleTailCallGapTestVtable {
        destroy: CodeGeneratorTestAssembleTailCallGapTest::destroy,
        delete: |p0| unsafe {
            CodeGeneratorTestAssembleTailCallGapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGeneratorTestAssembleTailCallGapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestPopTempStackSlotsTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl CodeGeneratorTestPopTempStackSlotsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if SYSTEM_POINTER_SIZE == 8 && !test_simd128_moves() {
            return;
        }
        let two_slot_rep: MachineRepresentation =
            if SYSTEM_POINTER_SIZE == 8 { MachineRepresentation::Simd128 } else { MachineRepresentation::Float64 };
        rt::object!(env = TestEnvironment::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), LayoutMode::PreserveLayout));
        let state_in = TestEnvironment::generate_initial_state(env);
        // Test both a small number of temporary stack slots and a larger count whose
        // byte size exceeds 4095 and is not a multiple of 4096.
        {
            let mut t = rt::room!([i32; 2]);
            *(&raw mut t as *mut i32) = 4;
            *(&raw mut t as *mut i32).add(1) = 260;
            let range = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 2 };
            for num_cycles in rt::values(range.begin(), range.end()) {
                let scratch_slots = num_cycles.wrapping_mul(4);
                rt::object!(c = CodeGeneratorTester::construct(env, 0, scratch_slots));
                let moves = Zone::make::<ParallelMove>(
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                    ParallelMove::new(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    )),
                );
                for i in 0..num_cycles {
                    let base = CodeGeneratorTester::first_scratch_spill_slot(c).wrapping_add(i.wrapping_mul(4));
                    let pair_lo = AllocatedOperand::new(LocationKind::STACK_SLOT, two_slot_rep, base.wrapping_add(1));
                    let pair_hi = AllocatedOperand::new(LocationKind::STACK_SLOT, two_slot_rep, base.wrapping_add(3));
                    let slot_0 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Tagged, base);
                    let slot_1 = AllocatedOperand::new(
                        LocationKind::STACK_SLOT,
                        MachineRepresentation::Tagged,
                        base.wrapping_add(1),
                    );
                    let slot_2 = AllocatedOperand::new(
                        LocationKind::STACK_SLOT,
                        MachineRepresentation::Tagged,
                        base.wrapping_add(2),
                    );
                    let slot_3 = AllocatedOperand::new(
                        LocationKind::STACK_SLOT,
                        MachineRepresentation::Tagged,
                        base.wrapping_add(3),
                    );
                    ParallelMove::add_move(moves, &raw const pair_lo.base.base, &raw const pair_hi.base.base);
                    ParallelMove::add_move(moves, &raw const slot_2.base.base, &raw const slot_0.base.base);
                    ParallelMove::add_move(moves, &raw const slot_3.base.base, &raw const slot_1.base.base);
                }
                CodeGeneratorTester::check_assemble_moves(c, moves);
                let test = CodeGeneratorTester::finalize_for_executing(c);
                if FlagValues::PRINT_CODE.to_bool() {
                    print(test.deref().base.base);
                }
                let actual = TestEnvironment::run(env, test, state_in);
                TestEnvironment::check_state(env, actual, DirectHandle::<FixedArray>::from_handle(state_in));
            }
        }
    }
}

pub static CODE_GENERATOR_TEST_POP_TEMP_STACK_SLOTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_pop_temp_stack_slots_test_test_info() {
    *CODE_GENERATOR_TEST_POP_TEMP_STACK_SLOTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeGeneratorTestPopTempStackSlotsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PopTempStackSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1681,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1681,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1681,
            ),
            UniquePtrCodeGeneratorTestPopTempStackSlotsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeGeneratorTestPopTempStackSlotsTest>>(TestFactoryImplVtable::<CodeGeneratorTestPopTempStackSlotsTest>::new_code_generator_test_pop_temp_stack_slots_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTestPopTempStackSlotsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_GENERATOR_TEST_POP_TEMP_STACK_SLOTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestPopTempStackSlotsTestVtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTestPopTempStackSlotsTest),
    pub delete: unsafe fn(*mut CodeGeneratorTestPopTempStackSlotsTest),
    pub set_up: unsafe fn(*mut CodeGeneratorTestPopTempStackSlotsTest),
    pub tear_down: unsafe fn(*mut CodeGeneratorTestPopTempStackSlotsTest),
    pub test_body: unsafe fn(*mut CodeGeneratorTestPopTempStackSlotsTest),
    pub setup: unsafe fn(*mut CodeGeneratorTestPopTempStackSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GENERATOR_TEST_POP_TEMP_STACK_SLOTS_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTestPopTempStackSlotsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTestPopTempStackSlotsTestVtable {
        destroy: CodeGeneratorTestPopTempStackSlotsTest::destroy,
        delete: |p0| unsafe {
            CodeGeneratorTestPopTempStackSlotsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGeneratorTestPopTempStackSlotsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestTurboFanFrameSlotAlignmentTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl CodeGeneratorTestTurboFanFrameSlotAlignmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = TestEnvironment::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), LayoutMode::PreserveLayout));
        let isolate = TestEnvironment::main_isolate(env);
        let mut linkage = Linkage::new(TestEnvironment::test_descriptor(env));
        // Test both odd fixed headers (JSFunction = 5 slots, Stub = 3 slots)
        // and even fixed headers (CFunction = 2 slots, Wasm = 4 slots).
        {
            let mut t = rt::room!([i32; 4]);
            *(&raw mut t as *mut i32) = 2;
            *(&raw mut t as *mut i32).add(1) = 3;
            *(&raw mut t as *mut i32).add(2) = 4;
            *(&raw mut t as *mut i32).add(3) = 5;
            let range = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 4 };
            for fixed_slots in rt::values(range.begin(), range.end()) {
                {
                    rt::local!(t_2, [i32; 5]);
                    *(t_2 as *mut i32) = 0;
                    *(t_2 as *mut i32).add(1) = 1;
                    *(t_2 as *mut i32).add(2) = 2;
                    *(t_2 as *mut i32).add(3) = 3;
                    *(t_2 as *mut i32).add(4) = 4;
                    let range_2 = initializer_list::<i32> { __begin: t_2 as *const i32, __size: 5 };
                    for spill_slots in rt::values(range_2.begin(), range_2.end()) {
                        {
                            let mut t_3 = rt::room!([i32; 4]);
                            *(&raw mut t_3 as *mut i32) = 0;
                            *(&raw mut t_3 as *mut i32).add(1) = 1;
                            *(&raw mut t_3 as *mut i32).add(2) = 2;
                            *(&raw mut t_3 as *mut i32).add(3) = 3;
                            let range_3 = initializer_list::<i32> { __begin: &raw mut t_3 as *const i32, __size: 4 };
                            for return_slots in rt::values(range_3.begin(), range_3.end()) {
                                rt::object!(
                                    local_zone = Zone::construct(Isolate::allocator(isolate), c"TestBody".as_ptr())
                                );
                                rt::local!(frame = Frame::construct(fixed_slots, local_zone));
                                for _ in 0..spill_slots {
                                    Frame::allocate_spill_slot(frame, SYSTEM_POINTER_SIZE, 0, false);
                                }
                                Frame::ensure_return_slots(frame, return_slots);
                                rt::object!(
                                    info = OptimizedCompilationInfo::construct(
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"test".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData
                                        },
                                        local_zone,
                                        CodeKind::FOR_TESTING,
                                        builtin::NoBuiltinId
                                    )
                                );
                                rt::object!(
                                    codegen = CodeGenerator::construct(
                                        local_zone,
                                        frame,
                                        &raw mut linkage,
                                        TestEnvironment::instructions(env),
                                        info,
                                        isolate,
                                        optional::<OsrHelper>::new(),
                                        NO_SOURCE_POSITION,
                                        std::ptr::null_mut::<JumpOptimizationInfo>(),
                                        &AssemblerOptions::default(isolate),
                                        builtin::NoBuiltinId,
                                        0,
                                        0,
                                        std::ptr::null::<i8>()
                                    )
                                );
                                // finish_frame() has now run via CodeGenerator's constructor.
                                check_eq!(
                                    fixed_slots.wrapping_add(spill_slots).wrapping_add(return_slots),
                                    Frame::get_total_frame_slot_count(frame),
                                    c"fixed_slots + spill_slots + return_slots == frame.GetTotalFrameSlotCount()"
                                );
                                check_eq!(
                                    return_slots,
                                    Frame::get_return_slot_count(frame),
                                    c"return_slots == frame.GetReturnSlotCount()"
                                );
                                CodeGeneratorTester::assemble_construct_frame_for_test(codegen);
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static CODE_GENERATOR_TEST_TURBO_FAN_FRAME_SLOT_ALIGNMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_generator_test_turbo_fan_frame_slot_alignment_test_test_info() {
    *CODE_GENERATOR_TEST_TURBO_FAN_FRAME_SLOT_ALIGNMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeGeneratorTestTurboFanFrameSlotAlignmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TurboFanFrameSlotAlignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1730,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1730,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1730,
            ),
            UniquePtrCodeGeneratorTestTurboFanFrameSlotAlignmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeGeneratorTestTurboFanFrameSlotAlignmentTest>>(TestFactoryImplVtable::<CodeGeneratorTestTurboFanFrameSlotAlignmentTest>::new_code_generator_test_turbo_fan_frame_slot_alignment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTestTurboFanFrameSlotAlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_GENERATOR_TEST_TURBO_FAN_FRAME_SLOT_ALIGNMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestTurboFanFrameSlotAlignmentTestVtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTestTurboFanFrameSlotAlignmentTest),
    pub delete: unsafe fn(*mut CodeGeneratorTestTurboFanFrameSlotAlignmentTest),
    pub set_up: unsafe fn(*mut CodeGeneratorTestTurboFanFrameSlotAlignmentTest),
    pub tear_down: unsafe fn(*mut CodeGeneratorTestTurboFanFrameSlotAlignmentTest),
    pub test_body: unsafe fn(*mut CodeGeneratorTestTurboFanFrameSlotAlignmentTest),
    pub setup: unsafe fn(*mut CodeGeneratorTestTurboFanFrameSlotAlignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GENERATOR_TEST_TURBO_FAN_FRAME_SLOT_ALIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTestTurboFanFrameSlotAlignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTestTurboFanFrameSlotAlignmentTestVtable {
        destroy: CodeGeneratorTestTurboFanFrameSlotAlignmentTest::destroy,
        delete: |p0| unsafe {
            CodeGeneratorTestTurboFanFrameSlotAlignmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGeneratorTestTurboFanFrameSlotAlignmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveCycleMixedRepTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl CodeGeneratorTestGapMoveCycleMixedRepTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut run_cycle_check = CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure { this_: this };
        let run_cycle_test =
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_3 { run_cycle_check: &raw mut run_cycle_check };
        {
            rt::local!(t, [CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind; 6]);
            *(t as *mut CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind) =
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::RegDstWithStackTemp;
            *(t as *mut CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind).add(1) =
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::StackDstWithStackTemp;
            *(t as *mut CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind).add(2) =
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::StackDstWithScratchReg;
            *(t as *mut CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind).add(3) =
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedStackToStack;
            *(t as *mut CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind).add(4) =
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedStackToReg;
            *(t as *mut CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind).add(5) =
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedTwoMoveCycle;
            let range = initializer_list::<CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind> {
                __begin: t as *const CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind,
                __size: 6,
            };
            for kind in rt::values(range.begin(), range.end()) {
                // Narrower source to wider destination (f32 -> s128, f64 -> s128).
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_3::call(
                    &raw const run_cycle_test,
                    MachineRepresentation::Float32,
                    MachineRepresentation::Simd128,
                    kind,
                );
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_3::call(
                    &raw const run_cycle_test,
                    MachineRepresentation::Float64,
                    MachineRepresentation::Simd128,
                    kind,
                );
                // Wider source to narrower destination (s128 -> f32, s128 -> f64).
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_3::call(
                    &raw const run_cycle_test,
                    MachineRepresentation::Simd128,
                    MachineRepresentation::Float32,
                    kind,
                );
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_3::call(
                    &raw const run_cycle_test,
                    MachineRepresentation::Simd128,
                    MachineRepresentation::Float64,
                    kind,
                );
                // Same representation baseline (s128 -> s128).
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_3::call(
                    &raw const run_cycle_test,
                    MachineRepresentation::Simd128,
                    MachineRepresentation::Simd128,
                    kind,
                );
            }
        }
    }
}

pub static CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_REP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_gap_move_cycle_mixed_rep_test_test_info() {
    *CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_REP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeGeneratorTestGapMoveCycleMixedRepTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GapMoveCycleMixedRep".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1774,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1774,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1774,
            ),
            UniquePtrCodeGeneratorTestGapMoveCycleMixedRepTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeGeneratorTestGapMoveCycleMixedRepTest>>(TestFactoryImplVtable::<CodeGeneratorTestGapMoveCycleMixedRepTest>::new_code_generator_test_gap_move_cycle_mixed_rep_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind {
    RegDstWithStackTemp,
    StackDstWithStackTemp,
    StackDstWithScratchReg,
    MixedStackToStack,
    MixedStackToReg,
    MixedTwoMoveCycle,
}

pub const TEST_BODY_CANARY0: isize = 0x123456789ABCDEF0;

pub const TEST_BODY_CANARY1: isize = 0x23456789ABCDEF01;

pub const TEST_BODY_CANARY2: isize = 0x3456789ABCDEF012;

pub const TEST_BODY_PAYLOAD: isize = 0x5555555555555555;

pub const TEST_BODY_PAYLOAD2: isize = 0x6666666666666666;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure {
    pub this_: *mut CodeGeneratorTestGapMoveCycleMixedRepTest,
}

impl CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        src_rep: MachineRepresentation,
        dst_rep: MachineRepresentation,
        kind: CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind,
        check_slot_idx: i32,
    ) {
        let _handles = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            (*this).this_
                as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
        )));
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate((*this).this_ as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(local_zone = Zone::construct(Isolate::allocator(isolate), c"operator()".as_ptr()));
        let zone = local_zone;
        let mut sig_builder = SignatureBuilderMachineSignature::new(zone, 1, 0);
        SignatureBuilderMachineSignature::add_return(&raw mut sig_builder, MachineType::IntPtr());
        let desc = Linkage::get_simplified_c_descriptor(
            zone,
            SignatureBuilderMachineSignature::get(&raw const sig_builder),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        let mut linkage = Linkage::new(desc);
        let mut blocks = ZoneVector::<*mut InstructionBlock>::new(zone);
        let block = Zone::make_instruction_block(
            zone,
            zone,
            RpoNumber::from_int(0),
            RpoNumber::invalid(),
            RpoNumber::invalid(),
            RpoNumber::invalid(),
            false,
            false,
        );
        InstructionBlock::mark_needs_frame(block);
        InstructionBlock::mark_must_construct_frame(block);
        ZoneVector::<*mut InstructionBlock>::push_back(&raw mut blocks, &raw const block);
        rt::object!(sequence = InstructionSequence::construct(isolate, zone, &raw mut blocks));
        rt::local!(
            frame = Frame::construct(CallDescriptor::calculate_fixed_frame_size(desc, CodeKind::FOR_TESTING), zone)
        );
        // Bracket s1 and s2 with canary slots. Multi-slot stores grow toward
        // smaller slot indices (higher addresses), so an over-wide store into
        // narrow s2_dst overwrites pad_slot1.
        let s2_bytes = SYSTEM_POINTER_SIZE.max(element_size_in_bytes(dst_rep));
        let pad_slot0 = Frame::allocate_spill_slot(frame, SYSTEM_POINTER_SIZE, 0, false);
        let s1_index = Frame::allocate_spill_slot(frame, SIMD128_SIZE, 0, false);
        let pad_slot1 = Frame::allocate_spill_slot(frame, SYSTEM_POINTER_SIZE, 0, false);
        let s2_index = Frame::allocate_spill_slot(frame, s2_bytes, 0, false);
        let pad_slot2 = Frame::allocate_spill_slot(frame, SYSTEM_POINTER_SIZE, 0, false);
        let s1_slots = SIMD128_SIZE / SYSTEM_POINTER_SIZE;
        let s2_slots = s2_bytes / SYSTEM_POINTER_SIZE;
        let s1_hi_slot = s1_index.wrapping_sub(s1_slots).wrapping_add(1);
        let config = RegisterConfiguration::default();
        let allocated_regs = Zone::make_bit_vector(zone, RegisterConfiguration::num_general_registers(config), zone);
        let range = CallDescriptor::callee_saved_registers(desc);
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::<Register>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<Register>::deref(&raw mut begin);
            if RegisterConfiguration::is_allocatable_general_code(config, reg.base.code() as i32) {
                BitVector::add(allocated_regs, reg.base.code() as i32);
                break;
            }
            RegListBaseIterator::<Register>::inc(&raw mut begin);
        }
        Frame::set_allocated_registers(frame, allocated_regs);
        let allocated_double_regs =
            Zone::make_bit_vector(zone, RegisterConfiguration::num_double_registers(config), zone);
        BitVector::add(allocated_double_regs, RegisterConfiguration::get_allocatable_double_code(config, 0));
        BitVector::add(allocated_double_regs, RegisterConfiguration::get_allocatable_double_code(config, 1));
        Frame::set_allocated_double_registers(frame, allocated_double_regs);
        InstructionSequence::start_block(sequence, RpoNumber::from_int(0));
        let add_ptr_constant = CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_2 { sequence };
        let canary0_op = CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_2::call(
            &raw const add_ptr_constant,
            TEST_BODY_CANARY0,
        );
        let canary1_op = CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_2::call(
            &raw const add_ptr_constant,
            TEST_BODY_CANARY1,
        );
        let canary2_op = CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_2::call(
            &raw const add_ptr_constant,
            TEST_BODY_CANARY2,
        );
        let payload_op = CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_2::call(
            &raw const add_ptr_constant,
            TEST_BODY_PAYLOAD,
        );
        let payload2_op = CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_2::call(
            &raw const add_ptr_constant,
            TEST_BODY_PAYLOAD2,
        );
        let zero_fp_vreg = InstructionSequence::next_virtual_register(sequence);
        InstructionSequence::add_constant(sequence, zero_fp_vreg, Constant::from_f64(0.0));
        let fp0_s128 = AllocatedOperand::new(
            LocationKind::REGISTER,
            MachineRepresentation::Simd128,
            RegisterConfiguration::get_allocatable_double_code(config, 0),
        );
        let fp0_src = AllocatedOperand::new(
            LocationKind::REGISTER,
            src_rep,
            RegisterConfiguration::get_allocatable_double_code(config, 0),
        );
        let fp1_f64 = AllocatedOperand::new(
            LocationKind::REGISTER,
            MachineRepresentation::Float64,
            RegisterConfiguration::get_allocatable_double_code(config, 1),
        );
        let fp1_s128 = AllocatedOperand::new(
            LocationKind::REGISTER,
            MachineRepresentation::Simd128,
            RegisterConfiguration::get_allocatable_double_code(config, 1),
        );
        let fp1_dst = AllocatedOperand::new(
            LocationKind::REGISTER,
            dst_rep,
            RegisterConfiguration::get_allocatable_double_code(config, 1),
        );
        let s1_op = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, s1_index);
        let s2_dst = AllocatedOperand::new(LocationKind::STACK_SLOT, dst_rep, s2_index);
        let init_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
        let init_moves = Instruction::get_or_create_parallel_move(init_nop, GapPosition::START, zone);
        ParallelMove::add_move(
            init_moves,
            &raw const canary0_op.base,
            &AllocatedOperand::new(LocationKind::STACK_SLOT, MachineType::PointerRepresentation(), pad_slot0).base.base,
        );
        ParallelMove::add_move(
            init_moves,
            &raw const canary1_op.base,
            &AllocatedOperand::new(LocationKind::STACK_SLOT, MachineType::PointerRepresentation(), pad_slot1).base.base,
        );
        ParallelMove::add_move(
            init_moves,
            &raw const canary2_op.base,
            &AllocatedOperand::new(LocationKind::STACK_SLOT, MachineType::PointerRepresentation(), pad_slot2).base.base,
        );
        for i in 0..s1_slots {
            ParallelMove::add_move(
                init_moves,
                &raw const payload_op.base,
                &AllocatedOperand::new(
                    LocationKind::STACK_SLOT,
                    MachineType::PointerRepresentation(),
                    s1_index.wrapping_sub(i),
                )
                .base
                .base,
            );
        }
        for i in 0..s2_slots {
            ParallelMove::add_move(
                init_moves,
                &raw const payload2_op.base,
                &AllocatedOperand::new(
                    LocationKind::STACK_SLOT,
                    MachineType::PointerRepresentation(),
                    s2_index.wrapping_sub(i),
                )
                .base
                .base,
            );
        }
        ParallelMove::add_move(init_moves, &ConstantOperand::new(zero_fp_vreg).base, &raw const fp1_f64.base.base);
        let init_fp0 = Instruction::get_or_create_parallel_move(init_nop, GapPosition::END, zone);
        ParallelMove::add_move(init_fp0, &raw const s1_op.base.base, &raw const fp0_s128.base.base);
        InstructionSequence::add_instruction(sequence, init_nop);
        let cycle_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
        let cycle_moves = Instruction::get_or_create_parallel_move(cycle_nop, GapPosition::START, zone);
        match kind {
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::RegDstWithStackTemp => {
                ParallelMove::add_move(cycle_moves, &raw const s1_op.base.base, &raw const fp0_s128.base.base);
                ParallelMove::add_move(cycle_moves, &raw const s2_dst.base.base, &raw const s1_op.base.base);
                ParallelMove::add_move(cycle_moves, &raw const fp1_s128.base.base, &raw const s2_dst.base.base);
                ParallelMove::add_move(cycle_moves, &raw const fp0_src.base.base, &raw const fp1_dst.base.base);
            }
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::StackDstWithStackTemp => {
                ParallelMove::add_move(cycle_moves, &raw const s1_op.base.base, &raw const fp0_s128.base.base);
                ParallelMove::add_move(cycle_moves, &raw const s2_dst.base.base, &raw const s1_op.base.base);
                ParallelMove::add_move(cycle_moves, &raw const fp0_src.base.base, &raw const s2_dst.base.base);
            }
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::StackDstWithScratchReg => {
                ParallelMove::add_move(cycle_moves, &raw const fp1_s128.base.base, &raw const fp0_s128.base.base);
                ParallelMove::add_move(cycle_moves, &raw const s2_dst.base.base, &raw const fp1_s128.base.base);
                ParallelMove::add_move(cycle_moves, &raw const fp0_src.base.base, &raw const s2_dst.base.base);
            }
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedStackToStack => {
                ParallelMove::add_move(cycle_moves, &raw const s2_dst.base.base, &raw const fp0_s128.base.base);
                ParallelMove::add_move(cycle_moves, &raw const s1_op.base.base, &raw const s2_dst.base.base);
                ParallelMove::add_move(cycle_moves, &raw const fp0_src.base.base, &raw const s1_op.base.base);
            }
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedStackToReg => {
                ParallelMove::add_move(cycle_moves, &raw const s1_op.base.base, &raw const fp1_dst.base.base);
                ParallelMove::add_move(cycle_moves, &raw const fp0_src.base.base, &raw const s1_op.base.base);
                ParallelMove::add_move(cycle_moves, &raw const fp1_s128.base.base, &raw const fp0_s128.base.base);
            }
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedTwoMoveCycle => {
                ParallelMove::add_move(cycle_moves, &raw const s2_dst.base.base, &raw const fp0_src.base.base);
                ParallelMove::add_move(cycle_moves, &raw const fp0_src.base.base, &raw const s2_dst.base.base);
            }
        }
        if check_slot_idx == 3 {
            let spill_fp1 = Instruction::get_or_create_parallel_move(cycle_nop, GapPosition::END, zone);
            ParallelMove::add_move(spill_fp1, &raw const fp1_s128.base.base, &raw const s1_op.base.base);
        }
        InstructionSequence::add_instruction(sequence, cycle_nop);
        let checks: [pair<i32, isize>; 4] = [
            pair::<i32, isize>::with_u1(pad_slot0, TEST_BODY_CANARY0),
            pair::<i32, isize>::with_u1(pad_slot1, TEST_BODY_CANARY1),
            pair::<i32, isize>::with_u1(pad_slot2, TEST_BODY_CANARY2),
            pair::<i32, isize>::with_t1(s1_hi_slot, TEST_BODY_PAYLOAD),
        ];
        let pair { first: slot_to_read, second: expected_val } =
            *(&raw const checks as *const pair<i32, isize>).offset(check_slot_idx as isize);
        let mut ret_inputs: [InstructionOperand; 2] = [
            ImmediateOperand::new(ImmediateType::INLINE_INT32, 0).base,
            AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineType::PointerRepresentation(),
                RETURN_REGISTER0.base.code() as i32,
            )
            .base
            .base,
        ];
        let ret_instr = Instruction::make_with_output_count(
            zone,
            ArchOpcode::ArchRet as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            arraysize!(ret_inputs),
            &raw mut ret_inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        let pre_ret = Instruction::get_or_create_parallel_move(ret_instr, GapPosition::START, zone);
        ParallelMove::add_move(
            pre_ret,
            &AllocatedOperand::new(LocationKind::STACK_SLOT, MachineType::PointerRepresentation(), slot_to_read)
                .base
                .base,
            &AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineType::PointerRepresentation(),
                RETURN_REGISTER0.base.code() as i32,
            )
            .base
            .base,
        );
        InstructionSequence::add_instruction(sequence, ret_instr);
        InstructionSequence::end_block(sequence, RpoNumber::from_int(0));
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"gap_cycle_mixed_rep".as_ptr(),
                    __size: 19,
                    _of: std::marker::PhantomData
                },
                zone,
                CodeKind::FOR_TESTING,
                builtin::NoBuiltinId
            )
        );
        rt::object!(
            codegen = CodeGenerator::construct(
                zone,
                frame,
                &raw mut linkage,
                sequence,
                info,
                isolate,
                optional::<OsrHelper>::new(),
                NO_SOURCE_POSITION,
                std::ptr::null_mut::<JumpOptimizationInfo>(),
                &AssemblerOptions::default(isolate),
                builtin::NoBuiltinId,
                0,
                0,
                std::ptr::null::<i8>()
            )
        );
        CodeGenerator::assemble_code(codegen);
        let code = DirectHandle::<Code>::from_handle(CodeGenerator::finalize_code(codegen).to_handle_checked());
        let mut fn_ = <GeneratedCode_3<isize>>::from_code(isolate, code.deref());
        let _cmp = cmp_eq_impl_isize_isize(expected_val, <GeneratedCode_3<isize>>::call(&raw mut fn_));
        rt::check!(_cmp, v8_fatal, c"expected_val == fn.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_2 {
    pub sequence: *mut InstructionSequence,
}

impl CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: isize) -> ConstantOperand {
        let vreg = InstructionSequence::next_virtual_register((*this).sequence);
        InstructionSequence::add_constant((*this).sequence, vreg, Constant::new(val));
        ConstantOperand::new(vreg)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_3 {
    pub run_cycle_check: *mut CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure,
}

impl CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        src_rep: MachineRepresentation,
        dst_rep: MachineRepresentation,
        kind: CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind,
    ) {
        let check_fp1_upper =
            matches!(kind, CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedStackToReg)
                || (matches!(kind, CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::RegDstWithStackTemp)
                    && matches!(src_rep, MachineRepresentation::Simd128));
        let num_checks: i32 = if check_fp1_upper { 4 } else { 3 };
        for i in 0..num_checks {
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyClosure::call(
                (*this).run_cycle_check,
                src_rep,
                dst_rep,
                kind,
                i,
            );
        }
    }
}

impl CodeGeneratorTestGapMoveCycleMixedRepTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_REP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveCycleMixedRepTestVtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTestGapMoveCycleMixedRepTest),
    pub delete: unsafe fn(*mut CodeGeneratorTestGapMoveCycleMixedRepTest),
    pub set_up: unsafe fn(*mut CodeGeneratorTestGapMoveCycleMixedRepTest),
    pub tear_down: unsafe fn(*mut CodeGeneratorTestGapMoveCycleMixedRepTest),
    pub test_body: unsafe fn(*mut CodeGeneratorTestGapMoveCycleMixedRepTest),
    pub setup: unsafe fn(*mut CodeGeneratorTestGapMoveCycleMixedRepTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_REP_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTestGapMoveCycleMixedRepTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTestGapMoveCycleMixedRepTestVtable {
        destroy: CodeGeneratorTestGapMoveCycleMixedRepTest::destroy,
        delete: |p0| unsafe {
            CodeGeneratorTestGapMoveCycleMixedRepTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGeneratorTestGapMoveCycleMixedRepTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveCycleMixedGpRepTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl CodeGeneratorTestGapMoveCycleMixedGpRepTest {
    pub unsafe fn test_body(this: *mut Self) {
        let run_cycle_check = CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure_2 { this_: this };
        // Bit 31 set with zero upper 32 bits, to catch accidental sign-extension of
        // zero-extended 32-bit values moved into 64-bit destinations.
        {
            let mut t = rt::room!([CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind; 3]);
            *(&raw mut t as *mut CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind) =
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::RegToRegWithScratchReg;
            *(&raw mut t as *mut CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind).add(1) =
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::RegToRegWithStackTemp;
            *(&raw mut t as *mut CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind).add(2) =
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::StackToRegWithScratchReg;
            let range = initializer_list::<CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind> {
                __begin: &raw mut t as *const CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind,
                __size: 3,
            };
            for kind in rt::values(range.begin(), range.end()) {
                // 64-bit source to 32-bit destination must preserve upper 32 bits.
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure_2::call(
                    &raw const run_cycle_check,
                    MachineRepresentation::Word64,
                    MachineRepresentation::Word32,
                    kind,
                    FULL64_PAYLOAD,
                );
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure_2::call(
                    &raw const run_cycle_check,
                    MachineRepresentation::SandboxedPointer,
                    MachineRepresentation::Word32,
                    kind,
                    FULL64_PAYLOAD,
                );
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure_2::call(
                    &raw const run_cycle_check,
                    MachineRepresentation::Tagged,
                    MachineRepresentation::Word32,
                    kind,
                    FULL64_PAYLOAD,
                );
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure_2::call(
                    &raw const run_cycle_check,
                    MachineRepresentation::TaggedSigned,
                    MachineRepresentation::Word32,
                    kind,
                    FULL64_PAYLOAD,
                );
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure_2::call(
                    &raw const run_cycle_check,
                    MachineRepresentation::Word64,
                    MachineRepresentation::Compressed,
                    kind,
                    FULL64_PAYLOAD,
                );
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure_2::call(
                    &raw const run_cycle_check,
                    MachineRepresentation::Tagged,
                    MachineRepresentation::Compressed,
                    kind,
                    FULL64_PAYLOAD,
                );
                // 32-bit source holding a zero-extended 64-bit value to 64-bit destination.
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure_2::call(
                    &raw const run_cycle_check,
                    MachineRepresentation::Word32,
                    MachineRepresentation::Word64,
                    kind,
                    ZERO_EXTENDED32_PAYLOAD,
                );
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure_2::call(
                    &raw const run_cycle_check,
                    MachineRepresentation::Word32,
                    MachineRepresentation::Tagged,
                    kind,
                    ZERO_EXTENDED32_PAYLOAD,
                );
            }
        }
    }
}

pub static CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_GP_REP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_gap_move_cycle_mixed_gp_rep_test_test_info() {
    *CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_GP_REP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeGeneratorTestGapMoveCycleMixedGpRepTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GapMoveCycleMixedGpRep".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2048,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2048,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2048,
            ),
            UniquePtrCodeGeneratorTestGapMoveCycleMixedGpRepTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeGeneratorTestGapMoveCycleMixedGpRepTest>>(TestFactoryImplVtable::<CodeGeneratorTestGapMoveCycleMixedGpRepTest>::new_code_generator_test_gap_move_cycle_mixed_gp_rep_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind {
    RegToRegWithScratchReg,
    RegToRegWithStackTemp,
    StackToRegWithScratchReg,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure_2 {
    pub this_: *mut CodeGeneratorTestGapMoveCycleMixedGpRepTest,
}

impl CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        src_rep: MachineRepresentation,
        dst_rep: MachineRepresentation,
        kind: CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind,
        payload: usize,
    ) {
        let _handles = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            (*this).this_
                as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
        )));
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate((*this).this_ as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(local_zone = Zone::construct(Isolate::allocator(isolate), c"operator()".as_ptr()));
        let zone = local_zone;
        let mut sig_builder = SignatureBuilderMachineSignature::new(zone, 1, 0);
        SignatureBuilderMachineSignature::add_return(&raw mut sig_builder, MachineType::Uint64());
        let desc = Linkage::get_simplified_c_descriptor(
            zone,
            SignatureBuilderMachineSignature::get(&raw const sig_builder),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        let mut linkage = Linkage::new(desc);
        let mut blocks = ZoneVector::<*mut InstructionBlock>::new(zone);
        let block = Zone::make_instruction_block(
            zone,
            zone,
            RpoNumber::from_int(0),
            RpoNumber::invalid(),
            RpoNumber::invalid(),
            RpoNumber::invalid(),
            false,
            false,
        );
        InstructionBlock::mark_needs_frame(block);
        InstructionBlock::mark_must_construct_frame(block);
        ZoneVector::<*mut InstructionBlock>::push_back(&raw mut blocks, &raw const block);
        rt::object!(sequence = InstructionSequence::construct(isolate, zone, &raw mut blocks));
        rt::local!(
            frame = Frame::construct(CallDescriptor::calculate_fixed_frame_size(desc, CodeKind::FOR_TESTING), zone)
        );
        let s0_index = Frame::allocate_spill_slot(frame, SYSTEM_POINTER_SIZE, 0, false);
        let s1_index = Frame::allocate_spill_slot(frame, SYSTEM_POINTER_SIZE, 0, false);
        let config = RegisterConfiguration::default();
        let mut r0_code: i32 = -1;
        let mut r1_code: i32 = -1;
        for i in 0..RegisterConfiguration::num_allocatable_general_registers(config) {
            let code = RegisterConfiguration::get_allocatable_general_code(config, i);
            if code == RETURN_REGISTER0.base.code() as i32 {
                continue;
            }
            if r0_code == -1 {
                r0_code = code;
            } else {
                r1_code = code;
                break;
            }
        }
        check_ne!(r0_code, -1, c"r0_code != -1");
        check_ne!(r1_code, -1, c"r1_code != -1");
        let allocated_regs = Zone::make_bit_vector(zone, RegisterConfiguration::num_general_registers(config), zone);
        BitVector::add(allocated_regs, r0_code);
        BitVector::add(allocated_regs, r1_code);
        let range = CallDescriptor::callee_saved_registers(desc);
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::<Register>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<Register>::deref(&raw mut begin);
            if RegisterConfiguration::is_allocatable_general_code(config, reg.base.code() as i32) {
                BitVector::add(allocated_regs, reg.base.code() as i32);
                break;
            }
            RegListBaseIterator::<Register>::inc(&raw mut begin);
        }
        Frame::set_allocated_registers(frame, allocated_regs);
        Frame::set_allocated_double_registers(
            frame,
            Zone::make_bit_vector(zone, RegisterConfiguration::num_double_registers(config), zone),
        );
        InstructionSequence::start_block(sequence, RpoNumber::from_int(0));
        let add_u64_constant = CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure { sequence };
        let payload_op =
            CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure::call(&raw const add_u64_constant, payload);
        let other0_op = CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure::call(
            &raw const add_u64_constant,
            0x1122334455667788,
        );
        let other1_op = CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure::call(
            &raw const add_u64_constant,
            0x99AABBCCDDEEFF00,
        );
        let other2_op = CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure::call(
            &raw const add_u64_constant,
            0x2468ACE013579BDF,
        );
        let r0_w64 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word64, r0_code);
        let r0_src = AllocatedOperand::new(LocationKind::REGISTER, src_rep, r0_code);
        let r1_w64 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word64, r1_code);
        let r1_dst = AllocatedOperand::new(LocationKind::REGISTER, dst_rep, r1_code);
        let s0_w64 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word64, s0_index);
        let s0_src = AllocatedOperand::new(LocationKind::STACK_SLOT, src_rep, s0_index);
        let s1_w64 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word64, s1_index);
        let init_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
        let init_moves = Instruction::get_or_create_parallel_move(init_nop, GapPosition::START, zone);
        if matches!(kind, CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::StackToRegWithScratchReg) {
            ParallelMove::add_move(init_moves, &raw const payload_op.base, &raw const s0_w64.base.base);
            ParallelMove::add_move(init_moves, &raw const other0_op.base, &raw const r0_w64.base.base);
        } else {
            ParallelMove::add_move(init_moves, &raw const payload_op.base, &raw const r0_w64.base.base);
            ParallelMove::add_move(init_moves, &raw const other0_op.base, &raw const s0_w64.base.base);
        }
        ParallelMove::add_move(init_moves, &raw const other1_op.base, &raw const r1_w64.base.base);
        ParallelMove::add_move(init_moves, &raw const other2_op.base, &raw const s1_w64.base.base);
        InstructionSequence::add_instruction(sequence, init_nop);
        let cycle_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
        let cycle_moves = Instruction::get_or_create_parallel_move(cycle_nop, GapPosition::START, zone);
        // Order each cycle so that the mixed-width move into r1_dst is the direct
        // blocker of cycle_moves[0] and therefore becomes cycle.back() in
        // GapResolver::perform_cycle.
        match kind {
            CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::RegToRegWithScratchReg => {
                ParallelMove::add_move(cycle_moves, &raw const r1_w64.base.base, &raw const r0_w64.base.base);
                ParallelMove::add_move(cycle_moves, &raw const r0_src.base.base, &raw const r1_dst.base.base);
            }
            CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::RegToRegWithStackTemp => {
                ParallelMove::add_move(cycle_moves, &raw const s1_w64.base.base, &raw const r0_w64.base.base);
                ParallelMove::add_move(cycle_moves, &raw const s0_w64.base.base, &raw const s1_w64.base.base);
                ParallelMove::add_move(cycle_moves, &raw const r1_w64.base.base, &raw const s0_w64.base.base);
                ParallelMove::add_move(cycle_moves, &raw const r0_src.base.base, &raw const r1_dst.base.base);
            }
            CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::StackToRegWithScratchReg => {
                ParallelMove::add_move(cycle_moves, &raw const r1_w64.base.base, &raw const s0_w64.base.base);
                ParallelMove::add_move(cycle_moves, &raw const s0_src.base.base, &raw const r1_dst.base.base);
            }
        }
        InstructionSequence::add_instruction(sequence, cycle_nop);
        let mut ret_inputs: [InstructionOperand; 2] = [
            ImmediateOperand::new(ImmediateType::INLINE_INT32, 0).base,
            AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineRepresentation::Word64,
                RETURN_REGISTER0.base.code() as i32,
            )
            .base
            .base,
        ];
        let ret_instr = Instruction::make_with_output_count(
            zone,
            ArchOpcode::ArchRet as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            arraysize!(ret_inputs),
            &raw mut ret_inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        let pre_ret = Instruction::get_or_create_parallel_move(ret_instr, GapPosition::START, zone);
        ParallelMove::add_move(
            pre_ret,
            &raw const r1_w64.base.base,
            &AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineRepresentation::Word64,
                RETURN_REGISTER0.base.code() as i32,
            )
            .base
            .base,
        );
        InstructionSequence::add_instruction(sequence, ret_instr);
        InstructionSequence::end_block(sequence, RpoNumber::from_int(0));
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"gap_cycle_mixed_gp_rep".as_ptr(),
                    __size: 22,
                    _of: std::marker::PhantomData
                },
                zone,
                CodeKind::FOR_TESTING,
                builtin::NoBuiltinId
            )
        );
        rt::object!(
            codegen = CodeGenerator::construct(
                zone,
                frame,
                &raw mut linkage,
                sequence,
                info,
                isolate,
                optional::<OsrHelper>::new(),
                NO_SOURCE_POSITION,
                std::ptr::null_mut::<JumpOptimizationInfo>(),
                &AssemblerOptions::default(isolate),
                builtin::NoBuiltinId,
                0,
                0,
                std::ptr::null::<i8>()
            )
        );
        CodeGenerator::assemble_code(codegen);
        let code = DirectHandle::<Code>::from_handle(CodeGenerator::finalize_code(codegen).to_handle_checked());
        let mut fn_ = <GeneratedCode_3<usize>>::from_code(isolate, code.deref());
        check_eq_3!(payload, <GeneratedCode_3<usize>>::call(&raw mut fn_), c"payload == fn.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure {
    pub sequence: *mut InstructionSequence,
}

impl CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, val: usize) -> ConstantOperand {
        let vreg = InstructionSequence::next_virtual_register((*this).sequence);
        InstructionSequence::add_constant((*this).sequence, vreg, Constant::new(val as isize));
        ConstantOperand::new(vreg)
    }
}

pub const FULL64_PAYLOAD: usize = 0x7123456789ABCDEF;

/// Bit 31 set with zero upper 32 bits, to catch accidental sign-extension of
/// zero-extended 32-bit values moved into 64-bit destinations.
pub const ZERO_EXTENDED32_PAYLOAD: usize = 0x0000000089ABCDEF;

impl CodeGeneratorTestGapMoveCycleMixedGpRepTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_GP_REP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveCycleMixedGpRepTestVtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTestGapMoveCycleMixedGpRepTest),
    pub delete: unsafe fn(*mut CodeGeneratorTestGapMoveCycleMixedGpRepTest),
    pub set_up: unsafe fn(*mut CodeGeneratorTestGapMoveCycleMixedGpRepTest),
    pub tear_down: unsafe fn(*mut CodeGeneratorTestGapMoveCycleMixedGpRepTest),
    pub test_body: unsafe fn(*mut CodeGeneratorTestGapMoveCycleMixedGpRepTest),
    pub setup: unsafe fn(*mut CodeGeneratorTestGapMoveCycleMixedGpRepTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_GP_REP_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTestGapMoveCycleMixedGpRepTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTestGapMoveCycleMixedGpRepTestVtable {
        destroy: CodeGeneratorTestGapMoveCycleMixedGpRepTest::destroy,
        delete: |p0| unsafe {
            CodeGeneratorTestGapMoveCycleMixedGpRepTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGeneratorTestGapMoveCycleMixedGpRepTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub const GAP_TEMP_VAL0: usize = 0x4004000011111111;

pub const GAP_TEMP_VAL1: usize = 0x4010000022222222;

pub const GAP_TEMP_VAL2: usize = 0x4018000033333333;

pub const GAP_TEMP_VAL3: usize = 0x4020000044444444;

/// Shared harness for regression tests verifying that GapResolver temporary
/// stack slots pushed while SP differs dynamically from FP are addressed via SP.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapMoveTempSlotHarness {
    pub isolate: *mut Isolate,
    pub handles: HandleScope,
    pub zone: Zone,
    pub desc: *mut CallDescriptor,
    pub linkage: Linkage,
    pub blocks: ZoneVector<*mut InstructionBlock>,
    pub sequence: InstructionSequence,
    pub frame: Frame,
    pub config: *const RegisterConfiguration,
    pub allocated_regs: *mut BitVector,
    pub allocated_double_regs: *mut BitVector,
    /// 4 contiguous pointer-sized slots for the multi-cycle bailout pattern.
    pub multi_base: i32,
    pub pair_lo: AllocatedOperand,
    pub pair_hi: AllocatedOperand,
    pub slot0: AllocatedOperand,
    pub slot1: AllocatedOperand,
    pub slot2: AllocatedOperand,
    pub slot3: AllocatedOperand,
}

impl GapMoveTempSlotHarness {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InstructionSequence::destroy(&raw mut (*this).sequence);
        Zone::destroy(&raw mut (*this).zone);
        HandleScope::destroy(&raw mut (*this).handles);
    }

    #[inline]
    pub unsafe fn create_descriptor(zone: *mut Zone) -> *mut CallDescriptor {
        let mut sig_builder = SignatureBuilderMachineSignature::new(zone, 1, 0);
        SignatureBuilderMachineSignature::add_return(&raw mut sig_builder, MachineType::IntPtr());
        Linkage::get_simplified_c_descriptor(
            zone,
            SignatureBuilderMachineSignature::get(&raw const sig_builder),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        )
    }

    #[inline]
    pub unsafe fn create_blocks(ret: *mut ZoneVector<*mut InstructionBlock>, zone: *mut Zone) {
        *ret = ZoneVector::<*mut InstructionBlock>::new(zone);
        let block = Zone::make_instruction_block(
            zone,
            zone,
            RpoNumber::from_int(0),
            RpoNumber::invalid(),
            RpoNumber::invalid(),
            RpoNumber::invalid(),
            false,
            false,
        );
        InstructionBlock::mark_needs_frame(block);
        InstructionBlock::mark_must_construct_frame(block);
        ZoneVector::<*mut InstructionBlock>::push_back(ret, &raw const block);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, invalidates_sp: bool) {
        (*this).isolate = isolate;
        (*this).handles = HandleScope::new(isolate);
        Zone::construct(&raw mut (*this).zone, Isolate::allocator(isolate), c"GapMoveTempSlotHarness".as_ptr());
        (*this).desc = Self::create_descriptor(&raw mut (*this).zone);
        (*this).linkage = Linkage::new((*this).desc);
        Self::create_blocks(&raw mut (*this).blocks, &raw mut (*this).zone);
        InstructionSequence::construct(
            &raw mut (*this).sequence,
            isolate,
            &raw mut (*this).zone,
            &raw mut (*this).blocks,
        );
        Frame::construct(
            &raw mut (*this).frame,
            CallDescriptor::calculate_fixed_frame_size((*this).desc, CodeKind::FOR_TESTING),
            &raw mut (*this).zone,
        );
        (*this).config = RegisterConfiguration::default();
        (*this).allocated_regs = Zone::make_bit_vector(
            &raw mut (*this).zone,
            RegisterConfiguration::num_general_registers((*this).config),
            &raw mut (*this).zone,
        );
        (*this).allocated_double_regs = Zone::make_bit_vector(
            &raw mut (*this).zone,
            RegisterConfiguration::num_double_registers((*this).config),
            &raw mut (*this).zone,
        );
        (*this).multi_base =
            Frame::allocate_spill_slot(&raw mut (*this).frame, 4 * SYSTEM_POINTER_SIZE, SIMD128_SIZE, false)
                .wrapping_sub(3);
        (*this).pair_lo = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            if SYSTEM_POINTER_SIZE == 8 { MachineRepresentation::Simd128 } else { MachineRepresentation::Float64 },
            (*this).multi_base.wrapping_add(1),
        );
        (*this).pair_hi = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            if SYSTEM_POINTER_SIZE == 8 { MachineRepresentation::Simd128 } else { MachineRepresentation::Float64 },
            (*this).multi_base.wrapping_add(3),
        );
        (*this).slot0 =
            AllocatedOperand::new(LocationKind::STACK_SLOT, MachineType::PointerRepresentation(), (*this).multi_base);
        (*this).slot1 = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            MachineType::PointerRepresentation(),
            (*this).multi_base.wrapping_add(1),
        );
        (*this).slot2 = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            MachineType::PointerRepresentation(),
            (*this).multi_base.wrapping_add(2),
        );
        (*this).slot3 = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            MachineType::PointerRepresentation(),
            (*this).multi_base.wrapping_add(3),
        );
        if invalidates_sp {
            Frame::set_invalidates_sp(&raw mut (*this).frame);
        }
        InstructionSequence::start_block(&raw mut (*this).sequence, RpoNumber::from_int(0));
    }

    #[inline]
    pub unsafe fn add_ptr_constant(this: *mut Self, val: isize) -> ConstantOperand {
        let vreg = InstructionSequence::next_virtual_register(&raw mut (*this).sequence);
        InstructionSequence::add_constant(&raw mut (*this).sequence, vreg, Constant::new(val));
        ConstantOperand::new(vreg)
    }

    #[inline]
    pub unsafe fn init_multi_slots(this: *mut Self, moves: *mut ParallelMove) {
        ParallelMove::add_move(
            moves,
            &Self::add_ptr_constant(this, GAP_TEMP_VAL0 as isize).base,
            &raw const (*this).slot0.base.base,
        );
        ParallelMove::add_move(
            moves,
            &Self::add_ptr_constant(this, GAP_TEMP_VAL1 as isize).base,
            &raw const (*this).slot1.base.base,
        );
        ParallelMove::add_move(
            moves,
            &Self::add_ptr_constant(this, GAP_TEMP_VAL2 as isize).base,
            &raw const (*this).slot2.base.base,
        );
        ParallelMove::add_move(
            moves,
            &Self::add_ptr_constant(this, GAP_TEMP_VAL3 as isize).base,
            &raw const (*this).slot3.base.base,
        );
    }

    /// Multi-cycle parallel move where slot2 -> slot0 is shared by two cycles,
    /// forcing GapResolver::perform_move to Push(slot2) and later read the returned
    /// scratch operand via assemble_move.
    #[inline]
    pub unsafe fn add_multi_cycle_moves(this: *const Self, gap: *mut ParallelMove) {
        ParallelMove::add_move(gap, &raw const (*this).slot2.base.base, &raw const (*this).slot0.base.base);
        ParallelMove::add_move(gap, &raw const (*this).pair_lo.base.base, &raw const (*this).pair_hi.base.base);
        ParallelMove::add_move(gap, &raw const (*this).slot0.base.base, &raw const (*this).slot1.base.base);
    }

    #[inline]
    pub unsafe fn multi_cycle_check(this: *const Self, check_idx: i32) -> pair<i32, isize> {
        let checks: [pair<i32, isize>; 4] = [
            pair::<i32, isize>::with_u1((*this).multi_base, GAP_TEMP_VAL2 as isize),
            pair::<i32, isize>::with_u1((*this).multi_base.wrapping_add(1), GAP_TEMP_VAL0 as isize),
            pair::<i32, isize>::with_u1((*this).multi_base.wrapping_add(2), GAP_TEMP_VAL0 as isize),
            pair::<i32, isize>::with_u1((*this).multi_base.wrapping_add(3), GAP_TEMP_VAL1 as isize),
        ];
        *(&raw const checks as *const pair<i32, isize>).offset(check_idx as isize)
    }

    #[inline]
    pub unsafe fn finalize_and_run(this: *mut Self, name: *const i8, read_slot: i32, expected: isize) {
        Frame::set_allocated_registers(&raw mut (*this).frame, (*this).allocated_regs);
        Frame::set_allocated_double_registers(&raw mut (*this).frame, (*this).allocated_double_regs);
        let mut ret_inputs: [InstructionOperand; 2] = [
            ImmediateOperand::new(ImmediateType::INLINE_INT32, 0).base,
            AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineType::PointerRepresentation(),
                RETURN_REGISTER0.base.code() as i32,
            )
            .base
            .base,
        ];
        let ret_instr = Instruction::make_with_output_count(
            &raw mut (*this).zone,
            ArchOpcode::ArchRet as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            arraysize!(ret_inputs),
            &raw mut ret_inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        ParallelMove::add_move(
            Instruction::get_or_create_parallel_move(ret_instr, GapPosition::START, &raw mut (*this).zone),
            &AllocatedOperand::new(LocationKind::STACK_SLOT, MachineType::PointerRepresentation(), read_slot).base.base,
            &AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineType::PointerRepresentation(),
                RETURN_REGISTER0.base.code() as i32,
            )
            .base
            .base,
        );
        InstructionSequence::add_instruction(&raw mut (*this).sequence, ret_instr);
        InstructionSequence::end_block(&raw mut (*this).sequence, RpoNumber::from_int(0));
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                basic_string_view::<i8, CharTraitsI8>::from_s(name),
                &raw mut (*this).zone,
                CodeKind::FOR_TESTING,
                builtin::NoBuiltinId
            )
        );
        rt::object!(
            codegen = CodeGenerator::construct(
                &raw mut (*this).zone,
                &raw mut (*this).frame,
                &raw mut (*this).linkage,
                &raw mut (*this).sequence,
                info,
                (*this).isolate,
                optional::<OsrHelper>::new(),
                NO_SOURCE_POSITION,
                std::ptr::null_mut::<JumpOptimizationInfo>(),
                &AssemblerOptions::default((*this).isolate),
                builtin::NoBuiltinId,
                0,
                0,
                std::ptr::null::<i8>()
            )
        );
        CodeGenerator::assemble_code(codegen);
        let code = DirectHandle::<Code>::from_handle(CodeGenerator::finalize_code(codegen).to_handle_checked());
        let mut fn_ = <GeneratedCode_3<isize>>::from_code((*this).isolate, code.deref());
        let _cmp = cmp_eq_impl_isize_isize(expected, <GeneratedCode_3<isize>>::call(&raw mut fn_));
        rt::check!(_cmp, v8_fatal, c"expected == fn.Call()");
    }
}

impl rt::Destroy for GapMoveTempSlotHarness {
    #[inline(always)]
    unsafe fn destroy(this: *mut GapMoveTempSlotHarness) { GapMoveTempSlotHarness::destroy(this) }
}

pub unsafe fn no_op_c_function() -> isize { 0 }

/// Regression test for https://crbug.com/592265138: GapResolver temporary stack
/// slots pushed between ArchPrepareCallCFunction (which dynamically aligns SP
/// without updating sp_delta) and ArchCallCFunction must be addressed
/// SP-relatively, not FP-relatively (which would alias the saved SP or C stack
/// arguments).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let run_check =
            CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_2 { this_: this };
        {
            let mut t = rt::room!([bool; 2]);
            *(&raw mut t as *mut bool) = false;
            *(&raw mut t as *mut bool).add(1) = true;
            let range = initializer_list::<bool> { __begin: &raw mut t as *const bool, __size: 2 };
            for extra_pad_slot in rt::values(range.begin(), range.end()) {
                {
                    let mut t_2 = rt::room!([i32; 2]);
                    *(&raw mut t_2 as *mut i32) = 1;
                    *(&raw mut t_2 as *mut i32).add(1) = 7;
                    let range_2 = initializer_list::<i32> { __begin: &raw mut t_2 as *const i32, __size: 2 };
                    for num_c_params in rt::values(range_2.begin(), range_2.end()) {
                        // Include Simd128 alongside Float64: on ARM with VFP32DREGS, two
                        // scratch D registers are available so Float64 cycles still fit in a
                        // scratch register, whereas Simd128 exhausts the single scratch Q
                        // register and exercises the sub sp / assemble_move Push()/Pop() paths.
                        {
                            let mut t_3 = rt::room!([MachineRepresentation; 2]);
                            *(&raw mut t_3 as *mut MachineRepresentation) = MachineRepresentation::Float64;
                            *(&raw mut t_3 as *mut MachineRepresentation).add(1) = MachineRepresentation::Simd128;
                            let range_3 = initializer_list::<MachineRepresentation> {
                                __begin: &raw mut t_3 as *const MachineRepresentation,
                                __size: 2,
                            };
                            for fp_rep in rt::values(range_3.begin(), range_3.end()) {
                                if matches!(fp_rep, MachineRepresentation::Simd128) && !test_simd128_moves() {
                                    continue;
                                }
                                {
                                    let mut t_4 = rt::room!([i32; 2]);
                                    *(&raw mut t_4 as *mut i32) = 0;
                                    *(&raw mut t_4 as *mut i32).add(1) = 1;
                                    let range_4 =
                                        initializer_list::<i32> { __begin: &raw mut t_4 as *const i32, __size: 2 };
                                    for i in rt::values(range_4.begin(), range_4.end()) {
                                        CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_2::call(&raw const run_check, TestBodyPattern::PushFpRegPopFpSlot, fp_rep, extra_pad_slot, num_c_params, i);
                                    }
                                }
                                {
                                    let mut t_4 = rt::room!([i32; 3]);
                                    *(&raw mut t_4 as *mut i32) = 0;
                                    *(&raw mut t_4 as *mut i32).add(1) = 1;
                                    *(&raw mut t_4 as *mut i32).add(2) = 2;
                                    let range_4 =
                                        initializer_list::<i32> { __begin: &raw mut t_4 as *const i32, __size: 3 };
                                    for i in rt::values(range_4.begin(), range_4.end()) {
                                        CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_2::call(&raw const run_check, TestBodyPattern::PushFpSlotPopFpReg, fp_rep, extra_pad_slot, num_c_params, i);
                                    }
                                }
                            }
                        }
                        if SYSTEM_POINTER_SIZE != 8 || test_simd128_moves() {
                            {
                                let mut t_3 = rt::room!([i32; 4]);
                                *(&raw mut t_3 as *mut i32) = 0;
                                *(&raw mut t_3 as *mut i32).add(1) = 1;
                                *(&raw mut t_3 as *mut i32).add(2) = 2;
                                *(&raw mut t_3 as *mut i32).add(3) = 3;
                                let range_3 =
                                    initializer_list::<i32> { __begin: &raw mut t_3 as *const i32, __size: 4 };
                                for i in rt::values(range_3.begin(), range_3.end()) {
                                    CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_2::call(&raw const run_check, TestBodyPattern::MultiCycleBailout, MachineRepresentation::Float64, extra_pad_slot, num_c_params, i);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_PREPARE_CALL_C_FUNCTION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_gap_move_temp_stack_slot_after_prepare_call_c_function_test_test_info() {
    *CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_PREPARE_CALL_C_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GapMoveTempStackSlotAfterPrepareCallCFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2406,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2406,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2406,
            ),
            UniquePtrCodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest>>(TestFactoryImplVtable::<CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest>::new_code_generator_test_gap_move_temp_stack_slot_after_prepare_call_c_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestBodyPattern {
    PushFpRegPopFpSlot,
    PushFpSlotPopFpReg,
    MultiCycleBailout,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_2 {
    pub this_: *mut CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest,
}

impl CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut pattern: TestBodyPattern,
        fp_rep: MachineRepresentation,
        extra_pad_slot: bool,
        num_c_params: i32,
        mut check_idx: i32,
    ) {
        rt::object!(h = GapMoveTempSlotHarness::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate((*this).this_ as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), /* invalidates_sp= */ false));
        let mut zone = &raw mut (*h).zone;
        let fp_size = element_size_in_bytes(fp_rep);
        let fp_slots = fp_size / SYSTEM_POINTER_SIZE;
        let s0_slot = Frame::allocate_spill_slot(&raw mut (*h).frame, fp_size, 0, false);
        let mut s1_slot = Frame::allocate_spill_slot(&raw mut (*h).frame, fp_size, 0, false);
        let mut s2_slot = Frame::allocate_spill_slot(&raw mut (*h).frame, fp_size, 0, false);
        let mut s3_slot = Frame::allocate_spill_slot(&raw mut (*h).frame, fp_size, 0, false);
        // Allocate extra_pad_slot after all aligned spill slots (and past any
        // alignment holes left in AlignedSlotAllocator) so it genuinely flips the
        // frame's slot-count parity before prepare_call_c_function.
        if extra_pad_slot {
            let slots_before = Frame::get_total_frame_slot_count(&raw const (*h).frame);
            while Frame::get_total_frame_slot_count(&raw const (*h).frame) == slots_before {
                Frame::allocate_spill_slot(&raw mut (*h).frame, SYSTEM_POINTER_SIZE, 0, false);
            }
            check_eq!(
                Frame::get_total_frame_slot_count(&raw const (*h).frame),
                slots_before.wrapping_add(1),
                c"h.frame.GetTotalFrameSlotCount() == slots_before + 1"
            );
        }
        let fp0_code: i32 = if matches!(fp_rep, MachineRepresentation::Simd128) {
            RegisterConfiguration::get_allocatable_simd128_code((*h).config, 0)
        } else {
            RegisterConfiguration::get_allocatable_double_code((*h).config, 0)
        };
        BitVector::add((*h).allocated_double_regs, RegisterConfiguration::get_allocatable_double_code((*h).config, 0));
        let mut callee_op = InstructionSequence::add_immediate(
            &raw mut (*h).sequence,
            &Constant::from_external_reference(ExternalReference::create_usize(
                rt::fn_address(no_op_c_function as unsafe fn() -> isize),
                ExternalReferenceType::BUILTIN_CALL,
            )),
        );
        let fp0 = AllocatedOperand::new(LocationKind::REGISTER, fp_rep, fp0_code);
        let s0 = AllocatedOperand::new(LocationKind::STACK_SLOT, fp_rep, s0_slot);
        let s1 = AllocatedOperand::new(LocationKind::STACK_SLOT, fp_rep, s1_slot);
        let s2 = AllocatedOperand::new(LocationKind::STACK_SLOT, fp_rep, s2_slot);
        let s3 = AllocatedOperand::new(LocationKind::STACK_SLOT, fp_rep, s3_slot);
        // Initialize every pointer-sized sub-slot of s0..s3, then load fp0 from s0
        // in the END gap so both kFloat64 and Simd128 work uniformly.
        let init_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
        let mut init_moves = Instruction::get_or_create_parallel_move(init_nop, GapPosition::START, zone);
        let init_fp_slot = CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure {
            fp_slots: &raw const fp_slots,
            init_moves: &raw mut init_moves,
            h,
        };
        CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure::call(
            &raw const init_fp_slot,
            s0_slot,
            GAP_TEMP_VAL0,
        );
        CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure::call(
            &raw const init_fp_slot,
            s1_slot,
            GAP_TEMP_VAL1,
        );
        CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure::call(
            &raw const init_fp_slot,
            s2_slot,
            GAP_TEMP_VAL2,
        );
        CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure::call(
            &raw const init_fp_slot,
            s3_slot,
            0,
        );
        GapMoveTempSlotHarness::init_multi_slots(h, init_moves);
        ParallelMove::add_move(
            Instruction::get_or_create_parallel_move(init_nop, GapPosition::END, zone),
            &raw const s0.base.base,
            &raw const fp0.base.base,
        );
        InstructionSequence::add_instruction(&raw mut (*h).sequence, init_nop);
        let emit_prepare_call_c = CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_3 {
            h,
            zone: &raw mut zone,
        };
        let create_call_c = CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_4 {
            callee_op: &raw mut callee_op,
            zone: &raw mut zone,
        };
        CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_3::call(
            &raw const emit_prepare_call_c,
            num_c_params,
        );
        let call1 = CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_4::call(
            &raw const create_call_c,
            num_c_params,
        );
        if matches!(pattern, TestBodyPattern::PushFpSlotPopFpReg) {
            // Spill fp0 in the END gap before call_c_function clobbers caller-saved
            // FP registers.
            let cycle_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
            let gap = Instruction::get_or_create_parallel_move(cycle_nop, GapPosition::START, zone);
            ParallelMove::add_move(gap, &raw const s2.base.base, &raw const s1.base.base);
            ParallelMove::add_move(gap, &raw const s1.base.base, &raw const fp0.base.base);
            ParallelMove::add_move(gap, &raw const fp0.base.base, &raw const s2.base.base);
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(cycle_nop, GapPosition::END, zone),
                &raw const fp0.base.base,
                &raw const s3.base.base,
            );
            InstructionSequence::add_instruction(&raw mut (*h).sequence, cycle_nop);
        } else if matches!(pattern, TestBodyPattern::PushFpRegPopFpSlot) {
            let gap = Instruction::get_or_create_parallel_move(call1, GapPosition::START, zone);
            ParallelMove::add_move(gap, &raw const s1.base.base, &raw const fp0.base.base);
            ParallelMove::add_move(gap, &raw const fp0.base.base, &raw const s2.base.base);
            ParallelMove::add_move(gap, &raw const s2.base.base, &raw const s1.base.base);
        } else {
            GapMoveTempSlotHarness::add_multi_cycle_moves(
                h,
                Instruction::get_or_create_parallel_move(call1, GapPosition::START, zone),
            );
        }
        InstructionSequence::add_instruction(&raw mut (*h).sequence, call1);
        // Emit a second C call so any stack pointer corruption left behind by the
        // first call is immediately observed instead of being masked by the
        // frame epilogue's mov sp, fp.
        CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_3::call(
            &raw const emit_prepare_call_c,
            1,
        );
        InstructionSequence::add_instruction(
            &raw mut (*h).sequence,
            CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_4::call(
                &raw const create_call_c,
                1,
            ),
        );
        let pair { first: read_slot, second: expected } =
            CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_5::call(
                &CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_5 {
                    pattern: &raw mut pattern,
                    h,
                    check_idx: &raw mut check_idx,
                    s1_slot: &raw mut s1_slot,
                    s2_slot: &raw mut s2_slot,
                    s3_slot: &raw mut s3_slot,
                },
            );
        GapMoveTempSlotHarness::finalize_and_run(h, c"gap_temp_after_prepare_c_call".as_ptr(), read_slot, expected);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure {
    pub fp_slots: *const i32,
    pub init_moves: *mut *mut ParallelMove,
    pub h: *mut GapMoveTempSlotHarness,
}

impl CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_end: i32, base_val: usize) {
        for i in 0..*(*this).fp_slots {
            ParallelMove::add_move(
                *(*this).init_moves,
                &GapMoveTempSlotHarness::add_ptr_constant((*this).h, base_val.wrapping_add(i as usize) as isize).base,
                &AllocatedOperand::new(
                    LocationKind::STACK_SLOT,
                    MachineType::PointerRepresentation(),
                    slot_end.wrapping_sub(i),
                )
                .base
                .base,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_3 {
    pub h: *mut GapMoveTempSlotHarness,
    pub zone: *mut *mut Zone,
}

impl CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, params: i32) {
        InstructionSequence::add_instruction(
            &raw mut (*(*this).h).sequence,
            Instruction::make(
                *(*this).zone,
                ArchOpcode::ArchPrepareCallCFunction as u32
                    | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(params),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_4 {
    pub callee_op: *mut ImmediateOperand,
    pub zone: *mut *mut Zone,
}

impl CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, params: i32) -> *mut Instruction {
        let mut call_inputs: [InstructionOperand; 2] = [
            (*(*this).callee_op).base,
            ImmediateOperand::new(
                ImmediateType::INLINE_INT32,
                (BitFieldI32_0_5_2::encode_i32::<{ BitFieldI32_0_5_2::MAX }, { BIT_FIELD_SHIFT_0 }>(params)
                    | BitFieldI32_5_5::encode_i32::<{ BitFieldI32_5_5::MAX }, { BIT_FIELD_SHIFT_5 }>(0))
                    as i32,
            )
            .base,
        ];
        let call = Instruction::make_with_output_count(
            *(*this).zone,
            ArchOpcode::ArchCallCFunction as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            arraysize!(call_inputs),
            &raw mut call_inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        Instruction::mark_as_call(call);
        call
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_5 {
    pub pattern: *mut TestBodyPattern,
    pub h: *mut GapMoveTempSlotHarness,
    pub check_idx: *mut i32,
    pub s1_slot: *mut i32,
    pub s2_slot: *mut i32,
    pub s3_slot: *mut i32,
}

impl CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestTestBodyClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> pair<i32, isize> {
        if matches!(*(*this).pattern, TestBodyPattern::MultiCycleBailout) {
            return GapMoveTempSlotHarness::multi_cycle_check((*this).h, *(*this).check_idx);
        }
        let checks: [pair<i32, isize>; 3] = [
            pair::<i32, isize>::with_u1(*(*this).s1_slot, GAP_TEMP_VAL2 as isize),
            pair::<i32, isize>::with_u1(*(*this).s2_slot, GAP_TEMP_VAL0 as isize),
            pair::<i32, isize>::with_u1(*(*this).s3_slot, GAP_TEMP_VAL1 as isize),
        ];
        *(&raw const checks as *const pair<i32, isize>).offset(*(*this).check_idx as isize)
    }
}

impl CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_PREPARE_CALL_C_FUNCTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for https://crbug.com/592265138: GapResolver temporary stack
        // slots pushed between ArchPrepareCallCFunction (which dynamically aligns SP
        // without updating sp_delta) and ArchCallCFunction must be addressed
        // SP-relatively, not FP-relatively (which would alias the saved SP or C stack
        // arguments).
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestVtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest),
    pub delete: unsafe fn(*mut CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest),
    pub set_up: unsafe fn(*mut CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest),
    pub tear_down: unsafe fn(*mut CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest),
    pub test_body: unsafe fn(*mut CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest),
    pub setup: unsafe fn(
        *mut CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_PREPARE_CALL_C_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestVtable {
        destroy: CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest::destroy,
        delete: |p0| unsafe {
            CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Regression test for GapResolver temporary stack slots while SP has been
/// switched away from FP via ArchSetStackPointer (as in Wasm stack switching).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest {
    pub unsafe fn test_body(this: *mut Self) {
        if SYSTEM_POINTER_SIZE == 8 && !test_simd128_moves() {
            return;
        }
        let sp_shift_bytes: i32 = 64;
        {
            let mut t = rt::room!([i32; 4]);
            *(&raw mut t as *mut i32) = 0;
            *(&raw mut t as *mut i32).add(1) = 1;
            *(&raw mut t as *mut i32).add(2) = 2;
            *(&raw mut t as *mut i32).add(3) = 3;
            let range = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 4 };
            for check_idx in rt::values(range.begin(), range.end()) {
                rt::object!(
                    h =
                        GapMoveTempSlotHarness::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            /* invalidates_sp= */ true
                        )
                );
                let zone = &raw mut (*h).zone;
                let saved_sp_slot = Frame::allocate_spill_slot(&raw mut (*h).frame, SYSTEM_POINTER_SIZE, 0, false);
                let gp0_code = RegisterConfiguration::get_allocatable_general_code((*h).config, 0);
                BitVector::add((*h).allocated_regs, gp0_code);
                let gp0 = AllocatedOperand::new(LocationKind::REGISTER, MachineType::PointerRepresentation(), gp0_code);
                let saved_sp = AllocatedOperand::new(
                    LocationKind::STACK_SLOT,
                    MachineType::PointerRepresentation(),
                    saved_sp_slot,
                );
                // Initialize slots and read current SP into gp0.
                let mut sp_out = gp0.base.base;
                let load_sp = Instruction::make_with_output_count(
                    zone,
                    ArchOpcode::ArchStackPointer as u32,
                    1,
                    &raw mut sp_out,
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                GapMoveTempSlotHarness::init_multi_slots(
                    h,
                    Instruction::get_or_create_parallel_move(load_sp, GapPosition::START, zone),
                );
                InstructionSequence::add_instruction(&raw mut (*h).sequence, load_sp);
                // Spill the original SP in the START gap (after load_sp has executed), then
                // shift SP downward by kSpShiftBytes without updating sp_delta. Staying on
                // the same stack below FP also keeps simulator stack-bounds checks valid.
                let mut sub_out = gp0.base.base;
                let mut sub_inputs: [InstructionOperand; 2] =
                    [gp0.base.base, ImmediateOperand::new(ImmediateType::INLINE_INT32, sp_shift_bytes).base];
                let sub_op = ArchOpcode::X64Sub as u32;
                let sub_sp = Instruction::make_with_output_count(
                    zone,
                    sub_op,
                    1,
                    &raw mut sub_out,
                    arraysize!(sub_inputs),
                    &raw mut sub_inputs as *mut InstructionOperand,
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                ParallelMove::add_move(
                    Instruction::get_or_create_parallel_move(sub_sp, GapPosition::START, zone),
                    &raw const gp0.base.base,
                    &raw const saved_sp.base.base,
                );
                InstructionSequence::add_instruction(&raw mut (*h).sequence, sub_sp);
                let mut set_sp_in = gp0.base.base;
                InstructionSequence::add_instruction(
                    &raw mut (*h).sequence,
                    Instruction::make_with_output_count(
                        zone,
                        ArchOpcode::ArchSetStackPointer as u32,
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                        1,
                        &raw mut set_sp_in,
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    ),
                );
                let cycle_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
                GapMoveTempSlotHarness::add_multi_cycle_moves(
                    h,
                    Instruction::get_or_create_parallel_move(cycle_nop, GapPosition::START, zone),
                );
                InstructionSequence::add_instruction(&raw mut (*h).sequence, cycle_nop);
                // Restore original SP before returning (epilogue pops callee-saved regs).
                let restore_sp = Instruction::make_with_output_count(
                    zone,
                    ArchOpcode::ArchSetStackPointer as u32,
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                    1,
                    &raw mut set_sp_in,
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                ParallelMove::add_move(
                    Instruction::get_or_create_parallel_move(restore_sp, GapPosition::START, zone),
                    &raw const saved_sp.base.base,
                    &raw const gp0.base.base,
                );
                InstructionSequence::add_instruction(&raw mut (*h).sequence, restore_sp);
                let pair { first: read_slot, second: expected } =
                    GapMoveTempSlotHarness::multi_cycle_check(h, check_idx);
                GapMoveTempSlotHarness::finalize_and_run(h, c"gap_temp_after_set_sp".as_ptr(), read_slot, expected);
            }
        }
    }
}

pub static CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_SET_STACK_POINTER_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_gap_move_temp_stack_slot_after_set_stack_pointer_test_test_info() {
    *CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_SET_STACK_POINTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GapMoveTempStackSlotAfterSetStackPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2583,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2583,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2583,
            ),
            UniquePtrCodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest>>(TestFactoryImplVtable::<CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest>::new_code_generator_test_gap_move_temp_stack_slot_after_set_stack_pointer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_SET_STACK_POINTER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for GapResolver temporary stack slots while SP has been
        // switched away from FP via ArchSetStackPointer (as in Wasm stack switching).
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTestVtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest),
    pub delete: unsafe fn(*mut CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest),
    pub set_up: unsafe fn(*mut CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest),
    pub tear_down: unsafe fn(*mut CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest),
    pub test_body: unsafe fn(*mut CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest),
    pub setup: unsafe fn(
        *mut CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_SET_STACK_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTestVtable {
        destroy: CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest::destroy,
        delete: |p0| unsafe {
            CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn allocate_native_module(isolate: *mut Isolate, code_size: usize) -> shared_ptr<NativeModule> {
    let p = rt::operator_new(size_of::<WasmModule>()) as *mut WasmModule;
    WasmModule::construct(p);
    rt::scoped!(
        shared_ptr<WasmModule>,
        module = <shared_ptr<WasmModule>>::with_p::<
            UniquePtrWasmModule,
            WasmModule,
            shared_ptr_shared_ptr_default_delete<WasmModule, WasmModule>,
        >(p)
    );
    (*module.arrow()).num_declared_functions = 1;
    // We have to add the code object to a NativeModule, because the
    // WasmCallDescriptor assumes that code is on the native heap and not
    // within a code object.
    let mut native_module: shared_ptr<NativeModule> = {
        rt::temp!(t, CompileTimeImports);
        WasmEngine::new_native_module(
            get_wasm_engine(),
            isolate,
            WasmEnabledFeatures::all(),
            WasmDetectedFeatures::new(),
            {
                CompileTimeImports::construct(t.p());
                t.live()
            },
            shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr_move(&raw mut module),
            code_size,
        )
    };
    let _native_module = rt::guard(&raw mut native_module);
    NativeModule::set_wire_bytes(native_module.arrow(), &mut rt::scoped(UniqueArray::<u8, *const u8>::new()).0);
    core::mem::forget(_native_module);
    native_module
}

/// Test stack argument pushing with some gaps that require stack pointer
/// adjustment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestRegress1171759Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl CodeGeneratorTestRegress1171759Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Create a minimal callee with enlough parameters to exhaust parameter
        // registers and force some stack parameters.
        let double_params: i32 = 16;
        // These are followed by a single, and another double to create a gap.
        let total_params: i32 = 16 + 2;
        let mut builder = SignatureBuilderFunctionSig::new(
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            1,
            total_params as usize,
        );
        // Make the first parameter slots double width.
        for _ in 0..double_params {
            SignatureBuilderFunctionSig::add_param(&raw mut builder, ValueType::for_(MachineType::Float64()));
        }
        // Allocate a single parameter.
        SignatureBuilderFunctionSig::add_param(&raw mut builder, ValueType::for_(MachineType::Float32()));
        // Allocate a double parameter which should create a stack gap.
        SignatureBuilderFunctionSig::add_param(&raw mut builder, ValueType::for_(MachineType::Float64()));
        SignatureBuilderFunctionSig::add_return(&raw mut builder, ValueType::for_(MachineType::Int32()));
        let desc = get_wasm_call_descriptor::<ValueType>(
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            SignatureBuilderFunctionSig::get(&raw const builder),
            WasmCallKind::WasmIndirectFunction,
            false,
        );
        rt::local!(m = RawMachineAssembler::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Zone::make_zone::<TFGraph>(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)), desc, MachineType::PointerRepresentation(), InstructionSelector::supported_machine_operator_flags(), AlignmentRequirements::full_unaligned_access_support()));
        RawMachineAssembler::return_(m, RawMachineAssembler::int32_constant(m, 0));
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"testing".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData
                },
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                CodeKind::WASM_FUNCTION,
                builtin::NoBuiltinId
            )
        );
        rt::object!(WasmCompilationResult, result = Pipeline::generate_wasm_code_for_testing(info, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc, RawMachineAssembler::graph(m), AssemblerOptions::default(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), RawMachineAssembler::export_for_test(m)));
        check!(WasmCompilationResult::succeeded(result), c"result.succeeded()");
        rt::scoped!(shared_ptr<NativeModule>, module = allocate_native_module(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), (*result).code_desc.instr_size as usize));
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let wasm_code =
            NativeModule::add_code_for_testing(module.arrow(), result, CallDescriptor::signature_hash(desc));
        let code_pointer = WasmCodePointerTable::allocate_and_initialize_entry(
            get_process_wide_wasm_code_pointer_table(),
            WasmCode::instruction_start(wasm_code),
            WasmCode::signature_hash(wasm_code),
        );
        // Generate a minimal calling function, to push stack arguments.
        rt::object!(mt = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let function = RawMachineAssembler::int_ptr_constant(
            &raw mut (*mt).base_raw_machine_assembler,
            code_pointer.value() as isize,
        );
        let dummy_context = RawMachineAssembler::pointer_constant(
            &raw mut (*mt).base_raw_machine_assembler,
            std::ptr::null_mut::<rt::c_void>(),
        );
        let double_slot = RawMachineAssembler::float64_constant(&raw mut (*mt).base_raw_machine_assembler, 0.0);
        let single_slot_that_creates_gap =
            RawMachineAssembler::float32_constant(&raw mut (*mt).base_raw_machine_assembler, 0.0);
        let mut call_inputs: [*mut Node; 20] = [
            function,
            dummy_context,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            double_slot,
            single_slot_that_creates_gap,
            double_slot,
        ];
        let call = RawMachineAssembler::add_node_with_input_count(
            &raw mut (*mt).base_raw_machine_assembler,
            CommonOperatorBuilder::call(RawMachineAssembler::common(&raw mut (*mt).base_raw_machine_assembler), desc),
            2 + (16 + 2),
            &raw mut call_inputs as *const *mut Node,
        );
        RawMachineAssembler::return_(&raw mut (*mt).base_raw_machine_assembler, call);
        check_eq!(0, CallHelper::<i32>::call(mt as *mut CallHelper<i32>), c"0 == mt.Call()");
        WasmCodePointerTable::free_entry(get_process_wide_wasm_code_pointer_table(), code_pointer);
    }
}

pub static CODE_GENERATOR_TEST_REGRESS_1171759_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_regress_1171759_test_test_info() {
    *CODE_GENERATOR_TEST_REGRESS_1171759_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeGeneratorTestRegress1171759Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress_1171759".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2676,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2676,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2676,
            ),
            UniquePtrCodeGeneratorTestRegress1171759Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeGeneratorTestRegress1171759Test>>(TestFactoryImplVtable::<CodeGeneratorTestRegress1171759Test>::new_code_generator_test_regress_1171759_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTestRegress1171759Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_GENERATOR_TEST_REGRESS1171759_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test stack argument pushing with some gaps that require stack pointer
        // adjustment.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestRegress1171759TestVtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTestRegress1171759Test),
    pub delete: unsafe fn(*mut CodeGeneratorTestRegress1171759Test),
    pub set_up: unsafe fn(*mut CodeGeneratorTestRegress1171759Test),
    pub tear_down: unsafe fn(*mut CodeGeneratorTestRegress1171759Test),
    pub test_body: unsafe fn(*mut CodeGeneratorTestRegress1171759Test),
    pub setup: unsafe fn(*mut CodeGeneratorTestRegress1171759Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GENERATOR_TEST_REGRESS1171759_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTestRegress1171759TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTestRegress1171759TestVtable {
        destroy: CodeGeneratorTestRegress1171759Test::destroy,
        delete: |p0| unsafe {
            CodeGeneratorTestRegress1171759Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGeneratorTestRegress1171759Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
