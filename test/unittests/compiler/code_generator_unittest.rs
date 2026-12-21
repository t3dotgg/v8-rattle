// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/code-generator-unittest.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::KB;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{any_of, find_if, find_if_wrap_iter_wrap_iter_closure, shuffle};
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, distance, eq_wrap_iter};
use crate::lib::map::{MapAllocatedOperandVector, MapConstantOperand, MapI32MachineRepresentation, eq, ne};
use crate::lib::memory::{
    UniquePtrCodeGeneratorTestAssembleTailCallGapTest, UniquePtrCodeGeneratorTestFuzzAssembleMoveAndSwapTest,
    UniquePtrCodeGeneratorTestFuzzAssembleMoveTest, UniquePtrCodeGeneratorTestFuzzAssembleParallelMoveTest,
    UniquePtrCodeGeneratorTestFuzzAssembleSwapTest, UniquePtrCodeGeneratorTestGapMoveCycleMixedGpRepTest,
    UniquePtrCodeGeneratorTestGapMoveCycleMixedRepTest,
    UniquePtrCodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest,
    UniquePtrCodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest,
    UniquePtrCodeGeneratorTestPopTempStackSlotsTest, UniquePtrCodeGeneratorTestRegress1171759Test,
    UniquePtrCodeGeneratorTestTurboFanFrameSlotAlignmentTest, allocator, default_delete, make_unique, shared_ptr,
    shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::optional::optional_3;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::source_location::source_location;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{TreeNodeI32MachineRepresentation, __tree_node};
use crate::lib::utility::{
    PairMachineRepresentationConstAllocatedOperand, PairMachineRepresentationConstConstantOperand, pair, swap_mut,
};
use crate::lib::vector::{VectorLocationOperand, vector};
use crate::opaque::{ValueTypeAllocatedOperand, ValueTypeConstantOperand};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_5, BitField};
use crate::src::base::build_config::RETURN_ADDRESS_STACK_SLOT_COUNT;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, check_le, check_ne, unreachable, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineType, element_size_in_bytes, print_machine_representation,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{FunctionSig, LocationSignature, MachineSignature, SignatureBuilder};
use crate::src::codegen::tnode::{Float64T, Int32T, TNode};
use crate::src::codegen::x64::register_x64::{FP_ALIASING, RETURN_REGISTER0, Register};
use crate::src::common::globals::{
    AliasingKind, AllocationHint, AllocationType, DOUBLE_SIZE, INVALID_WASM_SIGNATURE_HASH, NO_SOURCE_POSITION,
    SIMD128_SIZE, SYSTEM_POINTER_SIZE, js_parameter_count, kDontAdaptArgumentsSentinel,
};
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, ConstantOperand, ConstantType, GapPosition, ImmediateOperand, ImmediateType,
    Instruction, InstructionBlock, InstructionOperand, InstructionSequence, LocationKind, LocationOperand,
    MoveOperands, ParallelMove, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::ArchOpcode;
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::code_assembler::CheckBounds;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::linkage::{
    CallDescriptor, CallDescriptorFlag, CallDescriptorKind, Linkage, NO_CALLEE_SAVED, NO_CALLEE_SAVED_FP,
};
use crate::src::compiler::machine_operator::AlignmentRequirements;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::GeneratedCode;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::numbers::conversions::double_to_float32;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_impl::print;
use crate::src::objects::union::Union;
use crate::src::sandbox::code_entrypoint_tag::{CODE_ENTRYPOINT_TAG_FOR_TESTING, CODE_ENTRYPOINT_TAG_SHIFT};
use crate::src::utils::bit_vector::BitVector;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeRefScope};
use crate::src::wasm::wasm_code_pointer_table::get_process_wide_wasm_code_pointer_table;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::InstructionBlocks;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::codegen_tester::RawMachineAssemblerTester;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_259_VALUE, SOURCE_LOCATION_IMPL_360_VALUE, SOURCE_LOCATION_IMPL_509_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context_and_zone;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub static GET_REG_CONFIG: rt::Const<Option<unsafe fn() -> *const RegisterConfiguration>> =
    rt::Const::new(Some(RegisterConfiguration::default_plain));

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
pub unsafe fn build_setup_function(
    isolate: Ptr<Isolate>,
    test_call_descriptor: Ptr<CallDescriptor>,
    teardown_call_descriptor: Ptr<CallDescriptor>,
    parameters: Ptr<vector<AllocatedOperand, allocator<AllocatedOperand>>>,
    results: Ptr<vector<AllocatedOperand, allocator<AllocatedOperand>>>,
) -> DirectHandle<Code> {
    rt::object!(
        tester = CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(2), c"setup".p())
    );
    rt::object!(assembler = CodeStubAssembler::construct(tester.state()));
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, params = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    // The first parameter is always the callee.
    params.push_back_move(
        assembler
            .parameter::<Object>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_259_VALUE.p() }),
            )
            .to_node_ptr(),
    );
    // The parameters of the teardown function are the results of the test
    // function.
    params.push_back_move(
        assembler
            .heap_constant_no_hole::<Code, Handle_2<Code>>(build_teardown_function(
                isolate,
                teardown_call_descriptor,
                results,
            ))
            .to_node_ptr(),
    );
    // First allocate the FixedArray which will hold the final results. Here we
    // should take care of all allocations, meaning we allocate HeapNumbers and
    // FixedArrays representing Simd128 values.
    let state_out = assembler.allocate_zeroed_fixed_array(assembler.int_ptr_constant(results.size() as isize));
    let mut i: i32 = 0;
    while i < results.size() as i32 {
        match results.index(i as usize).representation() {
            MachineRepresentation::Tagged => {}
            MachineRepresentation::Float32 | MachineRepresentation::Float64 => {
                assembler.store_fixed_array_element_object(
                    state_out,
                    i,
                    TNode::from_t_node_heap_number(assembler.allocate_heap_number()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    CheckBounds::Always,
                );
            }
            MachineRepresentation::Simd128 => {
                let mut vector = assembler.allocate_zeroed_fixed_array(assembler.int_ptr_constant(4));
                for lane in 0..4i32 {
                    assembler.store_fixed_array_element(
                        vector,
                        lane,
                        assembler.smi_constant_i32(0),
                        CheckBounds::Always,
                    );
                }
                assembler.store_fixed_array_element_object(
                    state_out,
                    i,
                    TNode::from_t_node_fixed_array(vector),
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
    params.push_back_move(state_out.to_node_ptr());
    // Then take each element of the initial state and pass them as arguments.
    let state_in = assembler.parameter::<FixedArray>(
        2,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_360_VALUE.p() }),
    );
    let mut i: i32 = 0;
    while i < parameters.size() as i32 {
        let mut element = assembler
            .load_fixed_array_element_t_node(state_in, assembler.int_ptr_constant(i as isize), 0, CheckBounds::Always)
            .to_node_ptr();
        // Unbox all elements before passing them as arguments.
        match parameters.index_mut(i as usize).representation() {
            // Tagged parameters are Smis, they do not need unboxing.
            MachineRepresentation::Tagged => {}
            MachineRepresentation::Float32 => {
                element = assembler
                    .truncate_float64_to_float32(
                        assembler.load_heap_number_value(
                            Ptr::to(&mut (*assembler).cast(element, Ptr::new(rt::EMPTY.as_ptr())))
                                .to_t_node::<HeapObject>(),
                        ),
                    )
                    .to_node_ptr();
            }
            MachineRepresentation::Float64 => {
                element = assembler
                    .load_heap_number_value(
                        Ptr::to(&mut (*assembler).cast(element, Ptr::new(rt::EMPTY.as_ptr())))
                            .to_t_node::<HeapObject>(),
                    )
                    .to_node_ptr();
            }
            MachineRepresentation::Simd128 => {
                let mut vector = tester.raw_assembler_for_testing().add_node_with_n1_operator(
                    tester.raw_assembler_for_testing().machine().i32x4_splat(),
                    assembler.int32_constant(0).to_node_ptr(),
                );
                for lane in 0..4i32 {
                    let lane_value = assembler.load_and_untag_to_word32_fixed_array_element(
                        Ptr::to(&mut (*assembler).cast(element, Ptr::new(rt::EMPTY.as_ptr())))
                            .to_t_node::<FixedArray>(),
                        assembler.int_ptr_constant(lane as isize),
                        0,
                    );
                    vector = tester.raw_assembler_for_testing().add_node_with_n1_int32_t(
                        tester.raw_assembler_for_testing().machine().i32x4_replace_lane(lane),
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
        params.push_back_copy(element);
        i += 1;
    }
    assembler.return_(assembler.unchecked_cast::<Object>(
        tester.raw_assembler_for_testing().add_node_with_input_count(
            tester.raw_assembler_for_testing().common().call(test_call_descriptor),
            params.size() as i32,
            params.data_mut(),
        ),
    ));
    DirectHandle::from_handle(tester.generate_code_close_and_escape())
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
    isolate: Ptr<Isolate>,
    call_descriptor: Ptr<CallDescriptor>,
    parameters: Ptr<vector<AllocatedOperand, allocator<AllocatedOperand>>>,
) -> Handle_2<Code> {
    rt::object!(
        tester = CodeAssemblerTester::construct_with_call_descriptor(isolate, call_descriptor, c"teardown".p())
    );
    rt::object!(assembler = CodeStubAssembler::construct(tester.state()));
    let result_array = assembler.parameter::<FixedArray>(
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_509_VALUE.p() }),
    );
    let mut i: i32 = 0;
    while i < parameters.size() as i32 {
        // The first argument is not used and the second is "result_array".
        let mut param = assembler.untyped_parameter(i.wrapping_add(2));
        let on = parameters.index(i as usize).representation();
        match on {
            MachineRepresentation::Tagged => {
                assembler.store_fixed_array_element_object(
                    result_array,
                    i,
                    Ptr::to(&mut (*assembler).cast(param, Ptr::new(rt::EMPTY.as_ptr()))).to_t_node::<Object>(),
                    WriteBarrierMode::UNSAFE_SKIP_WRITE_BARRIER,
                    CheckBounds::Always,
                );
            }
            // Box FP values into HeapNumbers.
            MachineRepresentation::Float32 | MachineRepresentation::Float64 => {
                if on == MachineRepresentation::Float32 {
                    param = tester.raw_assembler_for_testing().change_float32_to_float64(param);
                }
                assembler.store_heap_number_value(
                    Ptr::to(&mut (*assembler).cast_t_node::<Object>(
                        assembler.load_fixed_array_element(result_array, i, 0),
                        Ptr::new(rt::EMPTY.as_ptr()),
                    ))
                    .to_t_node::<Union<HeapNumber, UninitializedHeapNumber>>(),
                    assembler.unchecked_cast::<Float64T>(param),
                );
            }
            MachineRepresentation::Simd128 => {
                let vector = Ptr::to(&mut (*assembler).cast_t_node::<Object>(
                    assembler.load_fixed_array_element(result_array, i, 0),
                    Ptr::new(rt::EMPTY.as_ptr()),
                ))
                .to_t_node::<FixedArray>();
                for lane in 0..4i32 {
                    let lane_value = assembler.smi_from_int32(assembler.unchecked_cast::<Int32T>(
                        tester.raw_assembler_for_testing().add_node_with_n1_operator(
                            tester.raw_assembler_for_testing().machine().i32x4_extract_lane(lane),
                            param,
                        ),
                    ));
                    assembler.store_fixed_array_element_object(
                        vector,
                        lane,
                        TNode::from_t_node_smi(lane_value),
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
    assembler.return_(TNode::from_t_node_fixed_array(result_array));
    tester.generate_code_close_and_escape()
}

/// Print the content of `value`, representing the register or stack slot
/// described by `operand`.
pub unsafe fn print_state_value(
    os: Ptr<ostream>,
    isolate: Ptr<Isolate>,
    value: DirectHandle<Object, Handle<Object>>,
    operand: AllocatedOperand,
) {
    match operand.representation() {
        MachineRepresentation::Tagged => {
            if is_smi_object(value.deref_object()) {
                os.shl_i32(cast::<Smi, Object, _, TaggedSmi>(value.deref_object()).value());
            } else {
                os.shl_f64(Object::number_value_object(value.deref_object()));
            }
        }
        MachineRepresentation::Float32 | MachineRepresentation::Float64 => {
            os.shl_f64(Object::number_value_object(value.deref_object()));
        }
        MachineRepresentation::Simd128 => {
            let vector = cast::<FixedArray, Object, _, Tagged<FixedArray>>(value.deref_object());
            print_str(os, c"[".p());
            for lane in 0..4i32 {
                os.shl_i32(cast::<Smi, Object, _, TaggedSmi>(vector.get(lane as u32)).value());
                if lane < 3 {
                    print_str(os, c", ".p());
                }
            }
            print_str(os, c"]".p());
        }
        _ => {
            unreachable!();
        }
    }
    print_str(print_machine_representation(print_str(os, c" (".p()), operand.representation()), c" ".p());
    if matches!(operand.location_kind(), LocationKind::REGISTER) {
        print_str(os, c"register".p());
    } else {
        rt::dcheck!(matches!(operand.base.location_kind(), LocationKind::STACK_SLOT));
        print_str(os, c"stack slot".p());
    }
    print_str(os, c")".p());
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
    pub main_isolate: Ptr<Isolate>,
    pub main_zone: Ptr<Zone>,
    pub blocks: InstructionBlocks,
    pub instructions: InstructionSequence,
    pub rng: Ptr<RandomNumberGenerator>,
    /// The layout describes the type of each element in the environment, in order.
    pub layout_mode: LayoutMode,
    pub setup_layout: vector<AllocatedOperand, allocator<AllocatedOperand>>,
    pub teardown_layout: vector<AllocatedOperand, allocator<AllocatedOperand>>,
    pub test_descriptor: Ptr<CallDescriptor>,
    pub teardown_descriptor: Ptr<CallDescriptor>,
    /// Allocated constants, registers and stack slots that we can generate moves
    /// with. Each per compatible representation.
    pub supported_reps: vector<MachineRepresentation, allocator<MachineRepresentation>>,
    pub allocated_constants: MapConstantOperand,
    pub allocated_registers: MapAllocatedOperandVector,
    pub allocated_slots_in: MapAllocatedOperandVector,
    pub allocated_slots_out: MapAllocatedOperandVector,
    pub stack_slot_count: i32,
}

impl TestEnvironment {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.allocated_slots_out.destroy();
        self.allocated_slots_in.destroy();
        self.allocated_registers.destroy();
        self.allocated_constants.destroy();
        self.supported_reps.destroy();
        self.teardown_layout.destroy();
        self.setup_layout.destroy();
        self.instructions.destroy();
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
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, layout_mode: LayoutMode) {
        self.m().main_isolate = isolate;
        self.m().main_zone = zone;
        self.m().blocks = InstructionBlocks::with_size_and_def(
            1,
            Self::new_block(self.main_zone(), RpoNumber::from_int(0)),
            self.main_zone(),
        );
        self.instructions.construct(self.main_isolate(), self.main_zone(), self.blocks.p());
        self.m().rng = self.main_isolate().random_number_generator();
        self.m().layout_mode = layout_mode;
        self.m().setup_layout = vector::<AllocatedOperand, allocator<AllocatedOperand>>::new();
        self.m().teardown_layout = vector::<AllocatedOperand, allocator<AllocatedOperand>>::new();
        self.m().supported_reps = vector::from_initializer_list(initializer_list::of(&[
            MachineRepresentation::Tagged,
            MachineRepresentation::Float32,
            MachineRepresentation::Float64,
        ]));
        self.allocated_constants.construct();
        self.allocated_registers.construct();
        self.allocated_slots_in.construct();
        self.allocated_slots_out.construct();
        self.m().stack_slot_count = Self::TAGGED_SLOT_COUNT + Self::FLOAT32_SLOT_COUNT + Self::FLOAT64_SLOT_COUNT;
        if test_simd128_moves() {
            self.m().stack_slot_count = self.stack_slot_count.wrapping_add(Self::SIMD128_SLOT_COUNT);
            self.supported_reps.push_back_move(MachineRepresentation::Simd128);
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
        let mut test_signature = SignatureBuilder::<LocationSignature, LinkageLocation>::new(
            self.main_zone(),
            1,
            (2 + Self::GENERAL_REGISTER_COUNT + Self::DOUBLE_REGISTER_COUNT).wrapping_add(self.stack_slot_count)
                as usize,
        );
        let mut teardown_signature = SignatureBuilder::<LocationSignature, LinkageLocation>::new(
            self.main_zone(),
            1,
            (2 + Self::GENERAL_REGISTER_COUNT + Self::DOUBLE_REGISTER_COUNT).wrapping_add(self.stack_slot_count)
                as usize,
        );
        {
            let mut t = rt::room!([Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>; 2]);
            *t.p().cast::<Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>>().m() = test_signature.p();
            *t.p().cast::<Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>>().add(1).m() =
                teardown_signature.p();
            let range = initializer_list::<Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>>::of(t.p().raw());
            for sig in rt::values(range.begin(), range.end()) {
                // The first parameter will be the code object of the "teardown"
                // function. This way, the "test" function can tail-call to it.
                sig.add_param_location_signature(LinkageLocation::for_register(
                    RETURN_REGISTER0.code() as i32,
                    MachineType::AnyTagged(),
                ));
                // The second parameter will be a pre-allocated FixedArray that the
                // "teardown" function will fill with result and then return. We place
                // this parameter on the first stack argument slot which is always -1. And
                // therefore slots to perform moves on start at -2.
                sig.add_param_location_signature(LinkageLocation::for_caller_frame_slot(-1, MachineType::AnyTagged()));
            }
        }
        // Initialise registers.

        // Make sure that the target has enough general purpose registers to
        // generate a call to a code_object using this descriptor. We have reserved
        // RETURN_REGISTER0 as the first parameter, and the call will need a
        // register to hold the code_object address. So the maximum number of
        // registers left to test with is the number of available registers minus 2.
        rt::dcheck!(
            Self::GENERAL_REGISTER_COUNT
                <= (*rt::known(*GET_REG_CONFIG.p())()).num_allocatable_general_registers().wrapping_sub(2)
        );
        self.generate_layout(self.setup_layout.p(), self.allocated_slots_in.p(), test_signature.p());
        self.m().test_descriptor = self.make_call_descriptor(test_signature.get());
        if matches!(self.layout_mode, LayoutMode::ChangeLayout) {
            self.generate_layout(self.teardown_layout.p(), self.allocated_slots_out.p(), teardown_signature.p());
            self.m().teardown_descriptor = self.make_call_descriptor(teardown_signature.get());
        }
        // Else, we just reuse the layout and signature of the setup function for
        // the teardown function since they are the same.
    }

    #[inline]
    pub unsafe fn main_isolate(&self) -> Ptr<Isolate> { self.main_isolate }

    #[inline]
    pub unsafe fn main_zone(&self) -> Ptr<Zone> { self.main_zone }

    #[inline]
    pub unsafe fn add_stack_slots(
        &self,
        layout: Ptr<vector<AllocatedOperand, allocator<AllocatedOperand>>>,
        slots: Ptr<MapAllocatedOperandVector>,
        sig: Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>,
    ) {
        // The first stack slot is the FixedArray, start at -2.
        let mut slot_parameter_n: i32 = -2;
        rt::object!(
            slot_count = MapI32MachineRepresentation::construct_with_il(
                initializer_list::of(&[
                    pair::with_u1(MachineRepresentation::Tagged, Self::TAGGED_SLOT_COUNT),
                    pair::with_u1(MachineRepresentation::Float32, Self::FLOAT32_SLOT_COUNT),
                    pair::with_u1(MachineRepresentation::Float64, Self::FLOAT64_SLOT_COUNT)
                ]),
                rt::zeroed!(less<MachineRepresentation>)
            )
        );
        if test_simd128_moves() {
            slot_count.emplace::<MachineRepresentation, Ptr<i32>, i32, TreeNodeI32MachineRepresentation, ()>(
                Ptr::to(&mut MachineRepresentation::Simd128),
                SIMD128_SLOT_COUNT_STATIC.p(),
            );
        }
        // Allocate new slots until we run out of them.
        while any_of(
            slot_count.cbegin::<TreeNodeI32MachineRepresentation>(),
            slot_count.cend::<TreeNodeI32MachineRepresentation>(),
            |entry: pair<MachineRepresentation, i32>| -> bool {
                // True if there are slots left to allocate for this
                // representation.
                entry.second > 0
            },
        ) {
            // Pick a random MachineRepresentation from supported_reps.
            let rep = self.create_random_machine_representation();
            let entry = slot_count.find_mut_2(rep.p());
            // DCHECK_NE(entry, slot_count.end());
            // We may have picked a representation for which all slots have already
            // been allocated.
            if entry.arrow().second > 0 {
                // Keep a map of (MachineRepresentation . std::vector<int>) with
                // allocated slots to pick from for each representation.
                let slot = slot_parameter_n;
                slot_parameter_n = slot_parameter_n.wrapping_sub(get_slot_size_in_bytes(rep) / SYSTEM_POINTER_SIZE);
                self.add_stack_slot(layout, slots, sig, rep, slot);
                let p = entry.arrow().second.p();
                *p.m() = (*p).wrapping_sub(1);
            }
        }
    }

    #[inline]
    pub unsafe fn generate_layout(
        &self,
        layout: Ptr<vector<AllocatedOperand, allocator<AllocatedOperand>>>,
        slots: Ptr<MapAllocatedOperandVector>,
        sig: Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>,
    ) {
        let general_mask = RegListBase::<Register>::from_bits(
            (*rt::known(*GET_REG_CONFIG.p())()).allocatable_general_codes_mask() as u16,
        );
        // RETURN_REGISTER0 is used to hold the "teardown" code object, do not
        // generate moves using it.
        general_mask.clear(RETURN_REGISTER0);
        rt::scoped!(unique_ptr<RegisterConfiguration, default_delete<RegisterConfiguration>>, registers = unique_ptr::<RegisterConfiguration, default_delete<RegisterConfiguration>>::with_ptr(RegisterConfiguration::restrict_general_registers(general_mask)));
        for i in 0..Self::GENERAL_REGISTER_COUNT {
            let code = registers.get_allocatable_general_code(i);
            self.add_register(layout, sig, MachineRepresentation::Tagged, code);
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
                self.add_register(layout, sig, MachineRepresentation::Float32, registers.get_allocatable_float_code(i));
                self.add_register(
                    layout,
                    sig,
                    MachineRepresentation::Float64,
                    registers.get_allocatable_double_code(i.wrapping_add(1)),
                );
                if test_simd128_moves() {
                    self.add_register(
                        layout,
                        sig,
                        MachineRepresentation::Simd128,
                        registers.get_allocatable_simd128_code(i.wrapping_add(2)),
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
                let first_simd128 = registers.get_allocatable_simd128_code(i);
                let second_simd128 = registers.get_allocatable_simd128_code(i.wrapping_add(1));
                self.add_register(layout, sig, MachineRepresentation::Float32, first_simd128.wrapping_mul(4));
                self.add_register(layout, sig, MachineRepresentation::Float64, second_simd128.wrapping_mul(2));
                if test_simd128_moves() {
                    let third_simd128 = registers.get_allocatable_simd128_code(i.wrapping_add(2));
                    self.add_register(layout, sig, MachineRepresentation::Simd128, third_simd128);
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
            let smi_value = Smi::from_int(self.rng.next_int_with_max(Smi::MAX_VALUE)).ptr() as isize;
            let mut constant = rt::room!(Constant);
            if SYSTEM_POINTER_SIZE == 8 {
                constant = Constant::new(smi_value);
            } else {
                constant.construct(smi_value as i32);
            }
            self.add_constant(MachineRepresentation::Tagged, self.allocate_constant(constant));
        }
        // Float and Double constants can be moved to both Tagged and FP registers
        // or slots. Register them as compatible with both FP and Tagged
        // destinations.
        for _ in 0..Self::FLOAT_CONSTANT_COUNT {
            let virtual_register =
                self.allocate_constant(Constant::from_f32(double_to_float32(self.rng.next_double())));
            self.add_constant(MachineRepresentation::Tagged, virtual_register);
            self.add_constant(MachineRepresentation::Float32, virtual_register);
        }
        for _ in 0..Self::DOUBLE_CONSTANT_COUNT {
            let virtual_register = self.allocate_constant(Constant::from_f64(self.rng.next_double()));
            self.add_constant(MachineRepresentation::Tagged, virtual_register);
            self.add_constant(MachineRepresentation::Float64, virtual_register);
        }
        // The "teardown" function returns a FixedArray with the resulting state.
        sig.add_return_location_signature(LinkageLocation::for_register(
            RETURN_REGISTER0.code() as i32,
            MachineType::AnyTagged(),
        ));
        self.add_stack_slots(layout, slots, sig);
    }

    #[inline]
    pub unsafe fn make_call_descriptor(&self, sig: Ptr<LocationSignature>) -> Ptr<CallDescriptor> {
        let total_stack_parameter_count = self.stack_slot_count.wrapping_add(1);
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // callee-saved registers
        // callee-saved fp
        // flags
        self.main_zone().make_call_descriptor(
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
            Ptr::new(rt::EMPTY.as_ptr()),
            RegListBase::new(),
            0,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }

    #[inline]
    pub unsafe fn allocate_constant(&self, constant: Constant) -> i32 {
        let virtual_register = self.instructions.next_virtual_register();
        self.instructions.add_constant(virtual_register, constant);
        virtual_register
    }

    /// Register a constant referenced by `virtual_register` as compatible with
    /// `rep`.
    #[inline]
    pub unsafe fn add_constant(&self, mut rep: MachineRepresentation, virtual_register: i32) {
        let entry = self.allocated_constants.find_mut(rep.p());
        if eq(entry, self.allocated_constants.end_mut()) {
            self.allocated_constants.emplace::<Ptr<MachineRepresentation>, vector<ConstantOperand, allocator<ConstantOperand>>, _, __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>, allocator<__tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>>>(rep.p(), Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[ConstantOperand::new(virtual_register)]))).0));
        } else {
            entry.arrow().second.emplace_back_with_arg::<Ptr<i32>, _>(virtual_register);
        }
    }

    // Register a new register or stack slot as compatible with `rep`. As opposed
    // to constants, registers and stack slots are written to on `setup` and read
    // from on `teardown`. Therefore they are part of the environment's layout,
    // and are parameters of the `test` function.

    #[inline]
    pub unsafe fn add_register(
        &self,
        layout: Ptr<vector<AllocatedOperand, allocator<AllocatedOperand>>>,
        test_signature: Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>,
        mut rep: MachineRepresentation,
        code: i32,
    ) {
        let operand = AllocatedOperand::new(LocationKind::REGISTER, rep, code);
        layout.push_back_copy(operand);
        test_signature.add_param_location_signature(LinkageLocation::for_register(
            code,
            MachineType::TypeForRepresentation(rep, true),
        ));
        let entry = self.allocated_registers.find_mut(rep.p());
        if eq(entry, self.allocated_registers.end_mut()) {
            self.allocated_registers.emplace::<Ptr<MachineRepresentation>, vector<AllocatedOperand, allocator<AllocatedOperand>>, _, __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>, allocator<__tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>>>(rep.p(), Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[operand]))).0));
        } else {
            entry.arrow().second.push_back_copy(operand);
        }
    }

    #[inline]
    pub unsafe fn add_stack_slot(
        &self,
        layout: Ptr<vector<AllocatedOperand, allocator<AllocatedOperand>>>,
        slots: Ptr<MapAllocatedOperandVector>,
        sig: Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>,
        mut rep: MachineRepresentation,
        slot: i32,
    ) {
        let operand = AllocatedOperand::new(LocationKind::STACK_SLOT, rep, slot);
        layout.push_back_copy(operand);
        sig.add_param_location_signature(LinkageLocation::for_caller_frame_slot(
            slot,
            MachineType::TypeForRepresentation(rep, true),
        ));
        let entry = slots.find_mut(rep.p());
        if eq(entry, slots.end_mut()) {
            slots.emplace::<Ptr<MachineRepresentation>, vector<AllocatedOperand, allocator<AllocatedOperand>>, _, __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>, allocator<__tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>>>(rep.p(), Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[operand]))).0));
        } else {
            entry.arrow().second.push_back_copy(operand);
        }
    }

    /// Generate a random initial state to test moves against. A "state" is a
    /// packed FixedArray with Smis and HeapNumbers, according to the layout of the
    /// environment.
    #[inline]
    pub unsafe fn generate_initial_state(&self) -> Handle_2<FixedArray> {
        let state = self.main_isolate().factory().new_fixed_array(
            self.setup_layout.size() as u32,
            AllocationType::Young,
            AllocationHint::new(),
        );
        let state_len = *Ptr::to(&mut state.length()).value_move();
        for i in 0..state_len {
            match self.setup_layout.index_mut(i as usize).representation() {
                MachineRepresentation::Tagged => {
                    state.set(i, Smi::from_int(self.rng.next_int_with_max(Smi::MAX_VALUE)));
                }
                MachineRepresentation::Float32 => {
                    // HeapNumbers are Float64 values. However, we will convert it to a
                    // Float32 and back inside `setup` and `teardown`. Make sure the value
                    // we pick fits in a Float32.
                    let num = <DirectHandle<HeapNumber>>::from_handle(
                        self.main_isolate()
                            .factory()
                            .new_heap_number_young(double_to_float32(self.rng.next_double()) as f64),
                    );
                    state.set_value(i, TaggedObject::from_tagged_impl(num.deref().base.base), DEFAULT_MODE);
                }
                MachineRepresentation::Float64 => {
                    let num = <DirectHandle<HeapNumber>>::from_handle(
                        self.main_isolate().factory().new_heap_number_young(self.rng.next_double()),
                    );
                    state.set_value(i, TaggedObject::from_tagged_impl(num.deref().base.base), DEFAULT_MODE);
                }
                MachineRepresentation::Simd128 => {
                    let vector = <DirectHandle<FixedArray>>::from_handle(
                        self.main_isolate().factory().new_fixed_array(4, AllocationType::Young, AllocationHint::new()),
                    );
                    for lane in 0..4i32 {
                        vector.set(lane as u32, Smi::from_int(self.rng.next_int_with_max(Smi::MAX_VALUE)));
                    }
                    state.set_value(i, TaggedObject::from_tagged_impl(vector.deref().base.base), DEFAULT_MODE);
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
    pub unsafe fn run(&self, test: Handle_2<Code>, state_in: Handle_2<FixedArray>) -> DirectHandle<FixedArray> {
        let state_out = <DirectHandle<FixedArray>>::from_handle(self.main_isolate().factory().new_fixed_array(
            self.teardown_layout().size() as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        {
            let setup = build_setup_function(
                self.main_isolate(),
                self.test_descriptor,
                self.teardown_call_descriptor(),
                Ptr::to(&mut rt::scoped(vector::new_copy(self.setup_layout.p())).0),
                self.teardown_layout(),
            );
            // FunctionTester's return value is allocated in this inner HandleScope
            // and will be freed along with it. Copy the result into state_out.
            let _scope = rt::scoped(HandleScope::new(self.main_isolate()));
            rt::local!(ft = FunctionTester::construct_with_code(self.main_isolate(), setup, 2));
            let result = ft.call_checked_2::<FixedArray, _, _, Handle_2<FixedArray>>(test, state_in);
            let result_len = *Ptr::to(&mut result.length()).value_move();
            check_eq!(
                result_len,
                *Ptr::to(&mut state_in.length()).value_move(),
                c"result_len == state_in->length().value()"
            );
            <TaggedArrayBase<FixedArray, Object>>::copy_elements(
                self.main_isolate(),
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
    pub unsafe fn teardown_layout(&self) -> Ptr<vector<AllocatedOperand, allocator<AllocatedOperand>>> {
        if matches!(self.layout_mode, LayoutMode::PreserveLayout) {
            self.setup_layout.p()
        } else {
            self.teardown_layout.p()
        }
    }

    #[inline]
    pub unsafe fn teardown_call_descriptor(&self) -> Ptr<CallDescriptor> {
        if matches!(self.layout_mode, LayoutMode::PreserveLayout) {
            self.test_descriptor
        } else {
            self.teardown_descriptor
        }
    }

    /// For a given operand representing either a register or a stack slot, return
    /// what position it should live in inside a FixedArray state.
    #[inline]
    pub unsafe fn operand_to_state_position(
        &self,
        layout: Ptr<vector<AllocatedOperand, allocator<AllocatedOperand>>>,
        operand: AllocatedOperand,
    ) -> i32 {
        // Search `layout` for `operand`.
        let it = find_if_wrap_iter_wrap_iter_closure(layout.cbegin(), layout.cend(), {
            let operand = operand;
            move |this_operand: Ptr<AllocatedOperand>| this_operand.equals(operand.base.base.p())
        });
        // DCHECK_NE(it, layout.cend());
        distance(layout.cbegin(), it) as i32
    }

    #[inline]
    pub unsafe fn get_move_source(&self, state: DirectHandle<FixedArray>, move_: Ptr<MoveOperands>) -> TaggedObject {
        let from = *move_.source_mut();
        if from.is_constant() {
            let constant =
                self.instructions.get_constant(ConstantOperand::cast_instruction_operand(from.p()).virtual_register());
            let constant_value: DirectHandle<Object, Handle<Object>> = match constant.type_() {
                ConstantType::Int32 => DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(
                    direct_handle_tagged(TaggedSmi::with_ptr(constant.to_int32() as usize), self.main_isolate()),
                ),
                ConstantType::Int64 => DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(
                    direct_handle_tagged(TaggedSmi::with_ptr(constant.to_int64() as usize), self.main_isolate()),
                ),
                ConstantType::Float32 => DirectHandle::<Object, Handle<Object>>::from_handle_heap_number(
                    self.main_isolate().factory().new_heap_number_young(constant.to_float32() as f64),
                ),
                ConstantType::Float64 => DirectHandle::<Object, Handle<Object>>::from_handle_heap_number(
                    self.main_isolate().factory().new_heap_number_young(constant.to_float64().value()),
                ),
                _ => unreachable!(),
            };
            constant_value.deref_object()
        } else {
            let from_index = self
                .operand_to_state_position(self.setup_layout.p(), AllocatedOperand::cast_instruction_operand(from.p()));
            state.get(from_index as u32)
        }
    }

    /// Perform the given list of sequential moves on `state_in` and return a newly
    /// allocated state with the results.
    #[inline]
    pub unsafe fn simulate_sequential_moves(
        &self,
        moves: Ptr<ParallelMove>,
        state_in: DirectHandle<FixedArray>,
    ) -> DirectHandle<FixedArray> {
        let state_out = <DirectHandle<FixedArray>>::from_handle(self.main_isolate().factory().new_fixed_array(
            self.setup_layout.size() as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // We do not want to modify `state_in` in place so perform the moves on a
        // copy.
        let state_in_len = *Ptr::to(&mut state_in.length()).value_move();
        <TaggedArrayBase<FixedArray, Object>>::copy_elements(
            self.main_isolate(),
            state_out.deref(),
            0,
            state_in.deref(),
            0,
            state_in_len,
            DEFAULT_MODE,
        );
        rt::dcheck!(matches!(self.layout_mode, LayoutMode::PreserveLayout));
        for move_ in rt::values(moves.begin_mut(), moves.end_mut()) {
            let to_index = self.operand_to_state_position(
                self.teardown_layout(),
                AllocatedOperand::cast_instruction_operand(move_.destination_mut()),
            );
            let source = self.get_move_source(state_out, move_);
            state_out.set_value(to_index as u32, source, DEFAULT_MODE);
        }
        state_out
    }

    /// Perform the given list of parallel moves on `state_in` and return a newly
    /// allocated state with the results.
    #[inline]
    pub unsafe fn simulate_parallel_moves(
        &self,
        moves: Ptr<ParallelMove>,
        state_in: DirectHandle<FixedArray>,
    ) -> DirectHandle<FixedArray> {
        let state_out = <DirectHandle<FixedArray>>::from_handle(self.main_isolate().factory().new_fixed_array(
            self.teardown_layout.size() as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for move_ in rt::values(moves.begin_mut(), moves.end_mut()) {
            let to_index = self.operand_to_state_position(
                self.teardown_layout(),
                AllocatedOperand::cast_instruction_operand(move_.destination_mut()),
            );
            let source = self.get_move_source(state_in, move_);
            state_out.set_value(to_index as u32, source, DEFAULT_MODE);
        }
        // If we generated redundant moves, they were eliminated automatically and
        // don't appear in the parallel move. Simulate them now.
        for operand in rt::each(self.teardown_layout.begin_mut().__i, self.teardown_layout.end_mut().__i) {
            let to_index = self.operand_to_state_position(self.teardown_layout(), *operand);
            if is_undefined_object(state_out.get(to_index as u32)) {
                let from_index = self.operand_to_state_position(self.setup_layout.p(), *operand);
                state_out.set_value(to_index as u32, state_in.get(from_index as u32), DEFAULT_MODE);
            }
        }
        state_out
    }

    /// Perform the given list of swaps on `state_in` and return a newly allocated
    /// state with the results.
    #[inline]
    pub unsafe fn simulate_swaps(
        &self,
        swaps: Ptr<ParallelMove>,
        state_in: DirectHandle<FixedArray>,
    ) -> DirectHandle<FixedArray> {
        let state_out = <DirectHandle<FixedArray>>::from_handle(self.main_isolate().factory().new_fixed_array(
            self.setup_layout.size() as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // We do not want to modify `state_in` in place so perform the swaps on a
        // copy.
        let state_in_len = *Ptr::to(&mut state_in.length()).value_move();
        <TaggedArrayBase<FixedArray, Object>>::copy_elements(
            self.main_isolate(),
            state_out.deref(),
            0,
            state_in.deref(),
            0,
            state_in_len,
            DEFAULT_MODE,
        );
        for swap in rt::values(swaps.begin_mut(), swaps.end_mut()) {
            let lhs_index = self.operand_to_state_position(
                self.setup_layout.p(),
                AllocatedOperand::cast_instruction_operand(swap.destination_mut()),
            );
            let rhs_index = self.operand_to_state_position(
                self.setup_layout.p(),
                AllocatedOperand::cast_instruction_operand(swap.source_mut()),
            );
            let lhs = DirectHandle::<Object, Handle<Object>>::with_object_object(
                state_out.get(lhs_index as u32),
                self.main_isolate(),
            );
            let rhs = DirectHandle::<Object, Handle<Object>>::with_object_object(
                state_out.get(rhs_index as u32),
                self.main_isolate(),
            );
            state_out.set_value(lhs_index as u32, rhs.deref_object(), DEFAULT_MODE);
            state_out.set_value(rhs_index as u32, lhs.deref_object(), DEFAULT_MODE);
        }
        state_out
    }

    /// Compare the given state with a reference.
    #[inline]
    pub unsafe fn check_state(&self, actual: DirectHandle<FixedArray>, expected: DirectHandle<FixedArray>) {
        let mut i: i32 = 0;
        while i < self.teardown_layout().size() as i32 {
            let actual_value =
                DirectHandle::<Object, Handle<Object>>::with_object_object(actual.get(i as u32), self.main_isolate());
            let expected_value =
                DirectHandle::<Object, Handle<Object>>::with_object_object(expected.get(i as u32), self.main_isolate());
            if !self.compare_values(
                actual_value,
                expected_value,
                self.teardown_layout().index_mut(i as usize).representation(),
            ) {
                rt::object!(expected_str = ostringstream::construct());
                print_state_value(
                    expected_str.cast(),
                    self.main_isolate(),
                    expected_value,
                    *self.teardown_layout().index_mut(i as usize),
                );
                rt::object!(actual_str = ostringstream::construct());
                print_state_value(
                    actual_str.cast(),
                    self.main_isolate(),
                    actual_value,
                    *self.teardown_layout().index_mut(i as usize),
                );
                {
                    rt::temp!(t, string);
                    expected_str.str(t.p());
                    let a = t.live().c_str();
                    rt::temp!(t_2, string);
                    actual_str.str(t_2.p());
                    v8_fatal(c"Expected: '%s' but got '%s'".p(), rt::va!(a, t_2.live().c_str()))
                }
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn compare_values(
        &self,
        actual: DirectHandle<Object, Handle<Object>>,
        expected: DirectHandle<Object, Handle<Object>>,
        rep: MachineRepresentation,
    ) -> bool {
        match rep {
            MachineRepresentation::Tagged | MachineRepresentation::Float32 | MachineRepresentation::Float64 => {
                Object::strict_equals(actual.deref_object(), expected.deref_object())
            }
            MachineRepresentation::Simd128 => {
                for lane in 0..4i32 {
                    let actual_lane = cast::<Smi, Object, _, TaggedSmi>(
                        cast::<FixedArray, Object, _, Tagged<FixedArray>>(actual.deref_object()).get(lane as u32),
                    )
                    .value();
                    let expected_lane = cast::<Smi, Object, _, TaggedSmi>(
                        cast::<FixedArray, Object, _, Tagged<FixedArray>>(expected.deref_object()).get(lane as u32),
                    )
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
    pub unsafe fn generate_random_moves(&self, size: i32, move_mode: MoveMode) -> Ptr<ParallelMove> {
        let parallel_move = self.main_zone().make(ParallelMove::new(self.main_zone()));
        let mut i: i32 = 0;
        while i < size {
            let rep = self.create_random_machine_representation();
            let source =
                self.create_random_operand(TestEnvironmentOperandConstraint::None, rep, OperandLifetime::Input);
            let mo = MoveOperands::new(
                source,
                self.create_random_operand(
                    TestEnvironmentOperandConstraint::CannotBeConstant,
                    rep,
                    OperandLifetime::Output,
                ),
            );
            // It isn't valid to call `assemble_move` and `assemble_swap` with redundant
            // moves.
            if mo.is_redundant() {
                continue;
            }
            parallel_move.add_move(mo.source_mut(), mo.destination_mut());
            i += 1;
        }
        parallel_move
    }

    /// Generate parallel moves at random. Generate exactly one move for each
    /// available destination operand. Since the output layout is different from
    /// the input layout, this ensures that each destination operand is initialized
    /// with one of the values in the input fixed array.
    #[inline]
    pub unsafe fn generate_random_parallel_moves(&self) -> Ptr<ParallelMove> {
        let parallel_move = self.main_zone().make(ParallelMove::new(self.main_zone()));
        rt::scoped!(vector<AllocatedOperand, allocator<AllocatedOperand>>, destinations = vector::new_copy(self.teardown_layout.p()));
        shuffle::<_, _, u32>(destinations.begin_mut(), destinations.end_mut(), self.rng);
        let mut i: usize = 0;
        while i < destinations.size() {
            let rep = destinations.index_mut(i).representation();
            let source =
                self.create_random_operand(TestEnvironmentOperandConstraint::None, rep, OperandLifetime::Input);
            let mo = MoveOperands::new(source, destinations.index_mut(i).base.base);
            parallel_move.add_move(mo.source_mut(), mo.destination_mut());
            i += 1;
        }
        parallel_move
    }

    #[inline]
    pub unsafe fn generate_random_swaps(&self, size: i32) -> Ptr<ParallelMove> {
        let parallel_move = self.main_zone().make(ParallelMove::new(self.main_zone()));
        let mut i: i32 = 0;
        while i < size {
            let rep = self.create_random_machine_representation();
            let mut lhs = self.create_random_operand(
                TestEnvironmentOperandConstraint::CannotBeConstant,
                rep,
                OperandLifetime::Output,
            );
            let mut rhs = self.create_random_operand(
                TestEnvironmentOperandConstraint::CannotBeConstant,
                rep,
                OperandLifetime::Input,
            );
            let mo = MoveOperands::new(lhs, rhs);
            // It isn't valid to call `assemble_move` and `assemble_swap` with redundant
            // moves.
            if mo.is_redundant() {
                continue;
            }
            // Canonicalize the swap: the register operand has to be the left hand
            // side.
            if lhs.is_stack_slot() || lhs.is_fp_stack_slot() {
                swap_mut(lhs.p(), rhs.p());
            }
            parallel_move.add_move(lhs.p(), rhs.p());
            // Iterate only when a swap was created.
            i += 1;
        }
        parallel_move
    }

    #[inline]
    pub unsafe fn create_random_machine_representation(&self) -> MachineRepresentation {
        let index = self.rng.next_int_with_max(self.supported_reps.size() as i32);
        *self.supported_reps.index_mut(index as usize)
    }

    #[inline]
    pub unsafe fn create_random_operand(
        &self,
        constraint: TestEnvironmentOperandConstraint,
        rep: MachineRepresentation,
        operand_lifetime: OperandLifetime,
    ) -> InstructionOperand {
        // Only generate a Constant if the operand is a source and we have a
        // constant with a compatible representation in stock.
        let generate_constant = !matches!(constraint, TestEnvironmentOperandConstraint::CannotBeConstant)
            && ne(self.allocated_constants.find_mut(rep.p()), self.allocated_constants.end_mut());
        match self.rng.next_int_with_max(if generate_constant { 3 } else { 2 }) {
            0 => return self.create_random_stack_slot_operand_operand_lifetime(rep, operand_lifetime).base.base,
            1 => return self.create_random_register_operand(rep).base.base,
            2 => return self.create_random_constant(rep).base,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn create_random_register_operand(&self, rep: MachineRepresentation) -> AllocatedOperand {
        let index = self.rng.next_int_with_max(self.allocated_registers.index_copy(rep.p()).size() as i32);
        *self.allocated_registers.index_copy(rep.p()).index_mut(index as usize)
    }

    #[inline]
    pub unsafe fn allocated_slots_in(&self) -> Ptr<MapAllocatedOperandVector> { self.allocated_slots_in.p() }

    #[inline]
    pub unsafe fn allocated_slots_out(&self) -> Ptr<MapAllocatedOperandVector> {
        if matches!(self.layout_mode, LayoutMode::PreserveLayout) {
            self.allocated_slots_in.p()
        } else {
            self.allocated_slots_out.p()
        }
    }

    #[inline]
    pub unsafe fn create_random_stack_slot_operand(
        &self,
        rep: MachineRepresentation,
        slots: Ptr<MapAllocatedOperandVector>,
    ) -> AllocatedOperand {
        let index = self.rng.next_int_with_max(self.allocated_slots_in().index_copy(rep.p()).size() as i32);
        *slots.index_copy(rep.p()).index_mut(index as usize)
    }

    #[inline]
    pub unsafe fn create_random_stack_slot_operand_operand_lifetime(
        &self,
        rep: MachineRepresentation,
        operand_lifetime: OperandLifetime,
    ) -> AllocatedOperand {
        self.create_random_stack_slot_operand(
            rep,
            if matches!(operand_lifetime, OperandLifetime::Input) {
                self.allocated_slots_in()
            } else {
                self.allocated_slots_out()
            },
        )
    }

    #[inline]
    pub unsafe fn create_random_constant(&self, rep: MachineRepresentation) -> ConstantOperand {
        let index = self.rng.next_int_with_max(self.allocated_constants.index_copy(rep.p()).size() as i32);
        *self.allocated_constants.index_copy(rep.p()).index_mut(index as usize)
    }

    #[inline]
    pub unsafe fn new_block(zone: Ptr<Zone>, rpo: RpoNumber) -> Ptr<InstructionBlock> {
        zone.make_instruction_block(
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
    pub unsafe fn rng(&self) -> Ptr<RandomNumberGenerator> { self.rng }

    #[inline]
    pub unsafe fn instructions(&self) -> Ptr<InstructionSequence> { self.instructions.p() }

    #[inline]
    pub unsafe fn test_descriptor(&self) -> Ptr<CallDescriptor> { self.test_descriptor }

    #[inline]
    pub unsafe fn stack_slot_count(&self) -> i32 { self.stack_slot_count }

    #[inline]
    pub unsafe fn layout_mode(&self) -> LayoutMode { self.layout_mode }
}

impl rt::Destroy for TestEnvironment {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestEnvironment) { TestEnvironment::destroy(&*this) }
}

/// Wrapper around the CodeGenerator. Code generated by this can
/// only be called using the given `TestEnvironment`.
/// Kept in `v8::internal::compiler` because `CodeGenerator` friends
/// `class CodeGeneratorTester`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTester {
    pub zone: Ptr<Zone>,
    pub info: OptimizedCompilationInfo,
    pub linkage: Linkage,
    pub frame: Frame,
    pub generator: Ptr<CodeGenerator>,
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
        &self,
        environment: Ptr<TestEnvironment>,
        extra_stack_space: i32,
        scratch_spill_slots: i32,
    ) {
        self.m().zone = environment.main_zone();
        self.info.construct(
            string_view::of(c"test"),
            environment.main_zone(),
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        self.m().linkage = Linkage::new(environment.test_descriptor());
        self.frame.construct(
            environment.test_descriptor().calculate_fixed_frame_size(CodeKind::FOR_TESTING),
            environment.main_zone(),
        );
        self.m().spill_slots = VectorLocationOperand::new();
        self.m().first_scratch_spill_slot = 0;
        // Pick half of the stack parameters at random and move them into spill
        // slots, separated by `extra_stack_space` bytes.
        // When testing a move with stack slots using check_assemble_move or
        // check_assemble_swap, we'll transparently make use of local spill slots
        // instead of stack parameters for those that were picked. This allows us to
        // test negative, positive, far and near ranges.
        if matches!(environment.layout_mode(), LayoutMode::PreserveLayout) {
            let mut i: i32 = 0;
            while i < environment.stack_slot_count() / 2 {
                let rep = environment.create_random_machine_representation();
                let mut old_slot = LocationOperand::cast_instruction_operand(Ptr::to(
                    &mut environment
                        .create_random_stack_slot_operand_operand_lifetime(rep, OperandLifetime::Input)
                        .base
                        .base,
                ));
                // Do not pick the same slot twice.
                if !eq_wrap_iter(self.get_spill_slot(old_slot.p().cast()), self.spill_slots.end_mut()) {
                    continue;
                }
                let new_slot = AllocatedOperand::new(
                    LocationKind::STACK_SLOT,
                    rep,
                    self.frame.allocate_spill_slot(get_slot_size_in_bytes(rep), 0, false),
                )
                .base;
                // Artificially create space on the stack by allocating a new slot.
                if extra_stack_space > 0 {
                    self.frame.allocate_spill_slot(extra_stack_space, 0, false);
                }
                self.spill_slots
                    .emplace_back_with_2_args::<Ptr<LocationOperand>, Ptr<LocationOperand>, _, _>(old_slot, new_slot);
                i += 1;
            }
        }
        if scratch_spill_slots > 0 {
            let end_slot = self.frame.allocate_spill_slot(
                scratch_spill_slots.wrapping_mul(SYSTEM_POINTER_SIZE),
                SIMD128_SIZE,
                false,
            );
            self.m().first_scratch_spill_slot = end_slot.wrapping_sub(scratch_spill_slots).wrapping_add(1);
        }
        let max_unoptimized_frame_height: usize = 0;
        let max_pushed_argument_count: usize = 0;
        {
            let mut t = rt::room!(AssemblerOptions);
            let p = rt::operator_new(size_of::<CodeGenerator>()).cast::<CodeGenerator>();
            p.construct(
                environment.main_zone(),
                self.frame.p(),
                self.linkage.p(),
                environment.instructions(),
                self.info.p(),
                environment.main_isolate(),
                optional_3::new(),
                NO_SOURCE_POSITION,
                Ptr::null(),
                {
                    t = AssemblerOptions::default(environment.main_isolate());
                    t.p()
                },
                builtin::NoBuiltinId,
                max_unoptimized_frame_height,
                max_pushed_argument_count,
                Ptr::null(),
            );
            self.m().generator = p;
        }
        self.generator.masm().code_entry();
        // Force a frame to be created.
        self.generator.frame_access_state().mark_has_frame(true);
        self.generator.assemble_construct_frame();
        // TODO(all): Generate a stack check here so that we fail gracefully if the
        // frame is too big.

        // Move chosen stack parameters into spill slots.
        for mut move_ in rt::values(self.spill_slots.begin_mut().__i, self.spill_slots.end_mut().__i) {
            self.generator.assemble_move(move_.first.p().cast(), move_.second.p().cast());
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.generator.is_null() {
            self.generator.delete();
        }
        self.spill_slots.destroy();
        self.info.destroy();
    }

    #[inline]
    pub unsafe fn assemble_construct_frame_for_test(generator: Ptr<CodeGenerator>) {
        generator.masm().code_entry();
        generator.frame_access_state().mark_has_frame(true);
        generator.assemble_construct_frame();
    }

    #[inline]
    pub unsafe fn get_spill_slot(
        &self,
        op: Ptr<InstructionOperand>,
    ) -> __wrap_iter<Ptr<pair<LocationOperand, LocationOperand>>> {
        if op.is_any_stack_slot() {
            let slot = LocationOperand::cast_instruction_operand(op);
            find_if::<_, pair<LocationOperand, LocationOperand>, _>(
                self.spill_slots.begin_mut(),
                self.spill_slots.end_mut(),
                move |moved_pair: pair<LocationOperand, LocationOperand>| moved_pair.first.index() == slot.index(),
            )
        } else {
            self.spill_slots.end_mut()
        }
    }

    /// If the operand corresponds to a spill slot, return it. Else just pass it
    /// through.
    #[inline]
    pub unsafe fn maybe_translate_slot(&self, op: Ptr<InstructionOperand>) -> Ptr<InstructionOperand> {
        let it = self.get_spill_slot(op);
        if !eq_wrap_iter(it, self.spill_slots.end_mut()) {
            // The second element is the spill slot associated with op.
            it.second.p().cast()
        } else {
            op
        }
    }

    #[inline]
    pub unsafe fn create_tail_call(&self, first_unused_stack_slot: i32) -> Ptr<Instruction> {
        let unpadded_stack_param_slots = first_unused_stack_slot.wrapping_sub(RETURN_ADDRESS_STACK_SLOT_COUNT);
        let mut callee: [InstructionOperand; 3] = [
            AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineRepresentation::Tagged,
                RETURN_REGISTER0.code() as i32,
            )
            .base
            .base,
            ImmediateOperand::new(ImmediateType::INLINE_INT32, unpadded_stack_param_slots).base,
            ImmediateOperand::new(ImmediateType::INLINE_INT32, first_unused_stack_slot).base,
        ];
        let tail_call = Instruction::make_with_output_count(
            self.zone,
            ArchOpcode::ArchTailCallCodeObject as u32,
            0,
            Ptr::null(),
            arraysize!(callee),
            callee.p().cast(),
            0,
            Ptr::null(),
        );
        tail_call
    }

    #[inline]
    pub unsafe fn check_assemble_tail_call_gaps(
        &self,
        instr: Ptr<Instruction>,
        first_unused_stack_slot: i32,
        push_type: CodeGeneratorTesterPushTypeFlag,
    ) {
        self.generator.assemble_tail_call_before_gap(instr, first_unused_stack_slot);
        let supported = (push_type & CodeGenerator::SCALAR_PUSH) == push_type;
        if supported {
            // Architectures supporting folding adjacent pushes should now have
            // resolved all moves.
            let range = *instr.parallel_moves_mut().offset(GapPosition::FIRST_GAP_POSITION as isize);
            for move_ in rt::each(range.begin_mut(), range.end_mut()) {
                check!((*move_).is_eliminated(), c"move->IsEliminated()");
            }
        }
        self.generator.assemble_gaps(instr);
        self.generator.assemble_tail_call_after_gap(instr, first_unused_stack_slot);
    }

    #[inline]
    pub unsafe fn check_assemble_move(&self, source: Ptr<InstructionOperand>, destination: Ptr<InstructionOperand>) {
        let start = self.generator.masm().pc_offset();
        self.generator.assemble_move(self.maybe_translate_slot(source), self.maybe_translate_slot(destination));
        check!(self.generator.masm().pc_offset() > start, c"generator_->masm()->pc_offset() > start");
    }

    #[inline]
    pub unsafe fn check_assemble_moves(&self, moves: Ptr<ParallelMove>) {
        for m in rt::values(moves.begin_mut(), moves.end_mut()) {
            m.set_source(*self.maybe_translate_slot(m.source_mut()));
            m.set_destination(*self.maybe_translate_slot(m.destination_mut()));
        }
        self.generator.resolver().resolve(moves);
    }

    #[inline]
    pub unsafe fn check_assemble_swap(&self, source: Ptr<InstructionOperand>, destination: Ptr<InstructionOperand>) {
        let start = self.generator.masm().pc_offset();
        self.generator.assemble_swap(self.maybe_translate_slot(source), self.maybe_translate_slot(destination));
        check!(self.generator.masm().pc_offset() > start, c"generator_->masm()->pc_offset() > start");
    }

    #[inline]
    pub unsafe fn finalize(&self) -> Handle_2<Code> {
        self.generator.finish_code();
        self.generator.safepoints().emit(self.generator.masm().cast(), self.frame.get_total_frame_slot_count());
        self.generator.maybe_emit_out_of_line_constant_pool();
        self.generator.finalize_code().to_handle_checked()
    }

    #[inline]
    pub unsafe fn finalize_for_executing(&self) -> Handle_2<Code> {
        // The test environment expects us to have performed moves on stack
        // parameters. However, some of them are mapped to local spill slots. They
        // should be moved back into stack parameters so their values are passed
        // along to the `teardown` function.
        for mut move_ in rt::values(self.spill_slots.begin_mut().__i, self.spill_slots.end_mut().__i) {
            self.generator.assemble_move(move_.second.p().cast(), move_.first.p().cast());
        }
        let sequence = self.generator.instructions();
        sequence.start_block(RpoNumber::from_int(0));
        // The environment expects this code to tail-call to its first parameter
        // placed in `RETURN_REGISTER0`.
        sequence.add_instruction(Instruction::make(self.zone, ArchOpcode::ArchPrepareTailCall as u32));
        let unpadded_stack_param_slots =
            self.linkage.get_incoming_descriptor().get_offset_to_first_unused_stack_slot().wrapping_sub(1);
        let mut callee: [InstructionOperand; 4] = [
            AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineRepresentation::Tagged,
                RETURN_REGISTER0.code() as i32,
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
            self.zone,
            ArchOpcode::ArchTailCallCodeObject as u32,
            0,
            Ptr::null(),
            arraysize!(callee),
            callee.p().cast(),
            0,
            Ptr::null(),
        );
        sequence.add_instruction(tail_call);
        sequence.end_block(RpoNumber::from_int(0));
        self.generator.assemble_block(sequence.instruction_block_at_mut(RpoNumber::from_int(0)));
        self.finalize()
    }
}

pub const FIRST_UNUSED_STACK_SLOT: i32 = RETURN_ADDRESS_STACK_SLOT_COUNT;

impl CodeGeneratorTester {
    #[inline]
    pub unsafe fn first_scratch_spill_slot(&self) -> i32 { self.first_scratch_spill_slot }
}

impl rt::Destroy for CodeGeneratorTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeGeneratorTester) { CodeGeneratorTester::destroy(&*this) }
}

pub const EXTRA_SPACE: i32 = 1 * KB;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestFuzzAssembleMoveTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(CodeGeneratorTestFuzzAssembleMoveTest, base: TestWithNativeContextAndZone);

impl CodeGeneratorTestFuzzAssembleMoveTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            env = TestEnvironment::construct(TestWithIsolate::i_isolate(self), self.zone(), LayoutMode::PreserveLayout)
        );
        let state_in = env.generate_initial_state();
        let moves = env.generate_random_moves(1000, MoveMode::SequentialMoves);
        let expected = env.simulate_sequential_moves(moves, DirectHandle::from_handle(state_in));
        // Test small and potentially large ranges separately.
        let mut t = rt::room!([i32; 2]);
        *t.p().cast::<i32>().m() = 0;
        *t.p().cast::<i32>().add(1).m() = EXTRA_SPACE;
        let range = initializer_list::<i32>::of(t.p().raw());
        for extra_space in rt::values(range.begin(), range.end()) {
            rt::object!(c = CodeGeneratorTester::construct(env, extra_space, 0));
            for m in rt::values(moves.begin_mut(), moves.end_mut()) {
                c.check_assemble_move(m.source_mut(), m.destination_mut());
            }
            let test = c.finalize_for_executing();
            if FlagValues::PRINT_CODE.to_value() {
                print(test.deref().base.base);
            }
            let actual = env.run(test, state_in);
            env.check_state(actual, expected);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"FuzzAssembleMove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1428)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1428), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1428), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGeneratorTestFuzzAssembleMoveTest>(TestFactoryImpl::<CodeGeneratorTestFuzzAssembleMoveTest>::new_code_generator_test_fuzz_assemble_move_test())).0).release().cast())
    };
}

impl CodeGeneratorTestFuzzAssembleMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_MOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGeneratorTestFuzzAssembleMoveTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Test integration with the gap resolver by resolving parallel moves first.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestFuzzAssembleParallelMoveTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(CodeGeneratorTestFuzzAssembleParallelMoveTest, base: TestWithNativeContextAndZone);

impl CodeGeneratorTestFuzzAssembleParallelMoveTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            env = TestEnvironment::construct(TestWithIsolate::i_isolate(self), self.zone(), LayoutMode::ChangeLayout)
        );
        let state_in = env.generate_initial_state();
        let moves = env.generate_random_parallel_moves();
        let state_out = env.simulate_parallel_moves(moves, DirectHandle::from_handle(state_in));
        rt::object!(c = CodeGeneratorTester::construct(env, 0, 0));
        // The gap resolver modifies the parallel move in-place. Copy and restore
        // it after assembling.
        c.check_assemble_moves(moves);
        let test = c.finalize_for_executing();
        if FlagValues::PRINT_CODE.to_value() {
            print(test.deref().base.base);
        }
        let actual = env.run(test, state_in);
        env.check_state(actual, state_out);
    }
}

pub static CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_PARALLEL_MOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_fuzz_assemble_parallel_move_test_test_info() {
    *CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_PARALLEL_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"FuzzAssembleParallelMove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1456)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1456), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1456), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGeneratorTestFuzzAssembleParallelMoveTest>(TestFactoryImpl::<CodeGeneratorTestFuzzAssembleParallelMoveTest>::new_code_generator_test_fuzz_assemble_parallel_move_test())).0).release().cast())
    };
}

impl CodeGeneratorTestFuzzAssembleParallelMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_PARALLEL_MOVE_TEST_VTABLE));
        // Test integration with the gap resolver by resolving parallel moves first.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGeneratorTestFuzzAssembleParallelMoveTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestFuzzAssembleSwapTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(CodeGeneratorTestFuzzAssembleSwapTest, base: TestWithNativeContextAndZone);

impl CodeGeneratorTestFuzzAssembleSwapTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            env = TestEnvironment::construct(TestWithIsolate::i_isolate(self), self.zone(), LayoutMode::PreserveLayout)
        );
        let state_in = env.generate_initial_state();
        let swaps = env.generate_random_swaps(1000);
        let expected = env.simulate_swaps(swaps, DirectHandle::from_handle(state_in));
        // Test small and potentially large ranges separately.
        let mut t = rt::room!([i32; 2]);
        *t.p().cast::<i32>().m() = 0;
        *t.p().cast::<i32>().add(1).m() = EXTRA_SPACE;
        let range = initializer_list::<i32>::of(t.p().raw());
        for extra_space in rt::values(range.begin(), range.end()) {
            rt::object!(c = CodeGeneratorTester::construct(env, extra_space, 0));
            for s in rt::values(swaps.begin_mut(), swaps.end_mut()) {
                c.check_assemble_swap(s.source_mut(), s.destination_mut());
            }
            let test = c.finalize_for_executing();
            if FlagValues::PRINT_CODE.to_value() {
                print(test.deref().base.base);
            }
            let actual = env.run(test, state_in);
            env.check_state(actual, expected);
        }
    }
}

pub static CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_SWAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_fuzz_assemble_swap_test_test_info() {
    *CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_SWAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"FuzzAssembleSwap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1479)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1479), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1479), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGeneratorTestFuzzAssembleSwapTest>(TestFactoryImpl::<CodeGeneratorTestFuzzAssembleSwapTest>::new_code_generator_test_fuzz_assemble_swap_test())).0).release().cast())
    };
}

impl CodeGeneratorTestFuzzAssembleSwapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_SWAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGeneratorTestFuzzAssembleSwapTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestFuzzAssembleMoveAndSwapTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(CodeGeneratorTestFuzzAssembleMoveAndSwapTest, base: TestWithNativeContextAndZone);

impl CodeGeneratorTestFuzzAssembleMoveAndSwapTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            env = TestEnvironment::construct(TestWithIsolate::i_isolate(self), self.zone(), LayoutMode::PreserveLayout)
        );
        let state_in = env.generate_initial_state();
        let state_in_len = *Ptr::to(&mut state_in.length()).value_move();
        let mut expected = <DirectHandle<FixedArray>>::from_handle(env.main_isolate().factory().new_fixed_array(
            state_in_len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // Test small and potentially large ranges separately.
        let mut t = rt::room!([i32; 2]);
        *t.p().cast::<i32>().m() = 0;
        *t.p().cast::<i32>().add(1).m() = EXTRA_SPACE;
        let range = initializer_list::<i32>::of(t.p().raw());
        for extra_space in rt::values(range.begin(), range.end()) {
            rt::object!(c = CodeGeneratorTester::construct(env, extra_space, 0));
            <TaggedArrayBase<FixedArray, Object>>::copy_elements(
                env.main_isolate(),
                expected.deref(),
                0,
                state_in.deref(),
                0,
                state_in_len,
                DEFAULT_MODE,
            );
            for _ in 0..1000i32 {
                // Randomly alternate between swaps and moves.
                if env.rng().next_int_with_max(2) == 0 {
                    let move_ = env.generate_random_moves(1, MoveMode::SequentialMoves);
                    expected = env.simulate_sequential_moves(move_, expected);
                    c.check_assemble_move((*move_.at_mut(0)).source_mut(), (*move_.at_mut(0)).destination_mut());
                } else {
                    let swap = env.generate_random_swaps(1);
                    expected = env.simulate_swaps(swap, expected);
                    c.check_assemble_swap((*swap.at_mut(0)).source_mut(), (*swap.at_mut(0)).destination_mut());
                }
            }
            let test = c.finalize_for_executing();
            if FlagValues::PRINT_CODE.to_value() {
                print(test.deref().base.base);
            }
            let actual = env.run(test, state_in);
            env.check_state(actual, expected);
        }
    }
}

pub static CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_MOVE_AND_SWAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_fuzz_assemble_move_and_swap_test_test_info() {
    *CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_MOVE_AND_SWAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"FuzzAssembleMoveAndSwap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1505)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1505), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1505), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGeneratorTestFuzzAssembleMoveAndSwapTest>(TestFactoryImpl::<CodeGeneratorTestFuzzAssembleMoveAndSwapTest>::new_code_generator_test_fuzz_assemble_move_and_swap_test())).0).release().cast())
    };
}

impl CodeGeneratorTestFuzzAssembleMoveAndSwapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_GENERATOR_TEST_FUZZ_ASSEMBLE_MOVE_AND_SWAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGeneratorTestFuzzAssembleMoveAndSwapTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestAssembleTailCallGapTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(CodeGeneratorTestAssembleTailCallGapTest, base: TestWithNativeContextAndZone);

impl CodeGeneratorTestAssembleTailCallGapTest {
    pub unsafe fn test_body(&self) {
        let conf = Ptr::new(rt::known(*GET_REG_CONFIG.p())());
        rt::object!(
            env = TestEnvironment::construct(TestWithIsolate::i_isolate(self), self.zone(), LayoutMode::PreserveLayout)
        );
        // This test assumes at least 4 registers are allocatable.
        check_le!(4, conf.num_allocatable_general_registers(), c"4 <= conf->num_allocatable_general_registers()");
        let r0 = AllocatedOperand::new(
            LocationKind::REGISTER,
            MachineRepresentation::Tagged,
            conf.get_allocatable_general_code(0),
        );
        let r1 = AllocatedOperand::new(
            LocationKind::REGISTER,
            MachineRepresentation::Tagged,
            conf.get_allocatable_general_code(1),
        );
        let r2 = AllocatedOperand::new(
            LocationKind::REGISTER,
            MachineRepresentation::Tagged,
            conf.get_allocatable_general_code(2),
        );
        let r3 = AllocatedOperand::new(
            LocationKind::REGISTER,
            MachineRepresentation::Tagged,
            conf.get_allocatable_general_code(3),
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
            let instr = c.create_tail_call(RETURN_ADDRESS_STACK_SLOT_COUNT + 4);
            instr
                .get_or_create_parallel_move(GapPosition::FIRST_GAP_POSITION, env.main_zone())
                .add_move(r3.base.base.p(), slot_0.base.base.p());
            instr
                .get_or_create_parallel_move(GapPosition::FIRST_GAP_POSITION, env.main_zone())
                .add_move(r2.base.base.p(), slot_1.base.base.p());
            instr
                .get_or_create_parallel_move(GapPosition::FIRST_GAP_POSITION, env.main_zone())
                .add_move(r1.base.base.p(), slot_2.base.base.p());
            instr
                .get_or_create_parallel_move(GapPosition::FIRST_GAP_POSITION, env.main_zone())
                .add_move(r0.base.base.p(), slot_3.base.base.p());
            c.check_assemble_tail_call_gaps(
                instr,
                RETURN_ADDRESS_STACK_SLOT_COUNT + 4,
                CodeGeneratorTester::REGISTER_PUSH,
            );
            let code = <DirectHandle<Code>>::from_handle(c.finalize());
            if FlagValues::PRINT_CODE.to_value() {
                print(code.deref().base.base);
            }
        }
        {
            // Generate a series of stack pushes only.
            rt::object!(c = CodeGeneratorTester::construct(env, 0, 0));
            let instr = c.create_tail_call(RETURN_ADDRESS_STACK_SLOT_COUNT + 4);
            instr
                .get_or_create_parallel_move(GapPosition::FIRST_GAP_POSITION, env.main_zone())
                .add_move(slot_minus_4.base.base.p(), slot_0.base.base.p());
            instr
                .get_or_create_parallel_move(GapPosition::FIRST_GAP_POSITION, env.main_zone())
                .add_move(slot_minus_3.base.base.p(), slot_1.base.base.p());
            instr
                .get_or_create_parallel_move(GapPosition::FIRST_GAP_POSITION, env.main_zone())
                .add_move(slot_minus_2.base.base.p(), slot_2.base.base.p());
            instr
                .get_or_create_parallel_move(GapPosition::FIRST_GAP_POSITION, env.main_zone())
                .add_move(slot_minus_1.base.base.p(), slot_3.base.base.p());
            c.check_assemble_tail_call_gaps(
                instr,
                RETURN_ADDRESS_STACK_SLOT_COUNT + 4,
                CodeGeneratorTester::STACK_SLOT_PUSH,
            );
            let code = <DirectHandle<Code>>::from_handle(c.finalize());
            if FlagValues::PRINT_CODE.to_value() {
                print(code.deref().base.base);
            }
        }
        // Generate a mix of stack and register pushes.
        rt::object!(c = CodeGeneratorTester::construct(env, 0, 0));
        let instr = c.create_tail_call(RETURN_ADDRESS_STACK_SLOT_COUNT + 4);
        instr
            .get_or_create_parallel_move(GapPosition::FIRST_GAP_POSITION, env.main_zone())
            .add_move(slot_minus_2.base.base.p(), slot_0.base.base.p());
        instr
            .get_or_create_parallel_move(GapPosition::FIRST_GAP_POSITION, env.main_zone())
            .add_move(r1.base.base.p(), slot_1.base.base.p());
        instr
            .get_or_create_parallel_move(GapPosition::FIRST_GAP_POSITION, env.main_zone())
            .add_move(slot_minus_1.base.base.p(), slot_2.base.base.p());
        instr
            .get_or_create_parallel_move(GapPosition::FIRST_GAP_POSITION, env.main_zone())
            .add_move(r0.base.base.p(), slot_3.base.base.p());
        c.check_assemble_tail_call_gaps(instr, RETURN_ADDRESS_STACK_SLOT_COUNT + 4, CodeGeneratorTester::SCALAR_PUSH);
        let code = <DirectHandle<Code>>::from_handle(c.finalize());
        if FlagValues::PRINT_CODE.to_value() {
            print(code.deref().base.base);
        }
    }
}

pub static CODE_GENERATOR_TEST_ASSEMBLE_TAIL_CALL_GAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_assemble_tail_call_gap_test_test_info() {
    *CODE_GENERATOR_TEST_ASSEMBLE_TAIL_CALL_GAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AssembleTailCallGap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1545)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1545), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1545), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGeneratorTestAssembleTailCallGapTest>(TestFactoryImpl::<CodeGeneratorTestAssembleTailCallGapTest>::new_code_generator_test_assemble_tail_call_gap_test())).0).release().cast())
    };
}

/// Avoid slot 0 for architectures which use it store the return address.
pub const FIRST_SLOT: i32 = RETURN_ADDRESS_STACK_SLOT_COUNT;

impl CodeGeneratorTestAssembleTailCallGapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_GENERATOR_TEST_ASSEMBLE_TAIL_CALL_GAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGeneratorTestAssembleTailCallGapTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestPopTempStackSlotsTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(CodeGeneratorTestPopTempStackSlotsTest, base: TestWithNativeContextAndZone);

impl CodeGeneratorTestPopTempStackSlotsTest {
    pub unsafe fn test_body(&self) {
        if SYSTEM_POINTER_SIZE == 8 && !test_simd128_moves() {
            return;
        }
        let two_slot_rep: MachineRepresentation =
            if SYSTEM_POINTER_SIZE == 8 { MachineRepresentation::Simd128 } else { MachineRepresentation::Float64 };
        rt::object!(
            env = TestEnvironment::construct(TestWithIsolate::i_isolate(self), self.zone(), LayoutMode::PreserveLayout)
        );
        let state_in = env.generate_initial_state();
        // Test both a small number of temporary stack slots and a larger count whose
        // byte size exceeds 4095 and is not a multiple of 4096.
        let mut t = rt::room!([i32; 2]);
        *t.p().cast::<i32>().m() = 4;
        *t.p().cast::<i32>().add(1).m() = 260;
        let range = initializer_list::<i32>::of(t.p().raw());
        for num_cycles in rt::values(range.begin(), range.end()) {
            let scratch_slots = num_cycles.wrapping_mul(4);
            rt::object!(c = CodeGeneratorTester::construct(env, 0, scratch_slots));
            let moves = self.zone().make(ParallelMove::new(self.zone()));
            for i in 0..num_cycles {
                let base = c.first_scratch_spill_slot().wrapping_add(i.wrapping_mul(4));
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
                moves.add_move(pair_lo.base.base.p(), pair_hi.base.base.p());
                moves.add_move(slot_2.base.base.p(), slot_0.base.base.p());
                moves.add_move(slot_3.base.base.p(), slot_1.base.base.p());
            }
            c.check_assemble_moves(moves);
            let test = c.finalize_for_executing();
            if FlagValues::PRINT_CODE.to_value() {
                print(test.deref().base.base);
            }
            let actual = env.run(test, state_in);
            env.check_state(actual, DirectHandle::from_handle(state_in));
        }
    }
}

pub static CODE_GENERATOR_TEST_POP_TEMP_STACK_SLOTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_pop_temp_stack_slots_test_test_info() {
    *CODE_GENERATOR_TEST_POP_TEMP_STACK_SLOTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"PopTempStackSlots".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1681)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1681), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1681), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGeneratorTestPopTempStackSlotsTest>(TestFactoryImpl::<CodeGeneratorTestPopTempStackSlotsTest>::new_code_generator_test_pop_temp_stack_slots_test())).0).release().cast())
    };
}

impl CodeGeneratorTestPopTempStackSlotsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_GENERATOR_TEST_POP_TEMP_STACK_SLOTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGeneratorTestPopTempStackSlotsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestTurboFanFrameSlotAlignmentTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(CodeGeneratorTestTurboFanFrameSlotAlignmentTest, base: TestWithNativeContextAndZone);

impl CodeGeneratorTestTurboFanFrameSlotAlignmentTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            env = TestEnvironment::construct(TestWithIsolate::i_isolate(self), self.zone(), LayoutMode::PreserveLayout)
        );
        let isolate = env.main_isolate();
        let mut linkage = Linkage::new(env.test_descriptor());
        // Test both odd fixed headers (JSFunction = 5 slots, Stub = 3 slots)
        // and even fixed headers (CFunction = 2 slots, Wasm = 4 slots).
        let mut t = rt::room!([i32; 4]);
        *t.p().cast::<i32>().m() = 2;
        *t.p().cast::<i32>().add(1).m() = 3;
        *t.p().cast::<i32>().add(2).m() = 4;
        *t.p().cast::<i32>().add(3).m() = 5;
        let range = initializer_list::<i32>::of(t.p().raw());
        for fixed_slots in rt::values(range.begin(), range.end()) {
            rt::local!(t_2, [i32; 5]);
            *t_2.cast::<i32>().m() = 0;
            *t_2.cast::<i32>().add(1).m() = 1;
            *t_2.cast::<i32>().add(2).m() = 2;
            *t_2.cast::<i32>().add(3).m() = 3;
            *t_2.cast::<i32>().add(4).m() = 4;
            let range_2 = initializer_list::<i32>::of(t_2.raw());
            for spill_slots in rt::values(range_2.begin(), range_2.end()) {
                let mut t_3 = rt::room!([i32; 4]);
                *t_3.p().cast::<i32>().m() = 0;
                *t_3.p().cast::<i32>().add(1).m() = 1;
                *t_3.p().cast::<i32>().add(2).m() = 2;
                *t_3.p().cast::<i32>().add(3).m() = 3;
                let range_3 = initializer_list::<i32>::of(t_3.p().raw());
                for return_slots in rt::values(range_3.begin(), range_3.end()) {
                    rt::object!(local_zone = Zone::construct(isolate.allocator(), c"TestBody".p()));
                    rt::local!(frame = Frame::construct(fixed_slots, local_zone));
                    for _ in 0..spill_slots {
                        frame.allocate_spill_slot(SYSTEM_POINTER_SIZE, 0, false);
                    }
                    frame.ensure_return_slots(return_slots);
                    rt::object!(
                        info = OptimizedCompilationInfo::construct(
                            string_view::of(c"test"),
                            local_zone,
                            CodeKind::FOR_TESTING,
                            builtin::NoBuiltinId
                        )
                    );
                    rt::object!(
                        codegen = CodeGenerator::construct(
                            local_zone,
                            frame,
                            linkage.p(),
                            env.instructions(),
                            info,
                            isolate,
                            optional_3::new(),
                            NO_SOURCE_POSITION,
                            Ptr::null(),
                            Ptr::to(&mut AssemblerOptions::default(isolate)),
                            builtin::NoBuiltinId,
                            0,
                            0,
                            Ptr::null()
                        )
                    );
                    // finish_frame() has now run via CodeGenerator's constructor.
                    check_eq!(
                        fixed_slots.wrapping_add(spill_slots).wrapping_add(return_slots),
                        frame.get_total_frame_slot_count(),
                        c"fixed_slots + spill_slots + return_slots == frame.GetTotalFrameSlotCount()"
                    );
                    check_eq!(
                        return_slots,
                        frame.get_return_slot_count(),
                        c"return_slots == frame.GetReturnSlotCount()"
                    );
                    CodeGeneratorTester::assemble_construct_frame_for_test(codegen);
                }
            }
        }
    }
}

pub static CODE_GENERATOR_TEST_TURBO_FAN_FRAME_SLOT_ALIGNMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_generator_test_turbo_fan_frame_slot_alignment_test_test_info() {
    *CODE_GENERATOR_TEST_TURBO_FAN_FRAME_SLOT_ALIGNMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TurboFanFrameSlotAlignment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1730)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1730), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1730), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGeneratorTestTurboFanFrameSlotAlignmentTest>(TestFactoryImpl::<CodeGeneratorTestTurboFanFrameSlotAlignmentTest>::new_code_generator_test_turbo_fan_frame_slot_alignment_test())).0).release().cast())
    };
}

impl CodeGeneratorTestTurboFanFrameSlotAlignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_GENERATOR_TEST_TURBO_FAN_FRAME_SLOT_ALIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGeneratorTestTurboFanFrameSlotAlignmentTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveCycleMixedRepTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(CodeGeneratorTestGapMoveCycleMixedRepTest, base: TestWithNativeContextAndZone);

impl CodeGeneratorTestGapMoveCycleMixedRepTest {
    pub unsafe fn test_body(&self) {
        let run_cycle_check = move |src_rep: MachineRepresentation,
                                    dst_rep: MachineRepresentation,
                                    kind: CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind,
                                    check_slot_idx: i32| {
            let _handles = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
            let isolate = TestWithIsolate::i_isolate(self);
            rt::object!(local_zone = Zone::construct(isolate.allocator(), c"operator()".p()));
            let zone = local_zone;
            let sig_builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 0);
            sig_builder.add_return(MachineType::IntPtr());
            let desc = Linkage::get_simplified_c_descriptor(
                zone,
                sig_builder.get(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            );
            let mut linkage = Linkage::new(desc);
            let mut blocks = InstructionBlocks::new(zone);
            let block = zone.make_instruction_block(
                zone,
                RpoNumber::from_int(0),
                RpoNumber::invalid(),
                RpoNumber::invalid(),
                RpoNumber::invalid(),
                false,
                false,
            );
            block.mark_needs_frame();
            block.mark_must_construct_frame();
            blocks.push_back_copy(block.p());
            rt::object!(sequence = InstructionSequence::construct(isolate, zone, blocks.p()));
            rt::local!(frame = Frame::construct(desc.calculate_fixed_frame_size(CodeKind::FOR_TESTING), zone));
            // Bracket s1 and s2 with canary slots. Multi-slot stores grow toward
            // smaller slot indices (higher addresses), so an over-wide store into
            // narrow s2_dst overwrites pad_slot1.
            let s2_bytes = SYSTEM_POINTER_SIZE.max(element_size_in_bytes(dst_rep));
            let pad_slot0 = frame.allocate_spill_slot(SYSTEM_POINTER_SIZE, 0, false);
            let s1_index = frame.allocate_spill_slot(SIMD128_SIZE, 0, false);
            let pad_slot1 = frame.allocate_spill_slot(SYSTEM_POINTER_SIZE, 0, false);
            let s2_index = frame.allocate_spill_slot(s2_bytes, 0, false);
            let pad_slot2 = frame.allocate_spill_slot(SYSTEM_POINTER_SIZE, 0, false);
            let s1_slots = SIMD128_SIZE / SYSTEM_POINTER_SIZE;
            let s2_slots = s2_bytes / SYSTEM_POINTER_SIZE;
            let s1_hi_slot = s1_index.wrapping_sub(s1_slots).wrapping_add(1);
            let config = RegisterConfiguration::default();
            let allocated_regs = zone.make_bit_vector(config.num_general_registers(), zone);
            let range = desc.callee_saved_registers();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let reg = begin.deref();
                if config.is_allocatable_general_code(reg.code() as i32) {
                    (*allocated_regs).add(reg.code() as i32);
                    break;
                }
                begin.inc();
            }
            frame.set_allocated_registers(allocated_regs);
            let allocated_double_regs = zone.make_bit_vector(config.num_double_registers(), zone);
            (*allocated_double_regs).add(config.get_allocatable_double_code(0));
            (*allocated_double_regs).add(config.get_allocatable_double_code(1));
            frame.set_allocated_double_registers(allocated_double_regs);
            sequence.start_block(RpoNumber::from_int(0));
            let add_ptr_constant = move |val: isize| -> ConstantOperand {
                let vreg = sequence.next_virtual_register();
                sequence.add_constant(vreg, Constant::new(val));
                ConstantOperand::new(vreg)
            };
            let canary0_op: ConstantOperand = add_ptr_constant(TEST_BODY_CANARY0);
            let canary1_op: ConstantOperand = add_ptr_constant(TEST_BODY_CANARY1);
            let canary2_op: ConstantOperand = add_ptr_constant(TEST_BODY_CANARY2);
            let payload_op: ConstantOperand = add_ptr_constant(TEST_BODY_PAYLOAD);
            let payload2_op: ConstantOperand = add_ptr_constant(TEST_BODY_PAYLOAD2);
            let zero_fp_vreg = sequence.next_virtual_register();
            sequence.add_constant(zero_fp_vreg, Constant::from_f64(0.0));
            let fp0_s128 = AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineRepresentation::Simd128,
                config.get_allocatable_double_code(0),
            );
            let fp0_src = AllocatedOperand::new(LocationKind::REGISTER, src_rep, config.get_allocatable_double_code(0));
            let fp1_f64 = AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineRepresentation::Float64,
                config.get_allocatable_double_code(1),
            );
            let fp1_s128 = AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineRepresentation::Simd128,
                config.get_allocatable_double_code(1),
            );
            let fp1_dst = AllocatedOperand::new(LocationKind::REGISTER, dst_rep, config.get_allocatable_double_code(1));
            let s1_op = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, s1_index);
            let s2_dst = AllocatedOperand::new(LocationKind::STACK_SLOT, dst_rep, s2_index);
            let init_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
            let init_moves = init_nop.get_or_create_parallel_move(GapPosition::START, zone);
            init_moves.add_move(
                canary0_op.base.p(),
                Ptr::to(
                    &mut AllocatedOperand::new(
                        LocationKind::STACK_SLOT,
                        MachineType::PointerRepresentation(),
                        pad_slot0,
                    )
                    .base
                    .base,
                ),
            );
            init_moves.add_move(
                canary1_op.base.p(),
                Ptr::to(
                    &mut AllocatedOperand::new(
                        LocationKind::STACK_SLOT,
                        MachineType::PointerRepresentation(),
                        pad_slot1,
                    )
                    .base
                    .base,
                ),
            );
            init_moves.add_move(
                canary2_op.base.p(),
                Ptr::to(
                    &mut AllocatedOperand::new(
                        LocationKind::STACK_SLOT,
                        MachineType::PointerRepresentation(),
                        pad_slot2,
                    )
                    .base
                    .base,
                ),
            );
            for i in 0..s1_slots {
                init_moves.add_move(
                    payload_op.base.p(),
                    Ptr::to(
                        &mut AllocatedOperand::new(
                            LocationKind::STACK_SLOT,
                            MachineType::PointerRepresentation(),
                            s1_index.wrapping_sub(i),
                        )
                        .base
                        .base,
                    ),
                );
            }
            for i in 0..s2_slots {
                init_moves.add_move(
                    payload2_op.base.p(),
                    Ptr::to(
                        &mut AllocatedOperand::new(
                            LocationKind::STACK_SLOT,
                            MachineType::PointerRepresentation(),
                            s2_index.wrapping_sub(i),
                        )
                        .base
                        .base,
                    ),
                );
            }
            init_moves.add_move(Ptr::to(&mut ConstantOperand::new(zero_fp_vreg).base), fp1_f64.base.base.p());
            let init_fp0 = init_nop.get_or_create_parallel_move(GapPosition::END, zone);
            init_fp0.add_move(s1_op.base.base.p(), fp0_s128.base.base.p());
            sequence.add_instruction(init_nop);
            let cycle_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
            let cycle_moves = cycle_nop.get_or_create_parallel_move(GapPosition::START, zone);
            match kind {
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::RegDstWithStackTemp => {
                    cycle_moves.add_move(s1_op.base.base.p(), fp0_s128.base.base.p());
                    cycle_moves.add_move(s2_dst.base.base.p(), s1_op.base.base.p());
                    cycle_moves.add_move(fp1_s128.base.base.p(), s2_dst.base.base.p());
                    cycle_moves.add_move(fp0_src.base.base.p(), fp1_dst.base.base.p());
                }
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::StackDstWithStackTemp => {
                    cycle_moves.add_move(s1_op.base.base.p(), fp0_s128.base.base.p());
                    cycle_moves.add_move(s2_dst.base.base.p(), s1_op.base.base.p());
                    cycle_moves.add_move(fp0_src.base.base.p(), s2_dst.base.base.p());
                }
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::StackDstWithScratchReg => {
                    cycle_moves.add_move(fp1_s128.base.base.p(), fp0_s128.base.base.p());
                    cycle_moves.add_move(s2_dst.base.base.p(), fp1_s128.base.base.p());
                    cycle_moves.add_move(fp0_src.base.base.p(), s2_dst.base.base.p());
                }
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedStackToStack => {
                    cycle_moves.add_move(s2_dst.base.base.p(), fp0_s128.base.base.p());
                    cycle_moves.add_move(s1_op.base.base.p(), s2_dst.base.base.p());
                    cycle_moves.add_move(fp0_src.base.base.p(), s1_op.base.base.p());
                }
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedStackToReg => {
                    cycle_moves.add_move(s1_op.base.base.p(), fp1_dst.base.base.p());
                    cycle_moves.add_move(fp0_src.base.base.p(), s1_op.base.base.p());
                    cycle_moves.add_move(fp1_s128.base.base.p(), fp0_s128.base.base.p());
                }
                CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedTwoMoveCycle => {
                    cycle_moves.add_move(s2_dst.base.base.p(), fp0_src.base.base.p());
                    cycle_moves.add_move(fp0_src.base.base.p(), s2_dst.base.base.p());
                }
            }
            if check_slot_idx == 3 {
                let spill_fp1 = cycle_nop.get_or_create_parallel_move(GapPosition::END, zone);
                spill_fp1.add_move(fp1_s128.base.base.p(), s1_op.base.base.p());
            }
            sequence.add_instruction(cycle_nop);
            let checks: [pair<i32, isize>; 4] = [
                pair::with_u1(pad_slot0, TEST_BODY_CANARY0),
                pair::with_u1(pad_slot1, TEST_BODY_CANARY1),
                pair::with_u1(pad_slot2, TEST_BODY_CANARY2),
                pair::with_t1(s1_hi_slot, TEST_BODY_PAYLOAD),
            ];
            let pair { first: slot_to_read, second: expected_val } =
                *checks.p().cast::<pair<i32, isize>>().offset(check_slot_idx as isize);
            let mut ret_inputs: [InstructionOperand; 2] = [
                ImmediateOperand::new(ImmediateType::INLINE_INT32, 0).base,
                AllocatedOperand::new(
                    LocationKind::REGISTER,
                    MachineType::PointerRepresentation(),
                    RETURN_REGISTER0.code() as i32,
                )
                .base
                .base,
            ];
            let ret_instr = Instruction::make_with_output_count(
                zone,
                ArchOpcode::ArchRet as u32,
                0,
                Ptr::null(),
                arraysize!(ret_inputs),
                ret_inputs.p().cast(),
                0,
                Ptr::null(),
            );
            let pre_ret = ret_instr.get_or_create_parallel_move(GapPosition::START, zone);
            pre_ret.add_move(
                Ptr::to(
                    &mut AllocatedOperand::new(
                        LocationKind::STACK_SLOT,
                        MachineType::PointerRepresentation(),
                        slot_to_read,
                    )
                    .base
                    .base,
                ),
                Ptr::to(
                    &mut AllocatedOperand::new(
                        LocationKind::REGISTER,
                        MachineType::PointerRepresentation(),
                        RETURN_REGISTER0.code() as i32,
                    )
                    .base
                    .base,
                ),
            );
            sequence.add_instruction(ret_instr);
            sequence.end_block(RpoNumber::from_int(0));
            rt::object!(
                info = OptimizedCompilationInfo::construct(
                    string_view::of(c"gap_cycle_mixed_rep"),
                    zone,
                    CodeKind::FOR_TESTING,
                    builtin::NoBuiltinId
                )
            );
            rt::object!(
                codegen = CodeGenerator::construct(
                    zone,
                    frame,
                    linkage.p(),
                    sequence,
                    info,
                    isolate,
                    optional_3::new(),
                    NO_SOURCE_POSITION,
                    Ptr::null(),
                    Ptr::to(&mut AssemblerOptions::default(isolate)),
                    builtin::NoBuiltinId,
                    0,
                    0,
                    Ptr::null()
                )
            );
            codegen.assemble_code();
            let code = <DirectHandle<Code>>::from_handle(codegen.finalize_code().to_handle_checked());
            let mut fn_ = GeneratedCode::<unsafe fn() -> isize>::from_code(isolate, code.deref());
            check_eq!(
                expected_val,
                GeneratedCode::<unsafe fn() -> isize>::call_isize(fn_.p().raw()),
                c"expected_val == fn.Call()"
            );
        };
        let run_cycle_test =
            move |src_rep: MachineRepresentation,
                  dst_rep: MachineRepresentation,
                  kind: CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind| {
                let check_fp1_upper =
                    matches!(kind, CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedStackToReg)
                        || (matches!(
                            kind,
                            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::RegDstWithStackTemp
                        ) && matches!(src_rep, MachineRepresentation::Simd128));
                let num_checks: i32 = if check_fp1_upper { 4 } else { 3 };
                for i in 0..num_checks {
                    run_cycle_check(src_rep, dst_rep, kind, i);
                }
            };
        rt::local!(t, [CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind; 6]);
        *t.cast::<CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind>().m() =
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::RegDstWithStackTemp;
        *t.cast::<CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind>().add(1).m() =
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::StackDstWithStackTemp;
        *t.cast::<CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind>().add(2).m() =
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::StackDstWithScratchReg;
        *t.cast::<CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind>().add(3).m() =
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedStackToStack;
        *t.cast::<CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind>().add(4).m() =
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedStackToReg;
        *t.cast::<CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind>().add(5).m() =
            CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind::MixedTwoMoveCycle;
        let range = initializer_list::<CodeGeneratorTestGapMoveCycleMixedRepTestTestBodyCycleKind>::of(t.raw());
        for kind in rt::values(range.begin(), range.end()) {
            // Narrower source to wider destination (f32 -> s128, f64 -> s128).
            run_cycle_test(MachineRepresentation::Float32, MachineRepresentation::Simd128, kind);
            run_cycle_test(MachineRepresentation::Float64, MachineRepresentation::Simd128, kind);
            // Wider source to narrower destination (s128 -> f32, s128 -> f64).
            run_cycle_test(MachineRepresentation::Simd128, MachineRepresentation::Float32, kind);
            run_cycle_test(MachineRepresentation::Simd128, MachineRepresentation::Float64, kind);
            // Same representation baseline (s128 -> s128).
            run_cycle_test(MachineRepresentation::Simd128, MachineRepresentation::Simd128, kind);
        }
    }
}

pub static CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_REP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_gap_move_cycle_mixed_rep_test_test_info() {
    *CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_REP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"GapMoveCycleMixedRep".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1774)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1774), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 1774), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGeneratorTestGapMoveCycleMixedRepTest>(TestFactoryImpl::<CodeGeneratorTestGapMoveCycleMixedRepTest>::new_code_generator_test_gap_move_cycle_mixed_rep_test())).0).release().cast())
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

impl CodeGeneratorTestGapMoveCycleMixedRepTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_REP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGeneratorTestGapMoveCycleMixedRepTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveCycleMixedGpRepTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(CodeGeneratorTestGapMoveCycleMixedGpRepTest, base: TestWithNativeContextAndZone);

impl CodeGeneratorTestGapMoveCycleMixedGpRepTest {
    pub unsafe fn test_body(&self) {
        let run_cycle_check = move |src_rep: MachineRepresentation,
                                    dst_rep: MachineRepresentation,
                                    kind: CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind,
                                    payload: usize| {
            let _handles = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
            let isolate = TestWithIsolate::i_isolate(self);
            rt::object!(local_zone = Zone::construct(isolate.allocator(), c"operator()".p()));
            let zone = local_zone;
            let sig_builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 0);
            sig_builder.add_return(MachineType::Uint64());
            let desc = Linkage::get_simplified_c_descriptor(
                zone,
                sig_builder.get(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            );
            let mut linkage = Linkage::new(desc);
            let mut blocks = InstructionBlocks::new(zone);
            let block = zone.make_instruction_block(
                zone,
                RpoNumber::from_int(0),
                RpoNumber::invalid(),
                RpoNumber::invalid(),
                RpoNumber::invalid(),
                false,
                false,
            );
            block.mark_needs_frame();
            block.mark_must_construct_frame();
            blocks.push_back_copy(block.p());
            rt::object!(sequence = InstructionSequence::construct(isolate, zone, blocks.p()));
            rt::local!(frame = Frame::construct(desc.calculate_fixed_frame_size(CodeKind::FOR_TESTING), zone));
            let s0_index = frame.allocate_spill_slot(SYSTEM_POINTER_SIZE, 0, false);
            let s1_index = frame.allocate_spill_slot(SYSTEM_POINTER_SIZE, 0, false);
            let config = RegisterConfiguration::default();
            let mut r0_code: i32 = -1;
            let mut r1_code: i32 = -1;
            for i in 0..config.num_allocatable_general_registers() {
                let code = config.get_allocatable_general_code(i);
                if code == RETURN_REGISTER0.code() as i32 {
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
            let allocated_regs = zone.make_bit_vector(config.num_general_registers(), zone);
            (*allocated_regs).add(r0_code);
            (*allocated_regs).add(r1_code);
            let range = desc.callee_saved_registers();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let reg = begin.deref();
                if config.is_allocatable_general_code(reg.code() as i32) {
                    (*allocated_regs).add(reg.code() as i32);
                    break;
                }
                begin.inc();
            }
            frame.set_allocated_registers(allocated_regs);
            frame.set_allocated_double_registers(zone.make_bit_vector(config.num_double_registers(), zone));
            sequence.start_block(RpoNumber::from_int(0));
            let add_u64_constant = move |val: usize| -> ConstantOperand {
                let vreg = sequence.next_virtual_register();
                sequence.add_constant(vreg, Constant::new(val as isize));
                ConstantOperand::new(vreg)
            };
            let payload_op: ConstantOperand = add_u64_constant(payload);
            let other0_op: ConstantOperand = add_u64_constant(0x1122334455667788);
            let other1_op: ConstantOperand = add_u64_constant(0x99AABBCCDDEEFF00);
            let other2_op: ConstantOperand = add_u64_constant(0x2468ACE013579BDF);
            let r0_w64 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word64, r0_code);
            let r0_src = AllocatedOperand::new(LocationKind::REGISTER, src_rep, r0_code);
            let r1_w64 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word64, r1_code);
            let r1_dst = AllocatedOperand::new(LocationKind::REGISTER, dst_rep, r1_code);
            let s0_w64 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word64, s0_index);
            let s0_src = AllocatedOperand::new(LocationKind::STACK_SLOT, src_rep, s0_index);
            let s1_w64 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word64, s1_index);
            let init_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
            let init_moves = init_nop.get_or_create_parallel_move(GapPosition::START, zone);
            if matches!(kind, CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::StackToRegWithScratchReg) {
                init_moves.add_move(payload_op.base.p(), s0_w64.base.base.p());
                init_moves.add_move(other0_op.base.p(), r0_w64.base.base.p());
            } else {
                init_moves.add_move(payload_op.base.p(), r0_w64.base.base.p());
                init_moves.add_move(other0_op.base.p(), s0_w64.base.base.p());
            }
            init_moves.add_move(other1_op.base.p(), r1_w64.base.base.p());
            init_moves.add_move(other2_op.base.p(), s1_w64.base.base.p());
            sequence.add_instruction(init_nop);
            let cycle_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
            let cycle_moves = cycle_nop.get_or_create_parallel_move(GapPosition::START, zone);
            // Order each cycle so that the mixed-width move into r1_dst is the direct
            // blocker of cycle_moves[0] and therefore becomes cycle.back() in
            // GapResolver::perform_cycle.
            match kind {
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::RegToRegWithScratchReg => {
                    cycle_moves.add_move(r1_w64.base.base.p(), r0_w64.base.base.p());
                    cycle_moves.add_move(r0_src.base.base.p(), r1_dst.base.base.p());
                }
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::RegToRegWithStackTemp => {
                    cycle_moves.add_move(s1_w64.base.base.p(), r0_w64.base.base.p());
                    cycle_moves.add_move(s0_w64.base.base.p(), s1_w64.base.base.p());
                    cycle_moves.add_move(r1_w64.base.base.p(), s0_w64.base.base.p());
                    cycle_moves.add_move(r0_src.base.base.p(), r1_dst.base.base.p());
                }
                CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::StackToRegWithScratchReg => {
                    cycle_moves.add_move(r1_w64.base.base.p(), s0_w64.base.base.p());
                    cycle_moves.add_move(s0_src.base.base.p(), r1_dst.base.base.p());
                }
            }
            sequence.add_instruction(cycle_nop);
            let mut ret_inputs: [InstructionOperand; 2] = [
                ImmediateOperand::new(ImmediateType::INLINE_INT32, 0).base,
                AllocatedOperand::new(
                    LocationKind::REGISTER,
                    MachineRepresentation::Word64,
                    RETURN_REGISTER0.code() as i32,
                )
                .base
                .base,
            ];
            let ret_instr = Instruction::make_with_output_count(
                zone,
                ArchOpcode::ArchRet as u32,
                0,
                Ptr::null(),
                arraysize!(ret_inputs),
                ret_inputs.p().cast(),
                0,
                Ptr::null(),
            );
            let pre_ret = ret_instr.get_or_create_parallel_move(GapPosition::START, zone);
            pre_ret.add_move(
                r1_w64.base.base.p(),
                Ptr::to(
                    &mut AllocatedOperand::new(
                        LocationKind::REGISTER,
                        MachineRepresentation::Word64,
                        RETURN_REGISTER0.code() as i32,
                    )
                    .base
                    .base,
                ),
            );
            sequence.add_instruction(ret_instr);
            sequence.end_block(RpoNumber::from_int(0));
            rt::object!(
                info = OptimizedCompilationInfo::construct(
                    string_view::of(c"gap_cycle_mixed_gp_rep"),
                    zone,
                    CodeKind::FOR_TESTING,
                    builtin::NoBuiltinId
                )
            );
            rt::object!(
                codegen = CodeGenerator::construct(
                    zone,
                    frame,
                    linkage.p(),
                    sequence,
                    info,
                    isolate,
                    optional_3::new(),
                    NO_SOURCE_POSITION,
                    Ptr::null(),
                    Ptr::to(&mut AssemblerOptions::default(isolate)),
                    builtin::NoBuiltinId,
                    0,
                    0,
                    Ptr::null()
                )
            );
            codegen.assemble_code();
            let code = <DirectHandle<Code>>::from_handle(codegen.finalize_code().to_handle_checked());
            let mut fn_ = GeneratedCode::<unsafe fn() -> usize>::from_code(isolate, code.deref());
            check_eq!(
                payload,
                GeneratedCode::<unsafe fn() -> usize>::call_usize(fn_.p().raw()),
                c"payload == fn.Call()"
            );
        };
        // Bit 31 set with zero upper 32 bits, to catch accidental sign-extension of
        // zero-extended 32-bit values moved into 64-bit destinations.
        let mut t = rt::room!([CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind; 3]);
        *t.p().cast::<CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind>().m() =
            CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::RegToRegWithScratchReg;
        *t.p().cast::<CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind>().add(1).m() =
            CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::RegToRegWithStackTemp;
        *t.p().cast::<CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind>().add(2).m() =
            CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind::StackToRegWithScratchReg;
        let range = initializer_list::<CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind>::of(t.p().raw());
        for kind in rt::values(range.begin(), range.end()) {
            // 64-bit source to 32-bit destination must preserve upper 32 bits.
            run_cycle_check(MachineRepresentation::Word64, MachineRepresentation::Word32, kind, FULL64_PAYLOAD);
            run_cycle_check(
                MachineRepresentation::SandboxedPointer,
                MachineRepresentation::Word32,
                kind,
                FULL64_PAYLOAD,
            );
            run_cycle_check(MachineRepresentation::Tagged, MachineRepresentation::Word32, kind, FULL64_PAYLOAD);
            run_cycle_check(MachineRepresentation::TaggedSigned, MachineRepresentation::Word32, kind, FULL64_PAYLOAD);
            run_cycle_check(MachineRepresentation::Word64, MachineRepresentation::Compressed, kind, FULL64_PAYLOAD);
            run_cycle_check(MachineRepresentation::Tagged, MachineRepresentation::Compressed, kind, FULL64_PAYLOAD);
            // 32-bit source holding a zero-extended 64-bit value to 64-bit destination.
            run_cycle_check(
                MachineRepresentation::Word32,
                MachineRepresentation::Word64,
                kind,
                ZERO_EXTENDED32_PAYLOAD,
            );
            run_cycle_check(
                MachineRepresentation::Word32,
                MachineRepresentation::Tagged,
                kind,
                ZERO_EXTENDED32_PAYLOAD,
            );
        }
    }
}

pub static CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_GP_REP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_gap_move_cycle_mixed_gp_rep_test_test_info() {
    *CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_GP_REP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"GapMoveCycleMixedGpRep".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2048)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 2048), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 2048), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGeneratorTestGapMoveCycleMixedGpRepTest>(TestFactoryImpl::<CodeGeneratorTestGapMoveCycleMixedGpRepTest>::new_code_generator_test_gap_move_cycle_mixed_gp_rep_test())).0).release().cast())
    };
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeGeneratorTestGapMoveCycleMixedGpRepTestTestBodyCycleKind {
    RegToRegWithScratchReg,
    RegToRegWithStackTemp,
    StackToRegWithScratchReg,
}

pub const FULL64_PAYLOAD: usize = 0x7123456789ABCDEF;

/// Bit 31 set with zero upper 32 bits, to catch accidental sign-extension of
/// zero-extended 32-bit values moved into 64-bit destinations.
pub const ZERO_EXTENDED32_PAYLOAD: usize = 0x0000000089ABCDEF;

impl CodeGeneratorTestGapMoveCycleMixedGpRepTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_GENERATOR_TEST_GAP_MOVE_CYCLE_MIXED_GP_REP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGeneratorTestGapMoveCycleMixedGpRepTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    pub isolate: Ptr<Isolate>,
    pub handles: HandleScope,
    pub zone: Zone,
    pub desc: Ptr<CallDescriptor>,
    pub linkage: Linkage,
    pub blocks: InstructionBlocks,
    pub sequence: InstructionSequence,
    pub frame: Frame,
    pub config: Ptr<RegisterConfiguration>,
    pub allocated_regs: Ptr<BitVector>,
    pub allocated_double_regs: Ptr<BitVector>,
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
    pub unsafe fn destroy(&self) {
        self.sequence.destroy();
        self.zone.destroy();
        self.handles.destroy();
    }

    #[inline]
    pub unsafe fn create_descriptor(zone: Ptr<Zone>) -> Ptr<CallDescriptor> {
        let sig_builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 0);
        sig_builder.add_return(MachineType::IntPtr());
        Linkage::get_simplified_c_descriptor(
            zone,
            sig_builder.get(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        )
    }

    #[inline]
    pub unsafe fn create_blocks(ret: Ptr<InstructionBlocks>, zone: Ptr<Zone>) {
        *ret.m() = InstructionBlocks::new(zone);
        let block = zone.make_instruction_block(
            zone,
            RpoNumber::from_int(0),
            RpoNumber::invalid(),
            RpoNumber::invalid(),
            RpoNumber::invalid(),
            false,
            false,
        );
        block.mark_needs_frame();
        block.mark_must_construct_frame();
        ret.push_back_copy(block.p());
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, invalidates_sp: bool) {
        self.m().isolate = isolate;
        self.m().handles = HandleScope::new(isolate);
        self.zone.construct(isolate.allocator(), c"GapMoveTempSlotHarness".p());
        self.m().desc = Self::create_descriptor(self.zone.p());
        self.m().linkage = Linkage::new(self.desc);
        Self::create_blocks(self.blocks.p(), self.zone.p());
        self.sequence.construct(isolate, self.zone.p(), self.blocks.p());
        self.frame.construct(self.desc.calculate_fixed_frame_size(CodeKind::FOR_TESTING), self.zone.p());
        self.m().config = RegisterConfiguration::default();
        self.m().allocated_regs = self.zone.make_bit_vector(self.config.num_general_registers(), self.zone.p());
        self.m().allocated_double_regs = self.zone.make_bit_vector(self.config.num_double_registers(), self.zone.p());
        self.m().multi_base =
            self.frame.allocate_spill_slot(4 * SYSTEM_POINTER_SIZE, SIMD128_SIZE, false).wrapping_sub(3);
        self.m().pair_lo = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            if SYSTEM_POINTER_SIZE == 8 { MachineRepresentation::Simd128 } else { MachineRepresentation::Float64 },
            self.multi_base.wrapping_add(1),
        );
        self.m().pair_hi = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            if SYSTEM_POINTER_SIZE == 8 { MachineRepresentation::Simd128 } else { MachineRepresentation::Float64 },
            self.multi_base.wrapping_add(3),
        );
        self.m().slot0 =
            AllocatedOperand::new(LocationKind::STACK_SLOT, MachineType::PointerRepresentation(), self.multi_base);
        self.m().slot1 = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            MachineType::PointerRepresentation(),
            self.multi_base.wrapping_add(1),
        );
        self.m().slot2 = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            MachineType::PointerRepresentation(),
            self.multi_base.wrapping_add(2),
        );
        self.m().slot3 = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            MachineType::PointerRepresentation(),
            self.multi_base.wrapping_add(3),
        );
        if invalidates_sp {
            self.frame.set_invalidates_sp();
        }
        self.sequence.start_block(RpoNumber::from_int(0));
    }

    #[inline]
    pub unsafe fn add_ptr_constant(&self, val: isize) -> ConstantOperand {
        let vreg = self.sequence.next_virtual_register();
        self.sequence.add_constant(vreg, Constant::new(val));
        ConstantOperand::new(vreg)
    }

    #[inline]
    pub unsafe fn init_multi_slots(&self, moves: Ptr<ParallelMove>) {
        moves.add_move(Ptr::to(&mut self.add_ptr_constant(GAP_TEMP_VAL0 as isize).base), self.slot0.base.base.p());
        moves.add_move(Ptr::to(&mut self.add_ptr_constant(GAP_TEMP_VAL1 as isize).base), self.slot1.base.base.p());
        moves.add_move(Ptr::to(&mut self.add_ptr_constant(GAP_TEMP_VAL2 as isize).base), self.slot2.base.base.p());
        moves.add_move(Ptr::to(&mut self.add_ptr_constant(GAP_TEMP_VAL3 as isize).base), self.slot3.base.base.p());
    }

    /// Multi-cycle parallel move where slot2 -> slot0 is shared by two cycles,
    /// forcing GapResolver::perform_move to Push(slot2) and later read the returned
    /// scratch operand via assemble_move.
    #[inline]
    pub unsafe fn add_multi_cycle_moves(&self, gap: Ptr<ParallelMove>) {
        gap.add_move(self.slot2.base.base.p(), self.slot0.base.base.p());
        gap.add_move(self.pair_lo.base.base.p(), self.pair_hi.base.base.p());
        gap.add_move(self.slot0.base.base.p(), self.slot1.base.base.p());
    }

    #[inline]
    pub unsafe fn multi_cycle_check(&self, check_idx: i32) -> pair<i32, isize> {
        let checks: [pair<i32, isize>; 4] = [
            pair::with_u1(self.multi_base, GAP_TEMP_VAL2 as isize),
            pair::with_u1(self.multi_base.wrapping_add(1), GAP_TEMP_VAL0 as isize),
            pair::with_u1(self.multi_base.wrapping_add(2), GAP_TEMP_VAL0 as isize),
            pair::with_u1(self.multi_base.wrapping_add(3), GAP_TEMP_VAL1 as isize),
        ];
        *checks.p().cast::<pair<i32, isize>>().offset(check_idx as isize)
    }

    #[inline]
    pub unsafe fn finalize_and_run(&self, name: Ptr<i8>, read_slot: i32, expected: isize) {
        self.frame.set_allocated_registers(self.allocated_regs);
        self.frame.set_allocated_double_registers(self.allocated_double_regs);
        let mut ret_inputs: [InstructionOperand; 2] = [
            ImmediateOperand::new(ImmediateType::INLINE_INT32, 0).base,
            AllocatedOperand::new(
                LocationKind::REGISTER,
                MachineType::PointerRepresentation(),
                RETURN_REGISTER0.code() as i32,
            )
            .base
            .base,
        ];
        let ret_instr = Instruction::make_with_output_count(
            self.zone.p(),
            ArchOpcode::ArchRet as u32,
            0,
            Ptr::null(),
            arraysize!(ret_inputs),
            ret_inputs.p().cast(),
            0,
            Ptr::null(),
        );
        ret_instr.get_or_create_parallel_move(GapPosition::START, self.zone.p()).add_move(
            Ptr::to(
                &mut AllocatedOperand::new(LocationKind::STACK_SLOT, MachineType::PointerRepresentation(), read_slot)
                    .base
                    .base,
            ),
            Ptr::to(
                &mut AllocatedOperand::new(
                    LocationKind::REGISTER,
                    MachineType::PointerRepresentation(),
                    RETURN_REGISTER0.code() as i32,
                )
                .base
                .base,
            ),
        );
        self.sequence.add_instruction(ret_instr);
        self.sequence.end_block(RpoNumber::from_int(0));
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                string_view::from_value(name),
                self.zone.p(),
                CodeKind::FOR_TESTING,
                builtin::NoBuiltinId
            )
        );
        rt::object!(
            codegen = CodeGenerator::construct(
                self.zone.p(),
                self.frame.p(),
                self.linkage.p(),
                self.sequence.p(),
                info,
                self.isolate,
                optional_3::new(),
                NO_SOURCE_POSITION,
                Ptr::null(),
                Ptr::to(&mut AssemblerOptions::default(self.isolate)),
                builtin::NoBuiltinId,
                0,
                0,
                Ptr::null()
            )
        );
        codegen.assemble_code();
        let code = <DirectHandle<Code>>::from_handle(codegen.finalize_code().to_handle_checked());
        let mut fn_ = GeneratedCode::<unsafe fn() -> isize>::from_code(self.isolate, code.deref());
        check_eq!(expected, GeneratedCode::<unsafe fn() -> isize>::call_isize(fn_.p().raw()), c"expected == fn.Call()");
    }
}

impl rt::Destroy for GapMoveTempSlotHarness {
    #[inline(always)]
    unsafe fn destroy(this: *mut GapMoveTempSlotHarness) { GapMoveTempSlotHarness::destroy(&*this) }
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
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest, base: TestWithNativeContextAndZone);

impl CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest {
    pub unsafe fn test_body(&self) {
        let run_check = move |pattern: TestBodyPattern,
                              fp_rep: MachineRepresentation,
                              extra_pad_slot: bool,
                              num_c_params: i32,
                              check_idx: i32| {
            rt::object!(
                h = GapMoveTempSlotHarness::construct(
                    TestWithIsolate::i_isolate(self),
                    /* invalidates_sp= */ false
                )
            );
            let zone = h.zone.p();
            let fp_size = element_size_in_bytes(fp_rep);
            let fp_slots = fp_size / SYSTEM_POINTER_SIZE;
            let s0_slot = h.frame.allocate_spill_slot(fp_size, 0, false);
            let s1_slot = h.frame.allocate_spill_slot(fp_size, 0, false);
            let s2_slot = h.frame.allocate_spill_slot(fp_size, 0, false);
            let s3_slot = h.frame.allocate_spill_slot(fp_size, 0, false);
            // Allocate extra_pad_slot after all aligned spill slots (and past any
            // alignment holes left in AlignedSlotAllocator) so it genuinely flips the
            // frame's slot-count parity before prepare_call_c_function.
            if extra_pad_slot {
                let slots_before = h.frame.get_total_frame_slot_count();
                while h.frame.get_total_frame_slot_count() == slots_before {
                    h.frame.allocate_spill_slot(SYSTEM_POINTER_SIZE, 0, false);
                }
                check_eq!(
                    h.frame.get_total_frame_slot_count(),
                    slots_before.wrapping_add(1),
                    c"h.frame.GetTotalFrameSlotCount() == slots_before + 1"
                );
            }
            let fp0_code: i32 = if matches!(fp_rep, MachineRepresentation::Simd128) {
                h.config.get_allocatable_simd128_code(0)
            } else {
                h.config.get_allocatable_double_code(0)
            };
            (*h.allocated_double_regs).add(h.config.get_allocatable_double_code(0));
            let callee_op = h.sequence.add_immediate(Ptr::to(&mut Constant::from_external_reference(
                ExternalReference::create_usize(
                    rt::fn_address(no_op_c_function as unsafe fn() -> isize),
                    ExternalReferenceType::BUILTIN_CALL,
                ),
            )));
            let fp0 = AllocatedOperand::new(LocationKind::REGISTER, fp_rep, fp0_code);
            let s0 = AllocatedOperand::new(LocationKind::STACK_SLOT, fp_rep, s0_slot);
            let s1 = AllocatedOperand::new(LocationKind::STACK_SLOT, fp_rep, s1_slot);
            let s2 = AllocatedOperand::new(LocationKind::STACK_SLOT, fp_rep, s2_slot);
            let s3 = AllocatedOperand::new(LocationKind::STACK_SLOT, fp_rep, s3_slot);
            // Initialize every pointer-sized sub-slot of s0..s3, then load fp0 from s0
            // in the END gap so both Float64 and Simd128 work uniformly.
            let init_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
            let init_moves = init_nop.get_or_create_parallel_move(GapPosition::START, zone);
            let init_fp_slot = move |slot_end: i32, base_val: usize| {
                for i in 0..fp_slots {
                    init_moves.add_move(
                        Ptr::to(&mut h.add_ptr_constant(base_val.wrapping_add(i as usize) as isize).base),
                        Ptr::to(
                            &mut AllocatedOperand::new(
                                LocationKind::STACK_SLOT,
                                MachineType::PointerRepresentation(),
                                slot_end.wrapping_sub(i),
                            )
                            .base
                            .base,
                        ),
                    );
                }
            };
            init_fp_slot(s0_slot, GAP_TEMP_VAL0);
            init_fp_slot(s1_slot, GAP_TEMP_VAL1);
            init_fp_slot(s2_slot, GAP_TEMP_VAL2);
            init_fp_slot(s3_slot, 0);
            h.init_multi_slots(init_moves);
            init_nop.get_or_create_parallel_move(GapPosition::END, zone).add_move(s0.base.base.p(), fp0.base.base.p());
            h.sequence.add_instruction(init_nop);
            let emit_prepare_call_c = move |params: i32| {
                h.sequence.add_instruction(Instruction::make(
                    zone,
                    ArchOpcode::ArchPrepareCallCFunction as u32
                        | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                            params,
                        ),
                ));
            };
            let create_call_c = move |params: i32| -> Ptr<Instruction> {
                let mut call_inputs: [InstructionOperand; 2] = [
                    callee_op.base,
                    ImmediateOperand::new(
                        ImmediateType::INLINE_INT32,
                        (<BitField<i32, 0, 5>>::encode::<{ <BitField<i32, 0, 5>>::MAX }, { BIT_FIELD_SHIFT_0 }>(params)
                            | <BitField<i32, 5, 5>>::encode::<{ <BitField<i32, 5, 5>>::MAX }, { BIT_FIELD_SHIFT_5 }>(0))
                            as i32,
                    )
                    .base,
                ];
                let call = Instruction::make_with_output_count(
                    zone,
                    ArchOpcode::ArchCallCFunction as u32,
                    0,
                    Ptr::null(),
                    arraysize!(call_inputs),
                    call_inputs.p().cast(),
                    0,
                    Ptr::null(),
                );
                call.mark_as_call();
                call
            };
            emit_prepare_call_c(num_c_params);
            let call1: Ptr<Instruction> = create_call_c(num_c_params);
            if matches!(pattern, TestBodyPattern::PushFpSlotPopFpReg) {
                // Spill fp0 in the END gap before call_c_function clobbers caller-saved
                // FP registers.
                let cycle_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
                let gap = cycle_nop.get_or_create_parallel_move(GapPosition::START, zone);
                gap.add_move(s2.base.base.p(), s1.base.base.p());
                gap.add_move(s1.base.base.p(), fp0.base.base.p());
                gap.add_move(fp0.base.base.p(), s2.base.base.p());
                cycle_nop
                    .get_or_create_parallel_move(GapPosition::END, zone)
                    .add_move(fp0.base.base.p(), s3.base.base.p());
                h.sequence.add_instruction(cycle_nop);
            } else if matches!(pattern, TestBodyPattern::PushFpRegPopFpSlot) {
                let gap = call1.get_or_create_parallel_move(GapPosition::START, zone);
                gap.add_move(s1.base.base.p(), fp0.base.base.p());
                gap.add_move(fp0.base.base.p(), s2.base.base.p());
                gap.add_move(s2.base.base.p(), s1.base.base.p());
            } else {
                h.add_multi_cycle_moves(call1.get_or_create_parallel_move(GapPosition::START, zone));
            }
            h.sequence.add_instruction(call1);
            // Emit a second C call so any stack pointer corruption left behind by the
            // first call is immediately observed instead of being masked by the
            // frame epilogue's mov sp, fp.
            emit_prepare_call_c(1);
            h.sequence.add_instruction(create_call_c(1));
            let pair { first: read_slot, second: expected } = 'at_once: {
                if matches!(pattern, TestBodyPattern::MultiCycleBailout) {
                    break 'at_once h.multi_cycle_check(check_idx);
                }
                let checks: [pair<i32, isize>; 3] = [
                    pair::with_u1(s1_slot, GAP_TEMP_VAL2 as isize),
                    pair::with_u1(s2_slot, GAP_TEMP_VAL0 as isize),
                    pair::with_u1(s3_slot, GAP_TEMP_VAL1 as isize),
                ];
                *checks.p().cast::<pair<i32, isize>>().offset(check_idx as isize)
            };
            h.finalize_and_run(c"gap_temp_after_prepare_c_call".p(), read_slot, expected);
        };
        let mut t = rt::room!([bool; 2]);
        *t.p().cast::<bool>().m() = false;
        *t.p().cast::<bool>().add(1).m() = true;
        let range = initializer_list::<bool>::of(t.p().raw());
        for extra_pad_slot in rt::values(range.begin(), range.end()) {
            let mut t_2 = rt::room!([i32; 2]);
            *t_2.p().cast::<i32>().m() = 1;
            *t_2.p().cast::<i32>().add(1).m() = 7;
            let range_2 = initializer_list::<i32>::of(t_2.p().raw());
            for num_c_params in rt::values(range_2.begin(), range_2.end()) {
                // Include Simd128 alongside Float64: on ARM with VFP32DREGS, two
                // scratch D registers are available so Float64 cycles still fit in a
                // scratch register, whereas Simd128 exhausts the single scratch Q
                // register and exercises the sub sp / assemble_move Push()/Pop() paths.
                {
                    let mut t_3 = rt::room!([MachineRepresentation; 2]);
                    *t_3.p().cast::<MachineRepresentation>().m() = MachineRepresentation::Float64;
                    *t_3.p().cast::<MachineRepresentation>().add(1).m() = MachineRepresentation::Simd128;
                    let range_3 = initializer_list::<MachineRepresentation>::of(t_3.p().raw());
                    for fp_rep in rt::values(range_3.begin(), range_3.end()) {
                        if matches!(fp_rep, MachineRepresentation::Simd128) && !test_simd128_moves() {
                            continue;
                        }
                        {
                            let mut t_4 = rt::room!([i32; 2]);
                            *t_4.p().cast::<i32>().m() = 0;
                            *t_4.p().cast::<i32>().add(1).m() = 1;
                            let range_4 = initializer_list::<i32>::of(t_4.p().raw());
                            for i in rt::values(range_4.begin(), range_4.end()) {
                                run_check(TestBodyPattern::PushFpRegPopFpSlot, fp_rep, extra_pad_slot, num_c_params, i);
                            }
                        }
                        let mut t_4 = rt::room!([i32; 3]);
                        *t_4.p().cast::<i32>().m() = 0;
                        *t_4.p().cast::<i32>().add(1).m() = 1;
                        *t_4.p().cast::<i32>().add(2).m() = 2;
                        let range_4 = initializer_list::<i32>::of(t_4.p().raw());
                        for i in rt::values(range_4.begin(), range_4.end()) {
                            run_check(TestBodyPattern::PushFpSlotPopFpReg, fp_rep, extra_pad_slot, num_c_params, i);
                        }
                    }
                }
                if SYSTEM_POINTER_SIZE != 8 || test_simd128_moves() {
                    let mut t_3 = rt::room!([i32; 4]);
                    *t_3.p().cast::<i32>().m() = 0;
                    *t_3.p().cast::<i32>().add(1).m() = 1;
                    *t_3.p().cast::<i32>().add(2).m() = 2;
                    *t_3.p().cast::<i32>().add(3).m() = 3;
                    let range_3 = initializer_list::<i32>::of(t_3.p().raw());
                    for i in rt::values(range_3.begin(), range_3.end()) {
                        run_check(
                            TestBodyPattern::MultiCycleBailout,
                            MachineRepresentation::Float64,
                            extra_pad_slot,
                            num_c_params,
                            i,
                        );
                    }
                }
            }
        }
    }
}

pub static CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_PREPARE_CALL_C_FUNCTION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_gap_move_temp_stack_slot_after_prepare_call_c_function_test_test_info() {
    *CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_PREPARE_CALL_C_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"GapMoveTempStackSlotAfterPrepareCallCFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2406)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 2406), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 2406), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest>(TestFactoryImpl::<CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest>::new_code_generator_test_gap_move_temp_stack_slot_after_prepare_call_c_function_test())).0).release().cast())
    };
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestBodyPattern {
    PushFpRegPopFpSlot,
    PushFpSlotPopFpReg,
    MultiCycleBailout,
}

impl CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_PREPARE_CALL_C_FUNCTION_TEST_VTABLE
        ));
        // Regression test for https://crbug.com/592265138: GapResolver temporary stack
        // slots pushed between ArchPrepareCallCFunction (which dynamically aligns SP
        // without updating sp_delta) and ArchCallCFunction must be addressed
        // SP-relatively, not FP-relatively (which would alias the saved SP or C stack
        // arguments).
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGeneratorTestGapMoveTempStackSlotAfterPrepareCallCFunctionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Regression test for GapResolver temporary stack slots while SP has been
/// switched away from FP via ArchSetStackPointer (as in Wasm stack switching).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest, base: TestWithNativeContextAndZone);

impl CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest {
    pub unsafe fn test_body(&self) {
        if SYSTEM_POINTER_SIZE == 8 && !test_simd128_moves() {
            return;
        }
        let sp_shift_bytes: i32 = 64;
        let mut t = rt::room!([i32; 4]);
        *t.p().cast::<i32>().m() = 0;
        *t.p().cast::<i32>().add(1).m() = 1;
        *t.p().cast::<i32>().add(2).m() = 2;
        *t.p().cast::<i32>().add(3).m() = 3;
        let range = initializer_list::<i32>::of(t.p().raw());
        for check_idx in rt::values(range.begin(), range.end()) {
            rt::object!(
                h = GapMoveTempSlotHarness::construct(
                    TestWithIsolate::i_isolate(self),
                    /* invalidates_sp= */ true
                )
            );
            let zone = h.zone.p();
            let saved_sp_slot = h.frame.allocate_spill_slot(SYSTEM_POINTER_SIZE, 0, false);
            let gp0_code = h.config.get_allocatable_general_code(0);
            (*h.allocated_regs).add(gp0_code);
            let gp0 = AllocatedOperand::new(LocationKind::REGISTER, MachineType::PointerRepresentation(), gp0_code);
            let saved_sp =
                AllocatedOperand::new(LocationKind::STACK_SLOT, MachineType::PointerRepresentation(), saved_sp_slot);
            // Initialize slots and read current SP into gp0.
            let mut sp_out = gp0.base.base;
            let load_sp = Instruction::make_with_output_count(
                zone,
                ArchOpcode::ArchStackPointer as u32,
                1,
                sp_out.p(),
                0,
                Ptr::null(),
                0,
                Ptr::null(),
            );
            h.init_multi_slots(load_sp.get_or_create_parallel_move(GapPosition::START, zone));
            h.sequence.add_instruction(load_sp);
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
                sub_out.p(),
                arraysize!(sub_inputs),
                sub_inputs.p().cast(),
                0,
                Ptr::null(),
            );
            sub_sp
                .get_or_create_parallel_move(GapPosition::START, zone)
                .add_move(gp0.base.base.p(), saved_sp.base.base.p());
            h.sequence.add_instruction(sub_sp);
            let mut set_sp_in = gp0.base.base;
            h.sequence.add_instruction(Instruction::make_with_output_count(
                zone,
                ArchOpcode::ArchSetStackPointer as u32,
                0,
                Ptr::null(),
                1,
                set_sp_in.p(),
                0,
                Ptr::null(),
            ));
            let cycle_nop = Instruction::make(zone, ArchOpcode::ArchNop as u32);
            h.add_multi_cycle_moves(cycle_nop.get_or_create_parallel_move(GapPosition::START, zone));
            h.sequence.add_instruction(cycle_nop);
            // Restore original SP before returning (epilogue pops callee-saved regs).
            let restore_sp = Instruction::make_with_output_count(
                zone,
                ArchOpcode::ArchSetStackPointer as u32,
                0,
                Ptr::null(),
                1,
                set_sp_in.p(),
                0,
                Ptr::null(),
            );
            restore_sp
                .get_or_create_parallel_move(GapPosition::START, zone)
                .add_move(saved_sp.base.base.p(), gp0.base.base.p());
            h.sequence.add_instruction(restore_sp);
            let pair { first: read_slot, second: expected } = h.multi_cycle_check(check_idx);
            h.finalize_and_run(c"gap_temp_after_set_sp".p(), read_slot, expected);
        }
    }
}

pub static CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_SET_STACK_POINTER_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_gap_move_temp_stack_slot_after_set_stack_pointer_test_test_info() {
    *CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_SET_STACK_POINTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"GapMoveTempStackSlotAfterSetStackPointer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2583)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 2583), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 2583), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest>(TestFactoryImpl::<CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest>::new_code_generator_test_gap_move_temp_stack_slot_after_set_stack_pointer_test())).0).release().cast())
    };
}

impl CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_GENERATOR_TEST_GAP_MOVE_TEMP_STACK_SLOT_AFTER_SET_STACK_POINTER_TEST_VTABLE));
        // Regression test for GapResolver temporary stack slots while SP has been
        // switched away from FP via ArchSetStackPointer (as in Wasm stack switching).
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGeneratorTestGapMoveTempStackSlotAfterSetStackPointerTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn allocate_native_module(isolate: Ptr<Isolate>, code_size: usize) -> shared_ptr<NativeModule> {
    let p = rt::operator_new(size_of::<WasmModule>()).cast::<WasmModule>();
    p.construct();
    rt::scoped!(
        shared_ptr<WasmModule>,
        module = <shared_ptr<WasmModule>>::with_ptr::<shared_ptr_shared_ptr_default_delete<WasmModule, WasmModule>>(p)
    );
    module.m().num_declared_functions = 1;
    // We have to add the code object to a NativeModule, because the
    // WasmCallDescriptor assumes that code is on the native heap and not
    // within a code object.
    let mut native_module = get_wasm_engine().new_native_module(
        isolate,
        WasmEnabledFeatures::all(),
        WasmDetectedFeatures::new(),
        Ptr::to(&mut rt::scoped(CompileTimeImports::new()).0),
        shared_ptr::from_shared_ptr_2(module.p()),
        code_size,
    );
    let _native_module = rt::guard(native_module.p());
    native_module.set_wire_bytes(Ptr::to(&mut rt::scoped(UniqueArray::<u8>::new()).0));
    core::mem::forget(_native_module);
    native_module
}

/// Test stack argument pushing with some gaps that require stack pointer
/// adjustment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTestRegress1171759Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(CodeGeneratorTestRegress1171759Test, base: TestWithNativeContextAndZone);

impl CodeGeneratorTestRegress1171759Test {
    pub unsafe fn test_body(&self) {
        // Create a minimal callee with enlough parameters to exhaust parameter
        // registers and force some stack parameters.
        let double_params: i32 = 16;
        // These are followed by a single, and another double to create a gap.
        let total_params: i32 = 16 + 2;
        let builder = SignatureBuilder::<FunctionSig, ValueType>::new(self.zone(), 1, total_params as usize);
        // Make the first parameter slots double width.
        for _ in 0..double_params {
            builder.add_param(ValueType::for_(MachineType::Float64()));
        }
        // Allocate a single parameter.
        builder.add_param(ValueType::for_(MachineType::Float32()));
        // Allocate a double parameter which should create a stack gap.
        builder.add_param(ValueType::for_(MachineType::Float64()));
        builder.add_return(ValueType::for_(MachineType::Int32()));
        let desc = get_wasm_call_descriptor(self.zone(), builder.get(), WasmCallKind::WasmIndirectFunction, false);
        rt::local!(
            m = RawMachineAssembler::construct(
                TestWithIsolate::i_isolate(self),
                self.zone().make_tf_graph(self.zone()),
                desc,
                MachineType::PointerRepresentation(),
                InstructionSelector::supported_machine_operator_flags(),
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        m.return_(m.int32_constant(0));
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                string_view::of(c"testing"),
                self.zone(),
                CodeKind::WASM_FUNCTION,
                builtin::NoBuiltinId
            )
        );
        rt::object!(
            WasmCompilationResult,
            result = Pipeline::generate_wasm_code_for_testing(
                info,
                TestWithIsolate::i_isolate(self),
                desc,
                m.graph(),
                AssemblerOptions::default(TestWithIsolate::i_isolate(self)),
                m.export_for_test()
            )
        );
        check!(result.succeeded(), c"result.succeeded()");
        rt::scoped!(
            shared_ptr<NativeModule>,
            module = allocate_native_module(TestWithIsolate::i_isolate(self), result.code_desc.instr_size as usize)
        );
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let wasm_code = module.add_code_for_testing(result, desc.signature_hash());
        let code_pointer = get_process_wide_wasm_code_pointer_table()
            .allocate_and_initialize_entry(wasm_code.instruction_start(), wasm_code.signature_hash());
        // Generate a minimal calling function, to push stack arguments.
        rt::object!(mt = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let function =
            rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(code_pointer.value() as isize);
        let dummy_context = rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).pointer_constant(Ptr::null());
        let double_slot = rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).float64_constant(0.0);
        let single_slot_that_creates_gap =
            rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).float32_constant(0.0);
        let mut call_inputs: [Ptr<Node>; 20] = [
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
        let call = rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).add_node_with_input_count(
            rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).common().call(desc),
            2 + (16 + 2),
            call_inputs.p().cast(),
        );
        rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).return_(call);
        check_eq!(0, mt.call(), c"0 == mt.Call()");
        get_process_wide_wasm_code_pointer_table().free_entry(code_pointer);
    }
}

pub static CODE_GENERATOR_TEST_REGRESS_1171759_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_generator_test_regress_1171759_test_test_info() {
    *CODE_GENERATOR_TEST_REGRESS_1171759_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regress_1171759".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2676)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 2676), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-generator-unittest.cc".p(), 2676), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGeneratorTestRegress1171759Test>(TestFactoryImpl::<CodeGeneratorTestRegress1171759Test>::new_code_generator_test_regress_1171759_test())).0).release().cast())
    };
}

impl CodeGeneratorTestRegress1171759Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GENERATOR_TEST_REGRESS1171759_TEST_VTABLE));
        // Test stack argument pushing with some gaps that require stack pointer
        // adjustment.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGeneratorTestRegress1171759TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
