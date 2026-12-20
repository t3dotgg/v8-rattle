// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/code-generator-unittest.cc

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::KB;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_c1179;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter_cf9f};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4d13_fbba2d38184c4d13, __Cr_unique_ptr_81e2_f81e2, __Cr_unique_ptr_b9cf3,
    __Cr_unique_ptr_ca6b_cca6b, make_unique_T_712, unique_ptr_20f8, unique_ptr_4810, unique_ptr_5a26, unique_ptr_6e7c,
    unique_ptr_7a11, unique_ptr_860d, unique_ptr_9989, unique_ptr_b568, unique_ptr_c44c,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __tree_iterator_35ef, __tree_iterator_a877, __tree_iterator_b035, __tree_node_0594, __tree_node_1bd3,
    __tree_node_5996,
};
use crate::lib::__utility::pair::{__Cr_get_T_616_631ff, __Cr_get_T_616_81f49, pair};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{
    __Cr_vector_Node_ptr_6063a, vector_4224, vector_AllocatedOperand, vector_ConstantOperand, vector_JsType,
};
use crate::lib::initializer_list::{initializer_list, initializer_list_51ba};
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_5536, map_MachineRepresentation_i32, map_f970,
};
use crate::lib::source_location::source_location;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{
    BitField_i32_0_5, BitField_i32_23_9, BitField_i32_5_5, base_kShift_185f4, base_kShift_aba77, base_kShift_ac8b2,
};
use crate::src::base::build_config::kReturnAddressStackSlotCount;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, CmpLEImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{
    ElementSizeInBytes, MachineRepresentation, MachineType, machine_representation, op_shl_MachineRepresentation,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reglist_base::{RegListBase, RegListBase_Iterator_};
use crate::src::codegen::safepoint_table::SafepointTableBuilder;
use crate::src::codegen::signature::{
    Signature, SignatureBuilder_8166, SignatureBuilder_FunctionSig_ValueType,
    SignatureBuilder_MachineSignature_MachineType,
};
use crate::src::codegen::tnode::{Float64T, Int32T, TNode};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{Register, kFPAliasing, kReturnRegister0};
use crate::src::common::globals::{
    AllocationHint, JSParameterCount, aliasing_kind, allocation_type, kDontAdaptArgumentsSentinel, kDoubleSize,
    kInvalidWasmSignatureHash, kNoSourcePosition, kSimd128Size, kSystemPointerSize,
};
use crate::src::compiler::backend::code_generator::{CodeGenerator, CodeGenerator_vtable};
use crate::src::compiler::backend::gap_resolver::GapResolver;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, ConstantOperand, ImmediateOperand, Instruction, InstructionBlock, InstructionOperand,
    InstructionSequence, LocationOperand, MoveOperands, ParallelMove, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::{
    kArchCallCFunction, kArchNop, kArchPrepareCallCFunction, kArchPrepareTailCall, kArchRet, kArchSetStackPointer,
    kArchStackPointer, kArchTailCallCodeObject, kX64Sub,
};
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssembler_CheckedNode_Object_0, CodeAssembler_CheckedNode_Object_1, check_bounds,
};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::frame::{Frame, FrameAccessState};
use crate::src::compiler::linkage::{CallDescriptor, Linkage, kNoCalleeSaved, kNoCalleeSavedFp};
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::wasm_compiler_definitions::{GetWasmCallDescriptor_ValueType, kWasmIndirectFunction};
use crate::src::copies::base::logging::{CmpEQImpl_isize_isize, CmpNEImpl_i32_i32};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::internal_GeneratedCode_f6563;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_Smi};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::DoubleToFloat32;
use crate::src::objects::casting::{Cast_Smi_Object_Tagged, internal_Cast_Tagged_Object_SourceLocation_520_19179};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{Object, UNSAFE_SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};
use crate::src::objects::tagged_impl::Print_1_usize;
use crate::src::sandbox::code_entrypoint_tag::{kCodeEntrypointTagForTesting, kCodeEntrypointTagShift};
use crate::src::utils::bit_vector::BitVector;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::codegen_tester::RawMachineAssemblerTester_i32;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::__algorithm::any_of::any_of_be3e;
use crate::test_::unittests::copies::lib::__algorithm::find_if::{find_if_8478, find_if_8d0e};
use crate::test_::unittests::copies::lib::__algorithm::shuffle::shuffle_5802;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_796ed, __Cr_source_location___impl_value_c1a55,
    __Cr_source_location___impl_value_d534a,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithNativeContextAndZone;
use crate::test_::unittests::test_utils::{
    TestWithNativeContext, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static GetRegConfig: rt::Const<Option<unsafe fn() -> *const RegisterConfiguration>> =
    rt::Const::new(Some(RegisterConfiguration::Default_));

pub type MoveMode = u32;
pub const kParallelMoves: MoveMode = 0;
pub const kSequentialMoves: MoveMode = 1;

/// Whether the layout before and after the moves must be the same.
pub type LayoutMode = u32;
pub const kPreserveLayout: LayoutMode = 0;
pub const kChangeLayout: LayoutMode = 1;

pub type OperandLifetime = u32;
pub const kInput: OperandLifetime = 0;
pub const kOutput: OperandLifetime = 1;

pub unsafe fn GetSlotSizeInBytes(rep: MachineRepresentation) -> i32 {
    match rep {
        machine_representation::kTagged => {
            // Spill slots for tagged values are always uncompressed.
            return kSystemPointerSize;
        }
        machine_representation::kFloat32 => return kSystemPointerSize,
        machine_representation::kFloat64 => return kDoubleSize,
        machine_representation::kSimd128 => return kSimd128Size,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// Build the `setup` function. It takes a code object and a FixedArray as
/// parameters and calls the former while passing it each element of the array as
/// arguments:
/// ~~~
/// FixedArray setup(CodeObject* test, FixedArray state_in) {
///   FixedArray state_out = AllocateZeroedFixedArray(state_in.length());
///   // `test` will tail-call to its first parameter which will be `teardown`.
///   return test(teardown, state_out, state_in[0], state_in[1],
///               state_in[2], ...);
/// }
/// ~~~
///
/// This function needs to convert each element of the FixedArray to raw unboxed
/// values to pass to the `test` function. The array will have been created using
/// `GenerateInitialState()` and needs to be converted in the following way:
///
/// | Parameter type | FixedArray element  | Conversion                         |
/// |----------------+---------------------+------------------------------------|
/// | kTagged        | Smi                 | None.                              |
/// | kFloat32       | HeapNumber          | Load value and convert to Float32. |
/// | kFloat64       | HeapNumber          | Load value.                        |
/// | kSimd128       | FixedArray<Smi>[4]  | Untag each Smi and write the       |
/// |                |                     | results into lanes of a new        |
/// |                |                     | 128-bit vector.                    |
///
pub unsafe fn BuildSetupFunction(
    isolate: *mut Isolate,
    test_call_descriptor: *mut CallDescriptor,
    teardown_call_descriptor: *mut CallDescriptor,
    parameters: *mut vector_AllocatedOperand,
    results: *const vector_AllocatedOperand,
) -> DirectHandle<Code> {
    rt::local!(tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(tester, isolate, JSParameterCount(2), c"setup".as_ptr());
    let _tester = rt::guard(tester);
    rt::local!(assembler, CodeStubAssembler);
    CodeStubAssembler::ctor(assembler, CodeAssemblerTester::state(tester));
    let _assembler = rt::guard(assembler);
    let mut params = __Cr_vector_Node_ptr_6063a::new();
    let _params = rt::guard(&raw mut params);
    // The first parameter is always the callee.
    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
        &raw mut params,
        CodeAssembler::Parameter_Object(
            assembler as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1a55.p() }),
        )
        .to_Node_ptr(),
    );
    // The parameters of the teardown function are the results of the test
    // function.
    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
        &raw mut params,
        CodeAssembler::HeapConstantNoHole::<Code>(
            assembler as *mut CodeAssembler,
            BuildTeardownFunction(isolate, teardown_call_descriptor, results),
        )
        .to_Node_ptr(),
    );
    // First allocate the FixedArray which will hold the final results. Here we
    // should take care of all allocations, meaning we allocate HeapNumbers and
    // FixedArrays representing Simd128 values.
    let state_out = CodeStubAssembler::AllocateZeroedFixedArray(
        assembler,
        CodeAssembler::IntPtrConstant(assembler as *mut CodeAssembler, vector_AllocatedOperand::size(results) as isize),
    );
    let mut i: i32 = 0;
    while i < vector_AllocatedOperand::size(results) as i32 {
        match (*vector_AllocatedOperand::op_index_const(results, i as usize)).base.representation() {
            machine_representation::kTagged => {}
            machine_representation::kFloat32 | machine_representation::kFloat64 => {
                CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
                    assembler,
                    state_out,
                    i,
                    TNode::<Object>::new_T::<HeapNumber>(CodeStubAssembler::AllocateHeapNumber(assembler)),
                    UPDATE_WRITE_BARRIER,
                    check_bounds::kAlways,
                );
            }
            machine_representation::kSimd128 => {
                let mut vector = CodeStubAssembler::AllocateZeroedFixedArray(
                    assembler,
                    CodeAssembler::IntPtrConstant(assembler as *mut CodeAssembler, 4),
                );
                for lane in 0..4i32 {
                    CodeStubAssembler::StoreFixedArrayElement(
                        assembler,
                        vector,
                        lane,
                        CodeAssembler::SmiConstant(assembler as *mut CodeAssembler, 0),
                        check_bounds::kAlways,
                    );
                }
                CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
                    assembler,
                    state_out,
                    i,
                    TNode::<Object>::new_T::<FixedArray>(vector),
                    UPDATE_WRITE_BARRIER,
                    check_bounds::kAlways,
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        i = i.wrapping_add(1);
    }
    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut params, state_out.to_Node_ptr());
    // Then take each element of the initial state and pass them as arguments.
    let state_in = CodeAssembler::Parameter_FixedArray(
        assembler as *mut CodeAssembler,
        2,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_796ed.p() }),
    );
    let mut i: i32 = 0;
    while i < vector_AllocatedOperand::size(parameters) as i32 {
        let mut element = CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
            assembler,
            state_in,
            CodeAssembler::IntPtrConstant(assembler as *mut CodeAssembler, i as isize),
            0,
            check_bounds::kAlways,
        )
        .to_Node_ptr();
        // Unbox all elements before passing them as arguments.
        match (*vector_AllocatedOperand::op_index(parameters, i as usize)).base.representation() {
            // Tagged parameters are Smis, they do not need unboxing.
            machine_representation::kTagged => {}
            machine_representation::kFloat32 => {
                element = CodeAssembler::TruncateFloat64ToFloat32(
                    assembler as *mut CodeAssembler,
                    CodeStubAssembler::LoadHeapNumberValue(
                        assembler,
                        CodeAssembler_CheckedNode_Object_0::to_TNode_HeapObject(&mut CodeAssembler::Cast(
                            assembler as *mut CodeAssembler,
                            element,
                            rt::EMPTY.as_ptr(),
                        )),
                    ),
                )
                .to_Node_ptr();
            }
            machine_representation::kFloat64 => {
                element = CodeStubAssembler::LoadHeapNumberValue(
                    assembler,
                    CodeAssembler_CheckedNode_Object_0::to_TNode_HeapObject(&mut CodeAssembler::Cast(
                        assembler as *mut CodeAssembler,
                        element,
                        rt::EMPTY.as_ptr(),
                    )),
                )
                .to_Node_ptr();
            }
            machine_representation::kSimd128 => {
                let mut vector = RawMachineAssembler::AddNode_Operator_ptr_Node_ptr_1166(
                    CodeAssemblerTester::raw_assembler_for_testing(tester),
                    MachineOperatorBuilder::I32x4Splat(RawMachineAssembler::machine(
                        CodeAssemblerTester::raw_assembler_for_testing(tester),
                    )),
                    CodeAssembler::Int32Constant(assembler as *mut CodeAssembler, 0).to_Node_ptr(),
                );
                for lane in 0..4i32 {
                    let lane_value = CodeStubAssembler::LoadAndUntagToWord32FixedArrayElement(
                        assembler,
                        CodeAssembler_CheckedNode_Object_0::to_TNode_FixedArray(&mut CodeAssembler::Cast(
                            assembler as *mut CodeAssembler,
                            element,
                            rt::EMPTY.as_ptr(),
                        )),
                        CodeAssembler::IntPtrConstant(assembler as *mut CodeAssembler, lane as isize),
                        0,
                    );
                    vector = RawMachineAssembler::AddNode_TNode_Int32T(
                        CodeAssemblerTester::raw_assembler_for_testing(tester),
                        MachineOperatorBuilder::I32x4ReplaceLane(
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
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut params, element);
        i = i.wrapping_add(1);
    }
    CodeAssembler::Return_TNode_Object(
        assembler as *mut CodeAssembler,
        CodeAssembler::UncheckedCast_Node_ptr::<Object>(
            assembler as *mut CodeAssembler,
            RawMachineAssembler::AddNode_i32(
                CodeAssemblerTester::raw_assembler_for_testing(tester),
                CommonOperatorBuilder::Call(
                    RawMachineAssembler::common(CodeAssemblerTester::raw_assembler_for_testing(tester)),
                    test_call_descriptor,
                ),
                __Cr_vector_Node_ptr_6063a::size(&raw const params) as i32,
                __Cr_vector_Node_ptr_6063a::data(&raw mut params),
            ),
        ),
    );
    DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(tester))
}

/// Forward declaration.
/// Build the `teardown` function. It takes a FixedArray as argument, fills it
/// with the rest of its parameters and returns it. The parameters need to be
/// consistent with `parameters`.
/// ~~~
/// FixedArray teardown(CodeObject* /* unused  */, FixedArray result,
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
/// | kTagged        | Smi or HeapNumber | None.                                |
/// | kFloat32       | Raw Float32       | Convert to Float64.                  |
/// | kFloat64       | Raw Float64       | None.                                |
/// | kSimd128       | Raw Simd128       | Split into 4 Word32 values and tag   |
/// |                |                   | them.                                |
///
/// Note that it is possible for a `kTagged` value to go from a Smi to a
/// HeapNumber. This is because `AssembleMove` will allocate a new HeapNumber if
/// it is asked to move a FP constant to a tagged register or slot.
///
/// Finally, it is important that this function does not call `RecordWrite` which
/// is why "setup" is in charge of all allocations and we are using
/// UNSAFE_SKIP_WRITE_BARRIER. The reason for this is that `RecordWrite` may
/// clobber the top 64 bits of Simd128 registers. This is the case on x64, ia32
/// and Arm64 for example.
pub unsafe fn BuildTeardownFunction(
    isolate: *mut Isolate,
    call_descriptor: *mut CallDescriptor,
    parameters: *const vector_AllocatedOperand,
) -> Handle<Code> {
    rt::local!(tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallDescriptor_ptr(tester, isolate, call_descriptor, c"teardown".as_ptr());
    let _tester = rt::guard(tester);
    rt::local!(assembler, CodeStubAssembler);
    CodeStubAssembler::ctor(assembler, CodeAssemblerTester::state(tester));
    let _assembler = rt::guard(assembler);
    let result_array = CodeAssembler::Parameter_FixedArray(
        assembler as *mut CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d534a.p() }),
    );
    let mut i: i32 = 0;
    while i < vector_AllocatedOperand::size(parameters) as i32 {
        // The first argument is not used and the second is "result_array".
        let mut param = CodeAssembler::UntypedParameter(assembler as *mut CodeAssembler, i.wrapping_add(2));
        let on_1 = (*vector_AllocatedOperand::op_index_const(parameters, i as usize)).base.representation();
        match on_1 {
            machine_representation::kTagged => {
                CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
                    assembler,
                    result_array,
                    i,
                    CodeAssembler_CheckedNode_Object_0::to_TNode_Object(&mut CodeAssembler::Cast(
                        assembler as *mut CodeAssembler,
                        param,
                        rt::EMPTY.as_ptr(),
                    )),
                    UNSAFE_SKIP_WRITE_BARRIER,
                    check_bounds::kAlways,
                );
            }
            // Box FP values into HeapNumbers.
            machine_representation::kFloat32 | machine_representation::kFloat64 => {
                if on_1 == machine_representation::kFloat32 {
                    param = RawMachineAssembler::ChangeFloat32ToFloat64(
                        CodeAssemblerTester::raw_assembler_for_testing(tester),
                        param,
                    );
                }
                CodeStubAssembler::StoreHeapNumberValue(
                    assembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_7ba5_7cb7(&mut CodeAssembler::Cast_T::<Object>(
                        assembler as *mut CodeAssembler,
                        CodeStubAssembler::LoadFixedArrayElement(assembler, result_array, i, 0),
                        rt::EMPTY.as_ptr(),
                    )),
                    CodeAssembler::UncheckedCast_Node_ptr::<Float64T>(assembler as *mut CodeAssembler, param),
                );
            }
            machine_representation::kSimd128 => {
                let vector =
                    CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<Object>(
                        assembler as *mut CodeAssembler,
                        CodeStubAssembler::LoadFixedArrayElement(assembler, result_array, i, 0),
                        rt::EMPTY.as_ptr(),
                    ));
                for lane in 0..4i32 {
                    let lane_value = CodeStubAssembler::SmiFromInt32(
                        assembler,
                        CodeAssembler::UncheckedCast_Node_ptr::<Int32T>(
                            assembler as *mut CodeAssembler,
                            RawMachineAssembler::AddNode_Operator_ptr_Node_ptr_1166(
                                CodeAssemblerTester::raw_assembler_for_testing(tester),
                                MachineOperatorBuilder::I32x4ExtractLane(
                                    RawMachineAssembler::machine(CodeAssemblerTester::raw_assembler_for_testing(
                                        tester,
                                    )),
                                    lane,
                                ),
                                param,
                            ),
                        ),
                    );
                    CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
                        assembler,
                        vector,
                        lane,
                        TNode::<Object>::new_T::<Smi>(lane_value),
                        UNSAFE_SKIP_WRITE_BARRIER,
                        check_bounds::kAlways,
                    );
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        i = i.wrapping_add(1);
    }
    CodeAssembler::Return_TNode_Object(
        assembler as *mut CodeAssembler,
        TNode::<Object>::new_T::<FixedArray>(result_array),
    );
    CodeAssemblerTester::GenerateCodeCloseAndEscape(tester)
}

/// Print the content of `value`, representing the register or stack slot
/// described by `operand`.
pub unsafe fn PrintStateValue(
    os: *mut ostream,
    isolate: *mut Isolate,
    value: DirectHandle<Object>,
    operand: AllocatedOperand,
) {
    match operand.base.representation() {
        machine_representation::kTagged => {
            if IsSmi_Tagged_Object(value.internal_op_deref_const_1a7e3()) {
                ostream::op_shl_i32(
                    os,
                    Cast_Smi_Object_Tagged(value.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                        .value(),
                );
            } else {
                ostream::op_shl_f64(os, Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3()));
            }
        }
        machine_representation::kFloat32 | machine_representation::kFloat64 => {
            ostream::op_shl_f64(os, Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3()));
        }
        machine_representation::kSimd128 => {
            let vector = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                value.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            );
            op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr());
            for lane in 0..4i32 {
                ostream::op_shl_i32(
                    os,
                    Cast_Smi_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            vector.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            lane as u32,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .value(),
                );
                if lane < 3 {
                    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
                }
            }
            op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    op_shl_char_traits_i8_i8_ptr(
        op_shl_MachineRepresentation(op_shl_char_traits_i8_i8_ptr(os, c" (".as_ptr()), operand.base.representation()),
        c" ".as_ptr(),
    );
    if operand.base.location_kind() == LocationOperand::REGISTER {
        op_shl_char_traits_i8_i8_ptr(os, c"register".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(os, c"stack slot".as_ptr());
    }
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn TestSimd128Moves() -> bool { CpuFeatures::SupportsSimd128() }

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
// | TailCall teardown(teardown, result, param2, ...); |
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
    pub main_isolate_: *mut Isolate,
    pub main_zone_: *mut Zone,
    pub blocks_: ZoneVector<*mut InstructionBlock>,
    pub instructions_: InstructionSequence,
    pub rng_: *mut RandomNumberGenerator,
    /// The layout describes the type of each element in the environment, in order.
    pub layout_mode_: LayoutMode,
    pub setup_layout_: vector_AllocatedOperand,
    pub teardown_layout_: vector_AllocatedOperand,
    pub test_descriptor_: *mut CallDescriptor,
    pub teardown_descriptor_: *mut CallDescriptor,
    /// Allocated constants, registers and stack slots that we can generate moves
    /// with. Each per compatible representation.
    pub supported_reps_: vector_JsType,
    pub allocated_constants_: map_f970,
    pub allocated_registers_: map_5536,
    pub allocated_slots_in_: map_5536,
    pub allocated_slots_out_: map_5536,
    pub stack_slot_count_: i32,
}

impl rt::Destroy for TestEnvironment {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestEnvironment) { TestEnvironment::dtor(this) }
}

impl TestEnvironment {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_5536::__Cr_dtor_9490b(&raw mut (*this).allocated_slots_out_);
        map_5536::__Cr_dtor_9490b(&raw mut (*this).allocated_slots_in_);
        map_5536::__Cr_dtor_9490b(&raw mut (*this).allocated_registers_);
        map_f970::__Cr_dtor_9490b(&raw mut (*this).allocated_constants_);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).supported_reps_);
        vector_AllocatedOperand::__Cr_dtor_6810b(&raw mut (*this).teardown_layout_);
        vector_AllocatedOperand::__Cr_dtor_6810b(&raw mut (*this).setup_layout_);
        InstructionSequence::dtor(&raw mut (*this).instructions_);
    }

    pub const kGeneralRegisterCount: i32 = 4;

    pub const kDoubleRegisterCount: i32 = 6;

    pub const kTaggedSlotCount: i32 = 64;

    pub const kFloat32SlotCount: i32 = 64;

    pub const kFloat64SlotCount: i32 = 64;

    pub const kSimd128SlotCount: i32 = 16;
}

pub static TestEnvironment_kSimd128SlotCount_: rt::Const<i32> = rt::Const::new(TestEnvironment::kSimd128SlotCount);

impl TestEnvironment {
    /// TODO(all): Test all types of constants (e.g. ExternalReference and
    /// HeapObject).
    pub const kSmiConstantCount: i32 = 4;

    pub const kFloatConstantCount: i32 = 4;

    pub const kDoubleConstantCount: i32 = 4;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, layout_mode: LayoutMode) {
        (*this).main_isolate_ = isolate;
        (*this).main_zone_ = zone;
        (*this).blocks_ = ZoneVector::<*mut InstructionBlock>::new_usize_T_Zone_ptr(
            1,
            Self::NewBlock(Self::main_zone(this), RpoNumber::FromInt(0)),
            Self::main_zone(this),
        );
        InstructionSequence::ctor(
            &raw mut (*this).instructions_,
            Self::main_isolate(this),
            Self::main_zone(this),
            &raw mut (*this).blocks_,
        );
        (*this).rng_ = Isolate::random_number_generator(Self::main_isolate(this));
        (*this).layout_mode_ = layout_mode;
        (*this).setup_layout_ = vector_AllocatedOperand::new();
        (*this).teardown_layout_ = vector_AllocatedOperand::new();
        vector_JsType::__Cr_ctor_T_494ed(
            &raw mut (*this).supported_reps_,
            initializer_list::<u8> {
                __begin_: &[
                    machine_representation::kTagged,
                    machine_representation::kFloat32,
                    machine_representation::kFloat64,
                ] as *const [MachineRepresentation; 3] as *const MachineRepresentation,
                __size_: 3,
            },
        );
        map_f970::ctor(&raw mut (*this).allocated_constants_);
        map_5536::ctor(&raw mut (*this).allocated_registers_);
        map_5536::ctor(&raw mut (*this).allocated_slots_in_);
        map_5536::ctor(&raw mut (*this).allocated_slots_out_);
        (*this).stack_slot_count_ = Self::kTaggedSlotCount + Self::kFloat32SlotCount + Self::kFloat64SlotCount;
        if TestSimd128Moves() {
            (*this).stack_slot_count_ = (*this).stack_slot_count_.wrapping_add(Self::kSimd128SlotCount);
            vector_JsType::__Cr_push_back_T_780bf(&raw mut (*this).supported_reps_, machine_representation::kSimd128);
        }
        // The "teardown" and "test" functions share the same descriptor with the
        // following signature:
        // ~~~
        // FixedArray f(CodeObject* teardown, FixedArray preallocated_result,
        //              // Tagged registers.
        //              Object, Object, ...,
        //              // FP registers.
        //              Float32, Float64, Simd128, ...,
        //              // Mixed stack slots.
        //              Float64, Object, Float32, Simd128, ...);
        // ~~~
        let mut test_signature = SignatureBuilder_8166::new(
            Self::main_zone(this),
            1,
            (2 + Self::kGeneralRegisterCount + Self::kDoubleRegisterCount).wrapping_add((*this).stack_slot_count_)
                as usize,
        );
        let mut teardown_signature = SignatureBuilder_8166::new(
            Self::main_zone(this),
            1,
            (2 + Self::kGeneralRegisterCount + Self::kDoubleRegisterCount).wrapping_add((*this).stack_slot_count_)
                as usize,
        );
        {
            let mut t_1 = rt::room!([*mut SignatureBuilder_8166; 2]);
            *(&raw mut t_1 as *mut *mut SignatureBuilder_8166) = &raw mut test_signature;
            *(&raw mut t_1 as *mut *mut SignatureBuilder_8166).add(1) = &raw mut teardown_signature;
            let range_1 = initializer_list::<*mut SignatureBuilder_8166> {
                __begin_: &raw mut t_1 as *const *mut SignatureBuilder_8166,
                __size_: 2,
            };
            for sig in rt::values(range_1.begin(), range_1.end()) {
                // The first parameter will be the code object of the "teardown"
                // function. This way, the "test" function can tail-call to it.
                SignatureBuilder_8166::AddParam_LinkageLocation(
                    sig,
                    LinkageLocation::ForRegister(kReturnRegister0.base.code() as i32, MachineType::AnyTagged()),
                );
                // The second parameter will be a pre-allocated FixedArray that the
                // "teardown" function will fill with result and then return. We place
                // this parameter on the first stack argument slot which is always -1. And
                // therefore slots to perform moves on start at -2.
                SignatureBuilder_8166::AddParam_LinkageLocation(
                    sig,
                    LinkageLocation::ForCallerFrameSlot(-1, MachineType::AnyTagged()),
                );
            }
        }
        // Initialise registers.

        // Make sure that the target has enough general purpose registers to
        // generate a call to a CodeObject using this descriptor. We have reserved
        // kReturnRegister0 as the first parameter, and the call will need a
        // register to hold the CodeObject address. So the maximum number of
        // registers left to test with is the number of available registers minus 2.
        Self::GenerateLayout(
            this,
            &raw mut (*this).setup_layout_,
            &raw mut (*this).allocated_slots_in_,
            &raw mut test_signature,
        );
        (*this).test_descriptor_ =
            Self::MakeCallDescriptor(this, SignatureBuilder_8166::Get(&raw const test_signature));
        if (*this).layout_mode_ == kChangeLayout {
            Self::GenerateLayout(
                this,
                &raw mut (*this).teardown_layout_,
                &raw mut (*this).allocated_slots_out_,
                &raw mut teardown_signature,
            );
            (*this).teardown_descriptor_ =
                Self::MakeCallDescriptor(this, SignatureBuilder_8166::Get(&raw const teardown_signature));
        }
        // Else, we just reuse the layout and signature of the setup function for
        // the teardown function since they are the same.
    }

    #[inline]
    pub unsafe fn main_isolate(this: *mut Self) -> *mut Isolate { (*this).main_isolate_ }

    #[inline]
    pub unsafe fn main_zone(this: *mut Self) -> *mut Zone { (*this).main_zone_ }

    #[inline]
    pub unsafe fn AddStackSlots(
        this: *mut Self,
        layout: *mut vector_AllocatedOperand,
        slots: *mut map_5536,
        sig: *mut SignatureBuilder_8166,
    ) {
        // The first stack slot is the FixedArray, start at -2.
        let mut slot_parameter_n: i32 = -2;
        rt::local!(slot_count, map_MachineRepresentation_i32);
        map_MachineRepresentation_i32::ctor_initializer_list_51ba(
            slot_count,
            initializer_list_51ba {
                __begin_: &[
                    pair::<u8, i32>::__Cr_new_T_T_155_a811d(machine_representation::kTagged, Self::kTaggedSlotCount),
                    pair::<u8, i32>::__Cr_new_T_T_155_a811d(machine_representation::kFloat32, Self::kFloat32SlotCount),
                    pair::<u8, i32>::__Cr_new_T_T_155_a811d(machine_representation::kFloat64, Self::kFloat64SlotCount),
                ] as *const [pair<u8, i32>; 3] as *const pair<u8, i32>,
                __size_: 3,
            },
            rt::zeroed!(__Cr_less_755af<u8>),
        );
        let _slot_count = rt::guard(slot_count);
        if TestSimd128Moves() {
            map_MachineRepresentation_i32::emplace_MachineRepresentation_i32_ref(
                slot_count,
                &mut machine_representation::kSimd128,
                TestEnvironment_kSimd128SlotCount_.p(),
            );
        }
        // Allocate new slots until we run out of them.
        while any_of_be3e(
            map_MachineRepresentation_i32::cbegin::<__tree_node_1bd3>(slot_count),
            map_MachineRepresentation_i32::cend::<__tree_node_1bd3>(slot_count),
            TestEnvironment_AddStackSlots_Lambda { _empty: 0 },
        ) {
            // Pick a random MachineRepresentation from supported_reps_.
            let rep = Self::CreateRandomMachineRepresentation(this);
            let entry =
                map_MachineRepresentation_i32::__Cr_find_MachineRepresentation_ref_51da1(slot_count, &raw const rep);
            // We may have picked a representation for which all slots have already
            // been allocated.
            if (*__map_iterator::<__tree_iterator_a877>::__Cr_op_arrow_const_d543d(&raw const entry)).second > 0 {
                // Keep a map of (MachineRepresentation . std::vector<int>) with
                // allocated slots to pick from for each representation.
                let slot = slot_parameter_n;
                slot_parameter_n = slot_parameter_n.wrapping_sub(GetSlotSizeInBytes(rep) / kSystemPointerSize);
                Self::AddStackSlot(this, layout, slots, sig, rep, slot);
                let p_1 =
                    &raw mut (*__map_iterator::<__tree_iterator_a877>::__Cr_op_arrow_const_d543d(&raw const entry))
                        .second;
                *p_1 = (*p_1).wrapping_sub(1);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEnvironment_AddStackSlots_Lambda {
    pub _empty: u8,
}

impl TestEnvironment_AddStackSlots_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: pair<u8, i32>) -> bool {
        // True if there are slots left to allocate for this
        // representation.
        entry.second > 0
    }
}

impl TestEnvironment {
    #[inline]
    pub unsafe fn GenerateLayout(
        this: *mut Self,
        layout: *mut vector_AllocatedOperand,
        slots: *mut map_5536,
        sig: *mut SignatureBuilder_8166,
    ) {
        let mut general_mask = RegListBase::<Register>::FromBits(
            RegisterConfiguration::allocatable_general_codes_mask(rt::known(*GetRegConfig.p())()) as u16,
        );
        // kReturnRegister0 is used to hold the "teardown" code object, do not
        // generate moves using it.
        RegListBase::<Register>::clear(&raw mut general_mask, kReturnRegister0);
        let mut registers = __Cr_unique_ptr_b9cf3::<RegisterConfiguration>::new_165(
            RegisterConfiguration::RestrictGeneralRegisters(general_mask),
        );
        let _registers = rt::guard(&raw mut registers);
        for i in 0..Self::kGeneralRegisterCount {
            let code = RegisterConfiguration::GetAllocatableGeneralCode(registers.op_arrow(), i);
            Self::AddRegister(this, layout, sig, machine_representation::kTagged, code);
        }
        // We assume that Double, Float and Simd128 registers alias, depending on
        // kSimpleFPAliasing. For this reason, we allocate a Float, Double and
        // Simd128 together, hence the reason why `kDoubleRegisterCount` should be a
        // multiple of 3 and 2 in case Simd128 is not supported.
        let mut i: i32 = 0;
        while i < Self::kDoubleRegisterCount {
            if kFPAliasing != aliasing_kind::kCombine {
                // Allocate three registers at once if kSimd128 is supported, else
                // allocate in pairs.
                Self::AddRegister(
                    this,
                    layout,
                    sig,
                    machine_representation::kFloat32,
                    RegisterConfiguration::GetAllocatableFloatCode(registers.op_arrow(), i),
                );
                Self::AddRegister(
                    this,
                    layout,
                    sig,
                    machine_representation::kFloat64,
                    RegisterConfiguration::GetAllocatableDoubleCode(registers.op_arrow(), i.wrapping_add(1)),
                );
                if TestSimd128Moves() {
                    Self::AddRegister(
                        this,
                        layout,
                        sig,
                        machine_representation::kSimd128,
                        RegisterConfiguration::GetAllocatableSimd128Code(registers.op_arrow(), i.wrapping_add(2)),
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
                let first_simd128 = RegisterConfiguration::GetAllocatableSimd128Code(registers.op_arrow(), i);
                let second_simd128 =
                    RegisterConfiguration::GetAllocatableSimd128Code(registers.op_arrow(), i.wrapping_add(1));
                Self::AddRegister(this, layout, sig, machine_representation::kFloat32, first_simd128.wrapping_mul(4));
                Self::AddRegister(this, layout, sig, machine_representation::kFloat64, second_simd128.wrapping_mul(2));
                if TestSimd128Moves() {
                    let third_simd128 =
                        RegisterConfiguration::GetAllocatableSimd128Code(registers.op_arrow(), i.wrapping_add(2));
                    Self::AddRegister(this, layout, sig, machine_representation::kSimd128, third_simd128);
                    i = i.wrapping_add(1);
                }
            }
            i = i.wrapping_add(2);
        }
        // Initialise random constants.

        // While constants do not know about Smis, we need to be able to
        // differentiate between a pointer to a HeapNumber and an integer. For this
        // reason, we make sure all integers are Smis, including constants.
        for _ in 0..Self::kSmiConstantCount {
            let smi_value =
                Smi::FromInt(RandomNumberGenerator::NextInt_i32((*this).rng_, Smi::kMaxValue)).base.ptr() as isize;
            let mut constant = rt::room!(Constant);
            if kSystemPointerSize == 8 {
                constant = Constant::new_isize(smi_value);
            } else {
                Constant::ctor(&raw mut constant, smi_value as i32);
            }
            Self::AddConstant(this, machine_representation::kTagged, Self::AllocateConstant(this, constant));
        }
        // Float and Double constants can be moved to both Tagged and FP registers
        // or slots. Register them as compatible with both FP and Tagged
        // destinations.
        for _ in 0..Self::kFloatConstantCount {
            let virtual_register = Self::AllocateConstant(
                this,
                Constant::new(DoubleToFloat32(RandomNumberGenerator::NextDouble((*this).rng_))),
            );
            Self::AddConstant(this, machine_representation::kTagged, virtual_register);
            Self::AddConstant(this, machine_representation::kFloat32, virtual_register);
        }
        for _ in 0..Self::kDoubleConstantCount {
            let virtual_register =
                Self::AllocateConstant(this, Constant::new_f64(RandomNumberGenerator::NextDouble((*this).rng_)));
            Self::AddConstant(this, machine_representation::kTagged, virtual_register);
            Self::AddConstant(this, machine_representation::kFloat64, virtual_register);
        }
        // The "teardown" function returns a FixedArray with the resulting state.
        SignatureBuilder_8166::AddReturn_LinkageLocation(
            sig,
            LinkageLocation::ForRegister(kReturnRegister0.base.code() as i32, MachineType::AnyTagged()),
        );
        Self::AddStackSlots(this, layout, slots, sig);
    }

    #[inline]
    pub unsafe fn MakeCallDescriptor(this: *mut Self, sig: *mut Signature<LinkageLocation>) -> *mut CallDescriptor {
        let kTotalStackParameterCount = (*this).stack_slot_count_.wrapping_add(1);
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // callee-saved registers
        // callee-saved fp
        // flags
        Zone::New_CallDescriptor(
            Self::main_zone(this),
            CallDescriptor::kCallCodeObject,
            kCodeEntrypointTagForTesting,
            MachineType::AnyTagged(),
            LinkageLocation::ForAnyRegister(MachineType::AnyTagged()),
            sig,
            kTotalStackParameterCount as usize,
            Flags::<u8, u8>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
            kNoCalleeSaved,
            kNoCalleeSavedFp,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            rt::EMPTY.as_ptr(),
            RegListBase::<Register>::new(),
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        )
    }

    #[inline]
    pub unsafe fn AllocateConstant(this: *mut Self, constant: Constant) -> i32 {
        let virtual_register = InstructionSequence::NextVirtualRegister(&raw mut (*this).instructions_);
        InstructionSequence::AddConstant(&raw mut (*this).instructions_, virtual_register, constant);
        virtual_register
    }

    /// Register a constant referenced by `virtual_register` as compatible with
    /// `rep`.
    #[inline]
    pub unsafe fn AddConstant(this: *mut Self, mut rep: MachineRepresentation, virtual_register: i32) {
        let entry =
            map_f970::__Cr_find_MachineRepresentation_ref_14cd7(&raw mut (*this).allocated_constants_, &raw const rep);
        if __Cr_op_eq_T_T_414b9::<MachineRepresentation, vector_ConstantOperand, __tree_node_5996>(
            entry,
            map_f970::end::<__tree_node_5996>(&raw mut (*this).allocated_constants_),
        ) {
            {
                let mut t_2 = rt::room!([ConstantOperand; 1]);
                rt::temp!(t_1, vector_ConstantOperand);
                vector_ConstantOperand::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<ConstantOperand> {
                        __begin_: {
                            t_2 = [ConstantOperand::new(virtual_register)];
                            &raw const t_2
                        } as *const ConstantOperand,
                        __size_: 1,
                    },
                );
                map_f970::emplace_MachineRepresentation_ref(
                    &raw mut (*this).allocated_constants_,
                    &raw mut rep,
                    t_1.live(),
                );
            }
        } else {
            vector_ConstantOperand::__Cr_emplace_back_i32_ref_i32_ref_1091_890c4(
                &raw mut (*__map_iterator::<__tree_iterator_35ef>::__Cr_op_arrow_const_f7497(&raw const entry)).second,
                virtual_register,
            );
        }
    }

    // Register a new register or stack slot as compatible with `rep`. As opposed
    // to constants, registers and stack slots are written to on `setup` and read
    // from on `teardown`. Therefore they are part of the environment's layout,
    // and are parameters of the `test` function.

    #[inline]
    pub unsafe fn AddRegister(
        this: *mut Self,
        layout: *mut vector_AllocatedOperand,
        test_signature: *mut SignatureBuilder_8166,
        mut rep: MachineRepresentation,
        code: i32,
    ) {
        let operand = AllocatedOperand::new(LocationOperand::REGISTER, rep, code);
        vector_AllocatedOperand::__Cr_push_back_T_7444b(layout, operand);
        SignatureBuilder_8166::AddParam_LinkageLocation(
            test_signature,
            LinkageLocation::ForRegister(code, MachineType::TypeForRepresentation(rep, true)),
        );
        let entry =
            map_5536::__Cr_find_MachineRepresentation_ref_14cd7(&raw mut (*this).allocated_registers_, &raw const rep);
        if __Cr_op_eq_T_T_414b9::<MachineRepresentation, vector_AllocatedOperand, __tree_node_0594>(
            entry,
            map_5536::end::<__tree_node_0594>(&raw mut (*this).allocated_registers_),
        ) {
            {
                let mut t_2 = rt::room!([AllocatedOperand; 1]);
                rt::temp!(t_1, vector_AllocatedOperand);
                vector_AllocatedOperand::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<AllocatedOperand> {
                        __begin_: {
                            t_2 = [operand];
                            &raw const t_2
                        } as *const AllocatedOperand,
                        __size_: 1,
                    },
                );
                map_5536::emplace_MachineRepresentation_ref(
                    &raw mut (*this).allocated_registers_,
                    &raw mut rep,
                    t_1.live(),
                );
            }
        } else {
            vector_AllocatedOperand::__Cr_push_back_T_7444b(
                &raw mut (*__map_iterator::<__tree_iterator_b035>::__Cr_op_arrow_const_f7497(&raw const entry)).second,
                operand,
            );
        }
    }

    #[inline]
    pub unsafe fn AddStackSlot(
        this: *mut Self,
        layout: *mut vector_AllocatedOperand,
        slots: *mut map_5536,
        sig: *mut SignatureBuilder_8166,
        mut rep: MachineRepresentation,
        slot: i32,
    ) {
        let operand = AllocatedOperand::new(LocationOperand::STACK_SLOT, rep, slot);
        vector_AllocatedOperand::__Cr_push_back_T_7444b(layout, operand);
        SignatureBuilder_8166::AddParam_LinkageLocation(
            sig,
            LinkageLocation::ForCallerFrameSlot(slot, MachineType::TypeForRepresentation(rep, true)),
        );
        let entry = map_5536::__Cr_find_MachineRepresentation_ref_14cd7(slots, &raw const rep);
        if __Cr_op_eq_T_T_414b9::<MachineRepresentation, vector_AllocatedOperand, __tree_node_0594>(
            entry,
            map_5536::end::<__tree_node_0594>(slots),
        ) {
            {
                let mut t_2 = rt::room!([AllocatedOperand; 1]);
                rt::temp!(t_1, vector_AllocatedOperand);
                vector_AllocatedOperand::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<AllocatedOperand> {
                        __begin_: {
                            t_2 = [operand];
                            &raw const t_2
                        } as *const AllocatedOperand,
                        __size_: 1,
                    },
                );
                map_5536::emplace_MachineRepresentation_ref(slots, &raw mut rep, t_1.live());
            }
        } else {
            vector_AllocatedOperand::__Cr_push_back_T_7444b(
                &raw mut (*__map_iterator::<__tree_iterator_b035>::__Cr_op_arrow_const_f7497(&raw const entry)).second,
                operand,
            );
        }
    }

    /// Generate a random initial state to test moves against. A "state" is a
    /// packed FixedArray with Smis and HeapNumbers, according to the layout of the
    /// environment.
    #[inline]
    pub unsafe fn GenerateInitialState(this: *mut Self) -> Handle<FixedArray> {
        let state = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
            vector_AllocatedOperand::size(&raw const (*this).setup_layout_) as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        let state_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            state.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..state_len {
            match (*vector_AllocatedOperand::op_index(&raw mut (*this).setup_layout_, i as usize)).base.representation()
            {
                machine_representation::kTagged => {
                    TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                        state.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Smi::FromInt(RandomNumberGenerator::NextInt_i32((*this).rng_, Smi::kMaxValue)),
                    );
                }
                machine_representation::kFloat32 => {
                    // HeapNumbers are Float64 values. However, we will convert it to a
                    // Float32 and back inside `setup` and `teardown`. Make sure the value
                    // we pick fits in a Float32.
                    let num = DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(
                        FactoryBase::<Factory>::NewHeapNumber::<0>(
                            Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                            DoubleToFloat32(RandomNumberGenerator::NextDouble((*this).rng_)) as f64,
                        ),
                    );
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        state.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(num.internal_op_deref_const_6bcd5().base.base),
                        kDefaultMode,
                    );
                }
                machine_representation::kFloat64 => {
                    let num = DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(
                        FactoryBase::<Factory>::NewHeapNumber::<0>(
                            Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                            RandomNumberGenerator::NextDouble((*this).rng_),
                        ),
                    );
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        state.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(num.internal_op_deref_const_6bcd5().base.base),
                        kDefaultMode,
                    );
                }
                machine_representation::kSimd128 => {
                    let vector = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                            Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                            4,
                            allocation_type::kYoung,
                            AllocationHint::new(),
                        ),
                    );
                    for lane in 0..4i32 {
                        TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                            vector.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *mut TaggedArrayBase_FixedArray_Object,
                            lane as u32,
                            Smi::FromInt(RandomNumberGenerator::NextInt_i32((*this).rng_, Smi::kMaxValue)),
                        );
                    }
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        state.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(vector.internal_op_deref_const_6bcd5().base.base),
                        kDefaultMode,
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        state
    }

    /// Run the code generated by a CodeGeneratorTester against `state_in` and
    /// return a new resulting state.
    #[inline]
    pub unsafe fn Run(this: *mut Self, test: Handle<Code>, state_in: Handle<FixedArray>) -> DirectHandle<FixedArray> {
        let state_out = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                vector_AllocatedOperand::size(Self::TeardownLayout(this)) as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        {
            let setup: DirectHandle<Code> = {
                rt::temp!(t_1, vector_AllocatedOperand);
                BuildSetupFunction(
                    Self::main_isolate(this),
                    (*this).test_descriptor_,
                    Self::TeardownCallDescriptor(this),
                    {
                        vector_AllocatedOperand::__Cr_ctor_T_b7b0f(t_1.p(), &raw const (*this).setup_layout_);
                        t_1.live()
                    },
                    Self::TeardownLayout(this),
                )
            };
            // FunctionTester's return value is allocated in this inner HandleScope
            // and will be freed along with it. Copy the result into state_out.
            let _scope = rt::scoped(HandleScope::new(Self::main_isolate(this)));
            rt::local!(ft, FunctionTester);
            FunctionTester::ctor_DirectHandle_Code(ft, Self::main_isolate(this), setup, 2);
            let result = FunctionTester::CallChecked_FixedArray_081c(ft, test, state_in);
            let result_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                result_len,
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                    state_in.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"result_len == state_in->length().value()");
            TaggedArrayBase_FixedArray_Object::CopyElements_Tagged_FixedArray(
                Self::main_isolate(this),
                state_out.internal_op_deref_const_6bcd5(),
                0,
                result.internal_op_deref_const_6bcd5(),
                0,
                result_len,
                kDefaultMode,
            );
        }
        state_out
    }

    #[inline]
    pub unsafe fn TeardownLayout(this: *mut Self) -> *mut vector_AllocatedOperand {
        if (*this).layout_mode_ == kPreserveLayout {
            &raw mut (*this).setup_layout_
        } else {
            &raw mut (*this).teardown_layout_
        }
    }

    #[inline]
    pub unsafe fn TeardownCallDescriptor(this: *mut Self) -> *mut CallDescriptor {
        if (*this).layout_mode_ == kPreserveLayout { (*this).test_descriptor_ } else { (*this).teardown_descriptor_ }
    }

    /// For a given operand representing either a register or a stack slot, return
    /// what position it should live in inside a FixedArray state.
    #[inline]
    pub unsafe fn OperandToStatePosition(
        this: *const Self,
        layout: *mut vector_AllocatedOperand,
        operand: AllocatedOperand,
    ) -> i32 {
        // Search `layout_` for `operand`.
        let it = find_if_8d0e(
            vector_AllocatedOperand::cbegin(layout),
            vector_AllocatedOperand::cend(layout),
            TestEnvironment_OperandToStatePosition_Lambda { operand },
        );
        __Cr_distance_T_T_73_c1179::<AllocatedOperand>(vector_AllocatedOperand::cbegin(layout), it) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEnvironment_OperandToStatePosition_Lambda {
    pub operand: AllocatedOperand,
}

impl TestEnvironment_OperandToStatePosition_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, this_operand: *const AllocatedOperand) -> bool {
        InstructionOperand::Equals(&raw const (*this_operand).base.base, &raw const (*this).operand.base.base)
    }
}

impl TestEnvironment {
    #[inline]
    pub unsafe fn GetMoveSource(
        this: *mut Self,
        state: DirectHandle<FixedArray>,
        move_: *mut MoveOperands,
    ) -> Tagged_Object {
        let from = *MoveOperands::source(move_);
        if from.IsConstant() {
            let constant = InstructionSequence::GetConstant(
                &raw const (*this).instructions_,
                ConstantOperand::cast_InstructionOperand_ref(&raw const from).virtual_register(),
            );
            let constant_value: DirectHandle<Object> = match constant.type_() {
                Constant::kInt32 => DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
                    Tagged_Smi::new_usize(constant.ToInt32() as usize),
                    Self::main_isolate(this),
                )),
                Constant::kInt64 => DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
                    Tagged_Smi::new_usize(constant.ToInt64() as usize),
                    Self::main_isolate(this),
                )),
                Constant::kFloat32 => DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(FactoryBase::<
                    Factory,
                >::NewHeapNumber::<0>(
                    Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                    constant.ToFloat32() as f64,
                )),
                Constant::kFloat64 => DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(FactoryBase::<
                    Factory,
                >::NewHeapNumber::<0>(
                    Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                    Constant::ToFloat64(&raw const constant).value(),
                )),
                _ => rt::fatal!(V8_Fatal, c"unreachable code"),
            };
            constant_value.internal_op_deref_const_1a7e3()
        } else {
            let from_index = Self::OperandToStatePosition(
                this,
                &raw mut (*this).setup_layout_,
                AllocatedOperand::cast_InstructionOperand_ref(&raw const from),
            );
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                state.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                from_index as u32,
            )
        }
    }

    /// Perform the given list of sequential moves on `state_in` and return a newly
    /// allocated state with the results.
    #[inline]
    pub unsafe fn SimulateSequentialMoves(
        this: *mut Self,
        moves: *mut ParallelMove,
        state_in: DirectHandle<FixedArray>,
    ) -> DirectHandle<FixedArray> {
        let state_out = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                vector_AllocatedOperand::size(&raw const (*this).setup_layout_) as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        // We do not want to modify `state_in` in place so perform the moves on a
        // copy.
        let state_in_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            state_in.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        TaggedArrayBase_FixedArray_Object::CopyElements_Tagged_FixedArray(
            Self::main_isolate(this),
            state_out.internal_op_deref_const_6bcd5(),
            0,
            state_in.internal_op_deref_const_6bcd5(),
            0,
            state_in_len,
            kDefaultMode,
        );
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            let to_index = Self::OperandToStatePosition(
                this,
                Self::TeardownLayout(this),
                AllocatedOperand::cast_InstructionOperand_ref(MoveOperands::destination(move_)),
            );
            let source = Self::GetMoveSource(this, state_out, move_);
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                state_out.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                to_index as u32,
                source,
                kDefaultMode,
            );
        }
        state_out
    }

    /// Perform the given list of parallel moves on `state_in` and return a newly
    /// allocated state with the results.
    #[inline]
    pub unsafe fn SimulateParallelMoves(
        this: *mut Self,
        moves: *mut ParallelMove,
        state_in: DirectHandle<FixedArray>,
    ) -> DirectHandle<FixedArray> {
        let state_out = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                vector_AllocatedOperand::size(&raw const (*this).teardown_layout_) as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            let to_index = Self::OperandToStatePosition(
                this,
                Self::TeardownLayout(this),
                AllocatedOperand::cast_InstructionOperand_ref(MoveOperands::destination(move_)),
            );
            let source = Self::GetMoveSource(this, state_in, move_);
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                state_out.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                to_index as u32,
                source,
                kDefaultMode,
            );
        }
        // If we generated redundant moves, they were eliminated automatically and
        // don't appear in the parallel move. Simulate them now.
        for operand in rt::each(
            vector_AllocatedOperand::begin(&raw mut (*this).teardown_layout_).__i_,
            vector_AllocatedOperand::end(&raw mut (*this).teardown_layout_).__i_,
        ) {
            let to_index = Self::OperandToStatePosition(this, Self::TeardownLayout(this), *operand);
            if IsUndefined(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                state_out.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                to_index as u32,
            )) {
                let from_index = Self::OperandToStatePosition(this, &raw mut (*this).setup_layout_, *operand);
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    state_out.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    to_index as u32,
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        state_in.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        from_index as u32,
                    ),
                    kDefaultMode,
                );
            }
        }
        state_out
    }

    /// Perform the given list of swaps on `state_in` and return a newly allocated
    /// state with the results.
    #[inline]
    pub unsafe fn SimulateSwaps(
        this: *mut Self,
        swaps: *mut ParallelMove,
        state_in: DirectHandle<FixedArray>,
    ) -> DirectHandle<FixedArray> {
        let state_out = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(Self::main_isolate(this)) as *mut FactoryBase<Factory>,
                vector_AllocatedOperand::size(&raw const (*this).setup_layout_) as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        // We do not want to modify `state_in` in place so perform the swaps on a
        // copy.
        let state_in_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            state_in.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        TaggedArrayBase_FixedArray_Object::CopyElements_Tagged_FixedArray(
            Self::main_isolate(this),
            state_out.internal_op_deref_const_6bcd5(),
            0,
            state_in.internal_op_deref_const_6bcd5(),
            0,
            state_in_len,
            kDefaultMode,
        );
        for swap in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(swaps as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(swaps as *mut ZoneVector<*mut MoveOperands>),
        ) {
            let lhs_index = Self::OperandToStatePosition(
                this,
                &raw mut (*this).setup_layout_,
                AllocatedOperand::cast_InstructionOperand_ref(MoveOperands::destination(swap)),
            );
            let rhs_index = Self::OperandToStatePosition(
                this,
                &raw mut (*this).setup_layout_,
                AllocatedOperand::cast_InstructionOperand_ref(MoveOperands::source(swap)),
            );
            let lhs = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    state_out.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    lhs_index as u32,
                ),
                Self::main_isolate(this),
            );
            let rhs = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    state_out.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    rhs_index as u32,
                ),
                Self::main_isolate(this),
            );
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                state_out.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                lhs_index as u32,
                rhs.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                state_out.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                rhs_index as u32,
                lhs.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
        }
        state_out
    }

    /// Compare the given state with a reference.
    #[inline]
    pub unsafe fn CheckState(this: *mut Self, actual: DirectHandle<FixedArray>, expected: DirectHandle<FixedArray>) {
        let mut i: i32 = 0;
        while i < vector_AllocatedOperand::size(Self::TeardownLayout(this)) as i32 {
            let actual_value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    actual.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i as u32,
                ),
                Self::main_isolate(this),
            );
            let expected_value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    expected.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i as u32,
                ),
                Self::main_isolate(this),
            );
            if !Self::CompareValues(
                this,
                actual_value,
                expected_value,
                (*vector_AllocatedOperand::op_index(Self::TeardownLayout(this), i as usize)).base.representation(),
            ) {
                rt::local!(expected_str, ostringstream);
                ostringstream::ctor(expected_str);
                let _expected_str = rt::guard(expected_str);
                PrintStateValue(
                    expected_str as *mut ostream,
                    Self::main_isolate(this),
                    expected_value,
                    *vector_AllocatedOperand::op_index(Self::TeardownLayout(this), i as usize),
                );
                rt::local!(actual_str, ostringstream);
                ostringstream::ctor(actual_str);
                let _actual_str = rt::guard(actual_str);
                PrintStateValue(
                    actual_str as *mut ostream,
                    Self::main_isolate(this),
                    actual_value,
                    *vector_AllocatedOperand::op_index(Self::TeardownLayout(this), i as usize),
                );
                {
                    rt::temp!(t_1, string);
                    rt::temp!(t_2, string);
                    V8_Fatal(
                        c"Expected: '%s' but got '%s'".as_ptr(),
                        rt::va!(
                            string::__Cr_c_str_const_e0295({
                                ostringstream::str__const(t_1.p(), expected_str);
                                t_1.live()
                            }),
                            string::__Cr_c_str_const_e0295({
                                ostringstream::str__const(t_2.p(), actual_str);
                                t_2.live()
                            })
                        ),
                    )
                }
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn CompareValues(
        this: *mut Self,
        actual: DirectHandle<Object>,
        expected: DirectHandle<Object>,
        rep: MachineRepresentation,
    ) -> bool {
        match rep {
            machine_representation::kTagged | machine_representation::kFloat32 | machine_representation::kFloat64 => {
                Object::StrictEquals(actual.internal_op_deref_const_1a7e3(), expected.internal_op_deref_const_1a7e3())
            }
            machine_representation::kSimd128 => {
                for lane in 0..4i32 {
                    let actual_lane = Cast_Smi_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                                actual.internal_op_deref_const_1a7e3(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            lane as u32,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .value();
                    let expected_lane = Cast_Smi_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                                expected.internal_op_deref_const_1a7e3(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            lane as u32,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .value();
                    if actual_lane != expected_lane {
                        return false;
                    }
                }
                true
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

pub type TestEnvironment_OperandConstraint = u32;
impl TestEnvironment {
    pub const kNone: TestEnvironment_OperandConstraint = 0;
    /// Restrict operands to non-constants. This is useful when generating a
    /// destination.
    pub const kCannotBeConstant: TestEnvironment_OperandConstraint = 1;

    /// Generate sequential moves at random. Note that they may not be compatible
    /// between each other as this doesn't matter to the code generator.
    #[inline]
    pub unsafe fn GenerateRandomMoves(this: *mut Self, size: i32, move_mode: MoveMode) -> *mut ParallelMove {
        let parallel_move = Zone::internal_New_T_102_41a51::<ParallelMove>(
            Self::main_zone(this),
            ParallelMove::new(Self::main_zone(this)),
        );
        let mut i: i32 = 0;
        while i < size {
            let rep = Self::CreateRandomMachineRepresentation(this);
            let source = Self::CreateRandomOperand(this, Self::kNone, rep, kInput);
            let mut mo =
                MoveOperands::new(source, Self::CreateRandomOperand(this, Self::kCannotBeConstant, rep, kOutput));
            // It isn't valid to call `AssembleMove` and `AssembleSwap` with redundant
            // moves.
            if MoveOperands::IsRedundant(&raw const mo) {
                continue;
            }
            ParallelMove::AddMove(
                parallel_move,
                MoveOperands::source(&raw mut mo),
                MoveOperands::destination(&raw mut mo),
            );
            i = i.wrapping_add(1);
        }
        parallel_move
    }

    /// Generate parallel moves at random. Generate exactly one move for each
    /// available destination operand. Since the output layout is different from
    /// the input layout, this ensures that each destination operand is initialized
    /// with one of the values in the input fixed array.
    #[inline]
    pub unsafe fn GenerateRandomParallelMoves(this: *mut Self) -> *mut ParallelMove {
        let parallel_move = Zone::internal_New_T_102_41a51::<ParallelMove>(
            Self::main_zone(this),
            ParallelMove::new(Self::main_zone(this)),
        );
        rt::local!(destinations, vector_AllocatedOperand);
        vector_AllocatedOperand::__Cr_ctor_T_b7b0f(destinations, &raw const (*this).teardown_layout_);
        let _destinations = rt::guard(destinations);
        shuffle_5802(
            vector_AllocatedOperand::begin(destinations),
            vector_AllocatedOperand::end(destinations),
            (*this).rng_,
        );
        let mut i: usize = 0;
        while i < vector_AllocatedOperand::size(destinations) {
            let rep = (*vector_AllocatedOperand::op_index(destinations, i)).base.representation();
            let source = Self::CreateRandomOperand(this, Self::kNone, rep, kInput);
            let mut mo = MoveOperands::new(source, (*vector_AllocatedOperand::op_index(destinations, i)).base.base);
            ParallelMove::AddMove(
                parallel_move,
                MoveOperands::source(&raw mut mo),
                MoveOperands::destination(&raw mut mo),
            );
            i = i.wrapping_add(1);
        }
        parallel_move
    }

    #[inline]
    pub unsafe fn GenerateRandomSwaps(this: *mut Self, size: i32) -> *mut ParallelMove {
        let parallel_move = Zone::internal_New_T_102_41a51::<ParallelMove>(
            Self::main_zone(this),
            ParallelMove::new(Self::main_zone(this)),
        );
        let mut i: i32 = 0;
        while i < size {
            let rep = Self::CreateRandomMachineRepresentation(this);
            let mut lhs = Self::CreateRandomOperand(this, Self::kCannotBeConstant, rep, kOutput);
            let mut rhs = Self::CreateRandomOperand(this, Self::kCannotBeConstant, rep, kInput);
            let mo = MoveOperands::new(lhs, rhs);
            // It isn't valid to call `AssembleMove` and `AssembleSwap` with redundant
            // moves.
            if MoveOperands::IsRedundant(&raw const mo) {
                continue;
            }
            // Canonicalize the swap: the register operand has to be the left hand
            // side.
            if InstructionOperand::IsStackSlot(&raw const lhs) || InstructionOperand::IsFPStackSlot(&raw const lhs) {
                __Cr_swap_T_T_41_4e003::<InstructionOperand>(&raw mut lhs, &raw mut rhs);
            }
            ParallelMove::AddMove(parallel_move, &raw const lhs, &raw const rhs);
            // Iterate only when a swap was created.
            i = i.wrapping_add(1);
        }
        parallel_move
    }

    #[inline]
    pub unsafe fn CreateRandomMachineRepresentation(this: *mut Self) -> MachineRepresentation {
        let index = RandomNumberGenerator::NextInt_i32(
            (*this).rng_,
            vector_JsType::size(&raw const (*this).supported_reps_) as i32,
        );
        *vector_JsType::op_index(&raw mut (*this).supported_reps_, index as usize)
    }

    #[inline]
    pub unsafe fn CreateRandomOperand(
        this: *mut Self,
        constraint: TestEnvironment_OperandConstraint,
        rep: MachineRepresentation,
        operand_lifetime: OperandLifetime,
    ) -> InstructionOperand {
        // Only generate a Constant if the operand is a source and we have a
        // constant with a compatible representation in stock.
        let generate_constant = constraint != Self::kCannotBeConstant
            && __Cr_op_ne_T_T_c0603::<MachineRepresentation, vector_ConstantOperand, __tree_node_5996>(
                map_f970::__Cr_find_MachineRepresentation_ref_14cd7(
                    &raw mut (*this).allocated_constants_,
                    &raw const rep,
                ),
                map_f970::end::<__tree_node_5996>(&raw mut (*this).allocated_constants_),
            );
        match RandomNumberGenerator::NextInt_i32((*this).rng_, if generate_constant { 3 } else { 2 }) {
            0 => return Self::CreateRandomStackSlotOperand_OperandLifetime(this, rep, operand_lifetime).base.base,
            1 => return Self::CreateRandomRegisterOperand(this, rep).base.base,
            2 => return Self::CreateRandomConstant(this, rep).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn CreateRandomRegisterOperand(this: *mut Self, rep: MachineRepresentation) -> AllocatedOperand {
        let index = RandomNumberGenerator::NextInt_i32(
            (*this).rng_,
            vector_AllocatedOperand::size(map_5536::op_index_MachineRepresentation_ref(
                &raw mut (*this).allocated_registers_,
                &raw const rep,
            )) as i32,
        );
        *vector_AllocatedOperand::op_index(
            map_5536::op_index_MachineRepresentation_ref(&raw mut (*this).allocated_registers_, &raw const rep),
            index as usize,
        )
    }

    #[inline]
    pub unsafe fn AllocatedSlotsIn(this: *mut Self) -> *mut map_5536 { &raw mut (*this).allocated_slots_in_ }

    #[inline]
    pub unsafe fn AllocatedSlotsOut(this: *mut Self) -> *mut map_5536 {
        if (*this).layout_mode_ == kPreserveLayout {
            &raw mut (*this).allocated_slots_in_
        } else {
            &raw mut (*this).allocated_slots_out_
        }
    }

    #[inline]
    pub unsafe fn CreateRandomStackSlotOperand(
        this: *mut Self,
        rep: MachineRepresentation,
        slots: *mut map_5536,
    ) -> AllocatedOperand {
        let index = RandomNumberGenerator::NextInt_i32(
            (*this).rng_,
            vector_AllocatedOperand::size(map_5536::op_index_MachineRepresentation_ref(
                Self::AllocatedSlotsIn(this),
                &raw const rep,
            )) as i32,
        );
        *vector_AllocatedOperand::op_index(
            map_5536::op_index_MachineRepresentation_ref(slots, &raw const rep),
            index as usize,
        )
    }

    #[inline]
    pub unsafe fn CreateRandomStackSlotOperand_OperandLifetime(
        this: *mut Self,
        rep: MachineRepresentation,
        operand_lifetime: OperandLifetime,
    ) -> AllocatedOperand {
        Self::CreateRandomStackSlotOperand(
            this,
            rep,
            if operand_lifetime == kInput { Self::AllocatedSlotsIn(this) } else { Self::AllocatedSlotsOut(this) },
        )
    }

    #[inline]
    pub unsafe fn CreateRandomConstant(this: *mut Self, rep: MachineRepresentation) -> ConstantOperand {
        let index = RandomNumberGenerator::NextInt_i32(
            (*this).rng_,
            vector_ConstantOperand::size(map_f970::op_index_MachineRepresentation_ref(
                &raw mut (*this).allocated_constants_,
                &raw const rep,
            )) as i32,
        );
        *vector_ConstantOperand::op_index(
            map_f970::op_index_MachineRepresentation_ref(&raw mut (*this).allocated_constants_, &raw const rep),
            index as usize,
        )
    }

    #[inline]
    pub unsafe fn NewBlock(zone: *mut Zone, rpo: RpoNumber) -> *mut InstructionBlock {
        Zone::New_InstructionBlock(
            zone,
            zone,
            rpo,
            RpoNumber::Invalid(),
            RpoNumber::Invalid(),
            RpoNumber::Invalid(),
            false,
            false,
        )
    }

    #[inline]
    pub unsafe fn rng(this: *const Self) -> *mut RandomNumberGenerator { (*this).rng_ }

    #[inline]
    pub unsafe fn instructions(this: *mut Self) -> *mut InstructionSequence { &raw mut (*this).instructions_ }

    #[inline]
    pub unsafe fn test_descriptor(this: *mut Self) -> *mut CallDescriptor { (*this).test_descriptor_ }

    #[inline]
    pub unsafe fn stack_slot_count(this: *const Self) -> i32 { (*this).stack_slot_count_ }

    #[inline]
    pub unsafe fn layout_mode(this: *const Self) -> LayoutMode { (*this).layout_mode_ }
}

/// Wrapper around the CodeGenerator. Code generated by this can
/// only be called using the given `TestEnvironment`.
/// Kept in `v8::internal::compiler` because `CodeGenerator` friends
/// `class CodeGeneratorTester`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTester {
    pub zone_: *mut Zone,
    pub info_: OptimizedCompilationInfo,
    pub linkage_: Linkage,
    pub frame_: Frame,
    pub generator_: *mut CodeGenerator,
    /// List of operands to be moved from stack parameters to spill slots.
    pub spill_slots_: vector_4224,
    pub first_scratch_spill_slot_: i32,
}

impl rt::Destroy for CodeGeneratorTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeGeneratorTester) { CodeGeneratorTester::dtor(this) }
}

impl CodeGeneratorTester {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        environment: *mut TestEnvironment,
        extra_stack_space: i32,
        scratch_spill_slots: i32,
    ) {
        (*this).zone_ = TestEnvironment::main_zone(environment);
        OptimizedCompilationInfo::ctor(
            &raw mut (*this).info_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"test".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            TestEnvironment::main_zone(environment),
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        (*this).linkage_ = Linkage::new(TestEnvironment::test_descriptor(environment));
        Frame::ctor(
            &raw mut (*this).frame_,
            CallDescriptor::CalculateFixedFrameSize(
                TestEnvironment::test_descriptor(environment),
                code_kind::FOR_TESTING,
            ),
            TestEnvironment::main_zone(environment),
        );
        (*this).spill_slots_ = vector_4224::new();
        (*this).first_scratch_spill_slot_ = 0;
        // Pick half of the stack parameters at random and move them into spill
        // slots, separated by `extra_stack_space` bytes.
        // When testing a move with stack slots using CheckAssembleMove or
        // CheckAssembleSwap, we'll transparently make use of local spill slots
        // instead of stack parameters for those that were picked. This allows us to
        // test negative, positive, far and near ranges.
        if TestEnvironment::layout_mode(environment) == kPreserveLayout {
            let mut i: i32 = 0;
            while i < TestEnvironment::stack_slot_count(environment) / 2 {
                let rep = TestEnvironment::CreateRandomMachineRepresentation(environment);
                let mut old_slot = LocationOperand::cast_InstructionOperand_ref(
                    &TestEnvironment::CreateRandomStackSlotOperand_OperandLifetime(environment, rep, kInput).base.base,
                );
                // Do not pick the same slot twice.
                if !__Cr_op_eq_T_T_bc68b::<pair<LocationOperand, LocationOperand>>(
                    Self::GetSpillSlot(this, &raw mut old_slot as *mut InstructionOperand),
                    vector_4224::end(&raw mut (*this).spill_slots_),
                ) {
                    continue;
                }
                let new_slot = AllocatedOperand::new(
                    LocationOperand::STACK_SLOT,
                    rep,
                    Frame::AllocateSpillSlot(&raw mut (*this).frame_, GetSlotSizeInBytes(rep), 0, false),
                )
                .base;
                // Artificially create space on the stack by allocating a new slot.
                if extra_stack_space > 0 {
                    Frame::AllocateSpillSlot(&raw mut (*this).frame_, extra_stack_space, 0, false);
                }
                vector_4224::__Cr_emplace_back_T_T_1091_e37cb(&raw mut (*this).spill_slots_, old_slot, new_slot);
                i = i.wrapping_add(1);
            }
        }
        if scratch_spill_slots > 0 {
            let end_slot = Frame::AllocateSpillSlot(
                &raw mut (*this).frame_,
                scratch_spill_slots.wrapping_mul(kSystemPointerSize),
                kSimd128Size,
                false,
            );
            (*this).first_scratch_spill_slot_ = end_slot.wrapping_sub(scratch_spill_slots).wrapping_add(1);
        }
        let kMaxUnoptimizedFrameHeight: usize = 0;
        let kMaxPushedArgumentCount: usize = 0;
        let p_1 = rt::operator_new(size_of::<CodeGenerator>()) as *mut CodeGenerator;
        CodeGenerator::ctor(
            p_1,
            TestEnvironment::main_zone(environment),
            &raw mut (*this).frame_,
            &raw mut (*this).linkage_,
            TestEnvironment::instructions(environment),
            &raw mut (*this).info_,
            TestEnvironment::main_isolate(environment),
            __Cr_optional_15d95::<OsrHelper>::__Cr_new_0c043(),
            kNoSourcePosition,
            std::ptr::null_mut::<JumpOptimizationInfo>(),
            &AssemblerOptions::Default_(TestEnvironment::main_isolate(environment)),
            builtin::NoBuiltinId,
            kMaxUnoptimizedFrameHeight,
            kMaxPushedArgumentCount,
            std::ptr::null::<i8>(),
        );
        (*this).generator_ = p_1;
        MacroAssembler::CodeEntry(CodeGenerator::masm((*this).generator_));
        // Force a frame to be created.
        FrameAccessState::MarkHasFrame(CodeGenerator::frame_access_state((*this).generator_), true);
        CodeGenerator::AssembleConstructFrame((*this).generator_);
        // TODO(all): Generate a stack check here so that we fail gracefully if the
        // frame is too big.

        // Move chosen stack parameters into spill slots.
        for mut move_ in rt::values(
            vector_4224::begin(&raw mut (*this).spill_slots_).__i_,
            vector_4224::end(&raw mut (*this).spill_slots_).__i_,
        ) {
            CodeGenerator::AssembleMove(
                (*this).generator_,
                &raw mut move_.first as *mut InstructionOperand,
                &raw mut move_.second as *mut InstructionOperand,
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).generator_.is_null() {
            ((**((*this).generator_ as *const *const CodeGenerator_vtable)).delete)((*this).generator_);
        }
        vector_4224::__Cr_dtor_6810b(&raw mut (*this).spill_slots_);
        OptimizedCompilationInfo::dtor(&raw mut (*this).info_);
    }

    #[inline]
    pub unsafe fn AssembleConstructFrameForTest(generator: *mut CodeGenerator) {
        MacroAssembler::CodeEntry(CodeGenerator::masm(generator));
        FrameAccessState::MarkHasFrame(CodeGenerator::frame_access_state(generator), true);
        CodeGenerator::AssembleConstructFrame(generator);
    }

    #[inline]
    pub unsafe fn GetSpillSlot(this: *mut Self, op: *mut InstructionOperand) -> __wrap_iter_cf9f {
        if InstructionOperand::IsAnyStackSlot(op) {
            let slot = LocationOperand::cast_InstructionOperand_ref(op);
            find_if_8478(
                vector_4224::begin(&raw mut (*this).spill_slots_),
                vector_4224::end(&raw mut (*this).spill_slots_),
                CodeGeneratorTester_GetSpillSlot_Lambda { slot },
            )
        } else {
            vector_4224::end(&raw mut (*this).spill_slots_)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTester_GetSpillSlot_Lambda {
    pub slot: LocationOperand,
}

impl CodeGeneratorTester_GetSpillSlot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, moved_pair: pair<LocationOperand, LocationOperand>) -> bool {
        moved_pair.first.index() == (*this).slot.index()
    }
}

impl CodeGeneratorTester {
    /// If the operand corresponds to a spill slot, return it. Else just pass it
    /// through.
    #[inline]
    pub unsafe fn MaybeTranslateSlot(this: *mut Self, op: *mut InstructionOperand) -> *mut InstructionOperand {
        let it = Self::GetSpillSlot(this, op);
        if !__Cr_op_eq_T_T_bc68b::<pair<LocationOperand, LocationOperand>>(
            it,
            vector_4224::end(&raw mut (*this).spill_slots_),
        ) {
            // The second element is the spill slot associated with op.
            &raw mut (*it.op_arrow()).second as *mut InstructionOperand
        } else {
            op
        }
    }

    #[inline]
    pub unsafe fn CreateTailCall(this: *mut Self, first_unused_stack_slot: i32) -> *mut Instruction {
        let unpadded_stack_param_slots = first_unused_stack_slot.wrapping_sub(kReturnAddressStackSlotCount);
        let mut callee: [InstructionOperand; 3] = [
            AllocatedOperand::new(
                LocationOperand::REGISTER,
                machine_representation::kTagged,
                kReturnRegister0.base.code() as i32,
            )
            .base
            .base,
            ImmediateOperand::new(ImmediateOperand::INLINE_INT32, unpadded_stack_param_slots).base,
            ImmediateOperand::new(ImmediateOperand::INLINE_INT32, first_unused_stack_slot).base,
        ];
        let tail_call = Instruction::New_usize(
            (*this).zone_,
            kArchTailCallCodeObject,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            rt::len(&raw const callee),
            &raw mut callee as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        tail_call
    }
}

pub type CodeGeneratorTester_PushTypeFlag = u32;
impl CodeGeneratorTester {
    pub const kRegisterPush: CodeGeneratorTester_PushTypeFlag = CodeGenerator::kRegisterPush;
    pub const kStackSlotPush: CodeGeneratorTester_PushTypeFlag = CodeGenerator::kStackSlotPush;
    pub const kScalarPush: CodeGeneratorTester_PushTypeFlag = CodeGenerator::kScalarPush;

    #[inline]
    pub unsafe fn CheckAssembleTailCallGaps(
        this: *mut Self,
        instr: *mut Instruction,
        first_unused_stack_slot: i32,
        push_type: CodeGeneratorTester_PushTypeFlag,
    ) {
        CodeGenerator::AssembleTailCallBeforeGap((*this).generator_, instr, first_unused_stack_slot);
        let supported = (push_type & CodeGenerator::kScalarPush) == push_type;
        if supported {
            // Architectures supporting folding adjacent pushes should now have
            // resolved all moves.
            let range_1 = *Instruction::parallel_moves(instr).offset(Instruction::FIRST_GAP_POSITION as isize);
            for move_ in rt::each(
                ZoneVector::<*mut MoveOperands>::begin(range_1 as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(range_1 as *mut ZoneVector<*mut MoveOperands>),
            ) {
                rt::check!(MoveOperands::IsEliminated(*move_), V8_Fatal, c"move->IsEliminated()");
            }
        }
        CodeGenerator::AssembleGaps((*this).generator_, instr);
        CodeGenerator::AssembleTailCallAfterGap((*this).generator_, instr, first_unused_stack_slot);
    }

    #[inline]
    pub unsafe fn CheckAssembleMove(
        this: *mut Self,
        source: *mut InstructionOperand,
        destination: *mut InstructionOperand,
    ) {
        let start = AssemblerBase::pc_offset(CodeGenerator::masm((*this).generator_) as *const AssemblerBase);
        CodeGenerator::AssembleMove(
            (*this).generator_,
            Self::MaybeTranslateSlot(this, source),
            Self::MaybeTranslateSlot(this, destination),
        );
        rt::check!(
            AssemblerBase::pc_offset(CodeGenerator::masm((*this).generator_) as *const AssemblerBase) > start,
            V8_Fatal,
            c"generator_->masm()->pc_offset() > start"
        );
    }

    #[inline]
    pub unsafe fn CheckAssembleMoves(this: *mut Self, moves: *mut ParallelMove) {
        for m in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            MoveOperands::set_source(m, *Self::MaybeTranslateSlot(this, MoveOperands::source(m)));
            MoveOperands::set_destination(m, *Self::MaybeTranslateSlot(this, MoveOperands::destination(m)));
        }
        GapResolver::Resolve(CodeGenerator::resolver((*this).generator_), moves);
    }

    #[inline]
    pub unsafe fn CheckAssembleSwap(
        this: *mut Self,
        source: *mut InstructionOperand,
        destination: *mut InstructionOperand,
    ) {
        let start = AssemblerBase::pc_offset(CodeGenerator::masm((*this).generator_) as *const AssemblerBase);
        CodeGenerator::AssembleSwap(
            (*this).generator_,
            Self::MaybeTranslateSlot(this, source),
            Self::MaybeTranslateSlot(this, destination),
        );
        rt::check!(
            AssemblerBase::pc_offset(CodeGenerator::masm((*this).generator_) as *const AssemblerBase) > start,
            V8_Fatal,
            c"generator_->masm()->pc_offset() > start"
        );
    }

    #[inline]
    pub unsafe fn Finalize(this: *mut Self) -> Handle<Code> {
        CodeGenerator::FinishCode((*this).generator_);
        SafepointTableBuilder::Emit(
            CodeGenerator::safepoints((*this).generator_),
            CodeGenerator::masm((*this).generator_) as *mut Assembler,
            Frame::GetTotalFrameSlotCount(&raw const (*this).frame_),
        );
        CodeGenerator::MaybeEmitOutOfLineConstantPool((*this).generator_);
        CodeGenerator::FinalizeCode((*this).generator_).ToHandleChecked()
    }

    #[inline]
    pub unsafe fn FinalizeForExecuting(this: *mut Self) -> Handle<Code> {
        // The test environment expects us to have performed moves on stack
        // parameters. However, some of them are mapped to local spill slots. They
        // should be moved back into stack parameters so their values are passed
        // along to the `teardown` function.
        for mut move_ in rt::values(
            vector_4224::begin(&raw mut (*this).spill_slots_).__i_,
            vector_4224::end(&raw mut (*this).spill_slots_).__i_,
        ) {
            CodeGenerator::AssembleMove(
                (*this).generator_,
                &raw mut move_.second as *mut InstructionOperand,
                &raw mut move_.first as *mut InstructionOperand,
            );
        }
        let sequence = CodeGenerator::instructions((*this).generator_);
        InstructionSequence::StartBlock(sequence, RpoNumber::FromInt(0));
        // The environment expects this code to tail-call to its first parameter
        // placed in `kReturnRegister0`.
        InstructionSequence::AddInstruction(sequence, Instruction::New((*this).zone_, kArchPrepareTailCall));
        let unpadded_stack_param_slots = CallDescriptor::GetOffsetToFirstUnusedStackSlot(
            Linkage::GetIncomingDescriptor(&raw const (*this).linkage_),
        )
        .wrapping_sub(1);
        let mut callee: [InstructionOperand; 4] = [
            AllocatedOperand::new(
                LocationOperand::REGISTER,
                machine_representation::kTagged,
                kReturnRegister0.base.code() as i32,
            )
            .base
            .base,
            ImmediateOperand::new(
                ImmediateOperand::INLINE_INT32,
                (kCodeEntrypointTagForTesting >> kCodeEntrypointTagShift) as i32,
            )
            .base,
            ImmediateOperand::new(ImmediateOperand::INLINE_INT32, unpadded_stack_param_slots).base,
            ImmediateOperand::new(
                ImmediateOperand::INLINE_INT32,
                CodeGeneratorTester_FinalizeForExecuting_first_unused_stack_slot,
            )
            .base,
        ];
        let tail_call = Instruction::New_usize(
            (*this).zone_,
            kArchTailCallCodeObject,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            rt::len(&raw const callee),
            &raw mut callee as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        InstructionSequence::AddInstruction(sequence, tail_call);
        InstructionSequence::EndBlock(sequence, RpoNumber::FromInt(0));
        CodeGenerator::AssembleBlock(
            (*this).generator_,
            InstructionSequence::InstructionBlockAt(sequence, RpoNumber::FromInt(0)),
        );
        Self::Finalize(this)
    }
}

pub const CodeGeneratorTester_FinalizeForExecuting_first_unused_stack_slot: i32 = kReturnAddressStackSlotCount;

impl CodeGeneratorTester {
    #[inline]
    pub unsafe fn first_scratch_spill_slot(this: *const Self) -> i32 { (*this).first_scratch_spill_slot_ }
}

pub const kExtraSpace: i32 = 1 * KB;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_FuzzAssembleMove_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_FuzzAssembleMove_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleMove_Test),
    pub delete: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleMove_Test),
    pub SetUp: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleMove_Test),
    pub TearDown: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleMove_Test),
    pub TestBody: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleMove_Test),
    pub Setup: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleMove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGeneratorTest_FuzzAssembleMove_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTest_FuzzAssembleMove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTest_FuzzAssembleMove_Test_vtable {
        destroy: CodeGeneratorTest_FuzzAssembleMove_Test::dtor,
        delete: |p0| unsafe {
            CodeGeneratorTest_FuzzAssembleMove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGeneratorTest_FuzzAssembleMove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGeneratorTest_FuzzAssembleMove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const CodeGeneratorTest_FuzzAssembleMove_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, TestEnvironment);
        TestEnvironment::ctor(
            env,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            kPreserveLayout,
        );
        let _env = rt::guard(env);
        let state_in = TestEnvironment::GenerateInitialState(env);
        let moves = TestEnvironment::GenerateRandomMoves(env, 1000, kSequentialMoves);
        let expected = TestEnvironment::SimulateSequentialMoves(
            env,
            moves,
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(state_in),
        );
        // Test small and potentially large ranges separately.
        {
            let mut t_1 = rt::room!([i32; 2]);
            *(&raw mut t_1 as *mut i32) = 0;
            *(&raw mut t_1 as *mut i32).add(1) = kExtraSpace;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
            for extra_space in rt::values(range_1.begin(), range_1.end()) {
                rt::local!(c, CodeGeneratorTester);
                CodeGeneratorTester::ctor(c, env, extra_space, 0);
                let _c = rt::guard(c);
                for m in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
                    ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
                ) {
                    CodeGeneratorTester::CheckAssembleMove(c, MoveOperands::source(m), MoveOperands::destination(m));
                }
                let test = CodeGeneratorTester::FinalizeForExecuting(c);
                if FlagValues::print_code.to_bool() {
                    Print_1_usize(test.internal_op_deref_const_a21ff().base.base);
                }
                let actual = TestEnvironment::Run(env, test, state_in);
                TestEnvironment::CheckState(env, actual, expected);
            }
        }
    }
}

pub static CodeGeneratorTest_FuzzAssembleMove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGeneratorTest_FuzzAssembleMove_Test_test_info_() {
    *CodeGeneratorTest_FuzzAssembleMove_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b568);
        string::ctor_0(t_1.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FuzzAssembleMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1428,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1428,
            ),
            unique_ptr_b568::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CodeGeneratorTest_FuzzAssembleMove_Test>>(TestFactoryImpl::<
                        CodeGeneratorTest_FuzzAssembleMove_Test,
                    >::internal_new_f03a4(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTest_FuzzAssembleMove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

/// Test integration with the gap resolver by resolving parallel moves first.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_FuzzAssembleParallelMove_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_FuzzAssembleParallelMove_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleParallelMove_Test),
    pub delete: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleParallelMove_Test),
    pub SetUp: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleParallelMove_Test),
    pub TearDown: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleParallelMove_Test),
    pub TestBody: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleParallelMove_Test),
    pub Setup:
        unsafe fn(*mut CodeGeneratorTest_FuzzAssembleParallelMove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGeneratorTest_FuzzAssembleParallelMove_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTest_FuzzAssembleParallelMove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTest_FuzzAssembleParallelMove_Test_vtable {
        destroy: CodeGeneratorTest_FuzzAssembleParallelMove_Test::dtor,
        delete: |p0| unsafe {
            CodeGeneratorTest_FuzzAssembleParallelMove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGeneratorTest_FuzzAssembleParallelMove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGeneratorTest_FuzzAssembleParallelMove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const CodeGeneratorTest_FuzzAssembleParallelMove_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test integration with the gap resolver by resolving parallel moves first.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, TestEnvironment);
        TestEnvironment::ctor(
            env,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            kChangeLayout,
        );
        let _env = rt::guard(env);
        let state_in = TestEnvironment::GenerateInitialState(env);
        let moves = TestEnvironment::GenerateRandomParallelMoves(env);
        let state_out = TestEnvironment::SimulateParallelMoves(
            env,
            moves,
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(state_in),
        );
        rt::local!(c, CodeGeneratorTester);
        CodeGeneratorTester::ctor(c, env, 0, 0);
        let _c = rt::guard(c);
        // The gap resolver modifies the parallel move in-place. Copy and restore
        // it after assembling.
        CodeGeneratorTester::CheckAssembleMoves(c, moves);
        let test = CodeGeneratorTester::FinalizeForExecuting(c);
        if FlagValues::print_code.to_bool() {
            Print_1_usize(test.internal_op_deref_const_a21ff().base.base);
        }
        let actual = TestEnvironment::Run(env, test, state_in);
        TestEnvironment::CheckState(env, actual, state_out);
    }
}

pub static CodeGeneratorTest_FuzzAssembleParallelMove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGeneratorTest_FuzzAssembleParallelMove_Test_test_info_() {
    *CodeGeneratorTest_FuzzAssembleParallelMove_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c44c);
        string::ctor_0(t_1.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FuzzAssembleParallelMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1456,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1456,
            ),
            unique_ptr_c44c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGeneratorTest_FuzzAssembleParallelMove_Test>>(
                    TestFactoryImpl::<CodeGeneratorTest_FuzzAssembleParallelMove_Test>::internal_new_67473(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTest_FuzzAssembleParallelMove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_FuzzAssembleSwap_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_FuzzAssembleSwap_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleSwap_Test),
    pub delete: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleSwap_Test),
    pub SetUp: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleSwap_Test),
    pub TearDown: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleSwap_Test),
    pub TestBody: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleSwap_Test),
    pub Setup: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleSwap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGeneratorTest_FuzzAssembleSwap_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTest_FuzzAssembleSwap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTest_FuzzAssembleSwap_Test_vtable {
        destroy: CodeGeneratorTest_FuzzAssembleSwap_Test::dtor,
        delete: |p0| unsafe {
            CodeGeneratorTest_FuzzAssembleSwap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGeneratorTest_FuzzAssembleSwap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGeneratorTest_FuzzAssembleSwap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const CodeGeneratorTest_FuzzAssembleSwap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, TestEnvironment);
        TestEnvironment::ctor(
            env,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            kPreserveLayout,
        );
        let _env = rt::guard(env);
        let state_in = TestEnvironment::GenerateInitialState(env);
        let swaps = TestEnvironment::GenerateRandomSwaps(env, 1000);
        let expected =
            TestEnvironment::SimulateSwaps(env, swaps, DirectHandle::<FixedArray>::internal_new_T_674_f08ef(state_in));
        // Test small and potentially large ranges separately.
        {
            let mut t_1 = rt::room!([i32; 2]);
            *(&raw mut t_1 as *mut i32) = 0;
            *(&raw mut t_1 as *mut i32).add(1) = kExtraSpace;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
            for extra_space in rt::values(range_1.begin(), range_1.end()) {
                rt::local!(c, CodeGeneratorTester);
                CodeGeneratorTester::ctor(c, env, extra_space, 0);
                let _c = rt::guard(c);
                for s in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(swaps as *mut ZoneVector<*mut MoveOperands>),
                    ZoneVector::<*mut MoveOperands>::end(swaps as *mut ZoneVector<*mut MoveOperands>),
                ) {
                    CodeGeneratorTester::CheckAssembleSwap(c, MoveOperands::source(s), MoveOperands::destination(s));
                }
                let test = CodeGeneratorTester::FinalizeForExecuting(c);
                if FlagValues::print_code.to_bool() {
                    Print_1_usize(test.internal_op_deref_const_a21ff().base.base);
                }
                let actual = TestEnvironment::Run(env, test, state_in);
                TestEnvironment::CheckState(env, actual, expected);
            }
        }
    }
}

pub static CodeGeneratorTest_FuzzAssembleSwap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGeneratorTest_FuzzAssembleSwap_Test_test_info_() {
    *CodeGeneratorTest_FuzzAssembleSwap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_20f8);
        string::ctor_0(t_1.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FuzzAssembleSwap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1479,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1479,
            ),
            unique_ptr_20f8::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CodeGeneratorTest_FuzzAssembleSwap_Test>>(TestFactoryImpl::<
                        CodeGeneratorTest_FuzzAssembleSwap_Test,
                    >::internal_new_4457d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTest_FuzzAssembleSwap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test),
    pub delete: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test),
    pub SetUp: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test),
    pub TearDown: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test),
    pub TestBody: unsafe fn(*mut CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test),
    pub Setup:
        unsafe fn(*mut CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test_vtable {
        destroy: CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test::dtor,
        delete: |p0| unsafe {
            CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, TestEnvironment);
        TestEnvironment::ctor(
            env,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            kPreserveLayout,
        );
        let _env = rt::guard(env);
        let state_in = TestEnvironment::GenerateInitialState(env);
        let state_in_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            state_in.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let mut expected = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(TestEnvironment::main_isolate(env)) as *mut FactoryBase<Factory>,
                state_in_len,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        // Test small and potentially large ranges separately.
        {
            let mut t_1 = rt::room!([i32; 2]);
            *(&raw mut t_1 as *mut i32) = 0;
            *(&raw mut t_1 as *mut i32).add(1) = kExtraSpace;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
            for extra_space in rt::values(range_1.begin(), range_1.end()) {
                rt::local!(c, CodeGeneratorTester);
                CodeGeneratorTester::ctor(c, env, extra_space, 0);
                let _c = rt::guard(c);
                TaggedArrayBase_FixedArray_Object::CopyElements_Tagged_FixedArray(
                    TestEnvironment::main_isolate(env),
                    expected.internal_op_deref_const_6bcd5(),
                    0,
                    state_in.internal_op_deref_const_a21ff(),
                    0,
                    state_in_len,
                    kDefaultMode,
                );
                for _ in 0..1000i32 {
                    // Randomly alternate between swaps and moves.
                    if RandomNumberGenerator::NextInt_i32(TestEnvironment::rng(env), 2) == 0 {
                        let move_ = TestEnvironment::GenerateRandomMoves(env, 1, kSequentialMoves);
                        expected = TestEnvironment::SimulateSequentialMoves(env, move_, expected);
                        CodeGeneratorTester::CheckAssembleMove(
                            c,
                            MoveOperands::source(*ZoneVector::<*mut MoveOperands>::at(
                                move_ as *mut ZoneVector<*mut MoveOperands>,
                                0,
                            )),
                            MoveOperands::destination(*ZoneVector::<*mut MoveOperands>::at(
                                move_ as *mut ZoneVector<*mut MoveOperands>,
                                0,
                            )),
                        );
                    } else {
                        let swap = TestEnvironment::GenerateRandomSwaps(env, 1);
                        expected = TestEnvironment::SimulateSwaps(env, swap, expected);
                        CodeGeneratorTester::CheckAssembleSwap(
                            c,
                            MoveOperands::source(*ZoneVector::<*mut MoveOperands>::at(
                                swap as *mut ZoneVector<*mut MoveOperands>,
                                0,
                            )),
                            MoveOperands::destination(*ZoneVector::<*mut MoveOperands>::at(
                                swap as *mut ZoneVector<*mut MoveOperands>,
                                0,
                            )),
                        );
                    }
                }
                let test = CodeGeneratorTester::FinalizeForExecuting(c);
                if FlagValues::print_code.to_bool() {
                    Print_1_usize(test.internal_op_deref_const_a21ff().base.base);
                }
                let actual = TestEnvironment::Run(env, test, state_in);
                TestEnvironment::CheckState(env, actual, expected);
            }
        }
    }
}

pub static CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test_test_info_() {
    *CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_81e2_f81e2);
        string::ctor_0(t_1.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FuzzAssembleMoveAndSwap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1505,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1505,
            ),
            __Cr_unique_ptr_81e2_f81e2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test>>(
                    TestFactoryImpl::<CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test>::internal_new_10a15(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTest_FuzzAssembleMoveAndSwap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_AssembleTailCallGap_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_AssembleTailCallGap_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTest_AssembleTailCallGap_Test),
    pub delete: unsafe fn(*mut CodeGeneratorTest_AssembleTailCallGap_Test),
    pub SetUp: unsafe fn(*mut CodeGeneratorTest_AssembleTailCallGap_Test),
    pub TearDown: unsafe fn(*mut CodeGeneratorTest_AssembleTailCallGap_Test),
    pub TestBody: unsafe fn(*mut CodeGeneratorTest_AssembleTailCallGap_Test),
    pub Setup: unsafe fn(*mut CodeGeneratorTest_AssembleTailCallGap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGeneratorTest_AssembleTailCallGap_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTest_AssembleTailCallGap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTest_AssembleTailCallGap_Test_vtable {
        destroy: CodeGeneratorTest_AssembleTailCallGap_Test::dtor,
        delete: |p0| unsafe {
            CodeGeneratorTest_AssembleTailCallGap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGeneratorTest_AssembleTailCallGap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGeneratorTest_AssembleTailCallGap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const CodeGeneratorTest_AssembleTailCallGap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let conf: *const RegisterConfiguration = rt::known(*GetRegConfig.p())();
        rt::local!(env, TestEnvironment);
        TestEnvironment::ctor(
            env,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            kPreserveLayout,
        );
        let _env = rt::guard(env);
        // This test assumes at least 4 registers are allocatable.
        let _cmp = CmpLEImpl_i32_i32(4, RegisterConfiguration::num_allocatable_general_registers(conf));
        rt::check!(_cmp, V8_Fatal, c"4 <= conf->num_allocatable_general_registers()");
        let r0 = AllocatedOperand::new(
            LocationOperand::REGISTER,
            machine_representation::kTagged,
            RegisterConfiguration::GetAllocatableGeneralCode(conf, 0),
        );
        let r1 = AllocatedOperand::new(
            LocationOperand::REGISTER,
            machine_representation::kTagged,
            RegisterConfiguration::GetAllocatableGeneralCode(conf, 1),
        );
        let r2 = AllocatedOperand::new(
            LocationOperand::REGISTER,
            machine_representation::kTagged,
            RegisterConfiguration::GetAllocatableGeneralCode(conf, 2),
        );
        let r3 = AllocatedOperand::new(
            LocationOperand::REGISTER,
            machine_representation::kTagged,
            RegisterConfiguration::GetAllocatableGeneralCode(conf, 3),
        );
        let slot_minus_4 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kTagged, -4);
        let slot_minus_3 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kTagged, -3);
        let slot_minus_2 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kTagged, -2);
        let slot_minus_1 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kTagged, -1);
        // Avoid slot 0 for architectures which use it store the return address.
        let slot_0 = AllocatedOperand::new(
            LocationOperand::STACK_SLOT,
            machine_representation::kTagged,
            CodeGeneratorTest_AssembleTailCallGap_Test_TestBody_first_slot,
        );
        let slot_1 = AllocatedOperand::new(
            LocationOperand::STACK_SLOT,
            machine_representation::kTagged,
            kReturnAddressStackSlotCount + 1,
        );
        let slot_2 = AllocatedOperand::new(
            LocationOperand::STACK_SLOT,
            machine_representation::kTagged,
            kReturnAddressStackSlotCount + 2,
        );
        let slot_3 = AllocatedOperand::new(
            LocationOperand::STACK_SLOT,
            machine_representation::kTagged,
            kReturnAddressStackSlotCount + 3,
        );
        // These tests all generate series of moves that the code generator should
        // detect as adjacent pushes. Depending on the architecture, we make sure
        // these moves get eliminated.
        // Also, disassembling with `--print-code` is useful when debugging.

        {
            // Generate a series of register pushes only.
            rt::local!(c, CodeGeneratorTester);
            CodeGeneratorTester::ctor(c, env, 0, 0);
            let _c = rt::guard(c);
            let instr = CodeGeneratorTester::CreateTailCall(c, kReturnAddressStackSlotCount + 4);
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(
                    instr,
                    Instruction::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const r3.base.base,
                &raw const slot_0.base.base,
            );
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(
                    instr,
                    Instruction::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const r2.base.base,
                &raw const slot_1.base.base,
            );
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(
                    instr,
                    Instruction::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const r1.base.base,
                &raw const slot_2.base.base,
            );
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(
                    instr,
                    Instruction::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const r0.base.base,
                &raw const slot_3.base.base,
            );
            CodeGeneratorTester::CheckAssembleTailCallGaps(
                c,
                instr,
                kReturnAddressStackSlotCount + 4,
                CodeGeneratorTester::kRegisterPush,
            );
            let code = DirectHandle::<Code>::internal_new_T_674_f08ef(CodeGeneratorTester::Finalize(c));
            if FlagValues::print_code.to_bool() {
                Print_1_usize(code.internal_op_deref_const_6bcd5().base.base);
            }
        }
        {
            // Generate a series of stack pushes only.
            rt::local!(c, CodeGeneratorTester);
            CodeGeneratorTester::ctor(c, env, 0, 0);
            let _c_2 = rt::guard(c);
            let instr = CodeGeneratorTester::CreateTailCall(c, kReturnAddressStackSlotCount + 4);
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(
                    instr,
                    Instruction::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const slot_minus_4.base.base,
                &raw const slot_0.base.base,
            );
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(
                    instr,
                    Instruction::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const slot_minus_3.base.base,
                &raw const slot_1.base.base,
            );
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(
                    instr,
                    Instruction::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const slot_minus_2.base.base,
                &raw const slot_2.base.base,
            );
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(
                    instr,
                    Instruction::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const slot_minus_1.base.base,
                &raw const slot_3.base.base,
            );
            CodeGeneratorTester::CheckAssembleTailCallGaps(
                c,
                instr,
                kReturnAddressStackSlotCount + 4,
                CodeGeneratorTester::kStackSlotPush,
            );
            let code = DirectHandle::<Code>::internal_new_T_674_f08ef(CodeGeneratorTester::Finalize(c));
            if FlagValues::print_code.to_bool() {
                Print_1_usize(code.internal_op_deref_const_6bcd5().base.base);
            }
        }
        {
            // Generate a mix of stack and register pushes.
            rt::local!(c, CodeGeneratorTester);
            CodeGeneratorTester::ctor(c, env, 0, 0);
            let _c_3 = rt::guard(c);
            let instr = CodeGeneratorTester::CreateTailCall(c, kReturnAddressStackSlotCount + 4);
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(
                    instr,
                    Instruction::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const slot_minus_2.base.base,
                &raw const slot_0.base.base,
            );
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(
                    instr,
                    Instruction::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const r1.base.base,
                &raw const slot_1.base.base,
            );
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(
                    instr,
                    Instruction::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const slot_minus_1.base.base,
                &raw const slot_2.base.base,
            );
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(
                    instr,
                    Instruction::FIRST_GAP_POSITION,
                    TestEnvironment::main_zone(env),
                ),
                &raw const r0.base.base,
                &raw const slot_3.base.base,
            );
            CodeGeneratorTester::CheckAssembleTailCallGaps(
                c,
                instr,
                kReturnAddressStackSlotCount + 4,
                CodeGeneratorTester::kScalarPush,
            );
            let code = DirectHandle::<Code>::internal_new_T_674_f08ef(CodeGeneratorTester::Finalize(c));
            if FlagValues::print_code.to_bool() {
                Print_1_usize(code.internal_op_deref_const_6bcd5().base.base);
            }
        }
    }
}

pub static CodeGeneratorTest_AssembleTailCallGap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGeneratorTest_AssembleTailCallGap_Test_test_info_() {
    *CodeGeneratorTest_AssembleTailCallGap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7a11);
        string::ctor_0(t_1.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssembleTailCallGap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1545,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1545,
            ),
            unique_ptr_7a11::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGeneratorTest_AssembleTailCallGap_Test>>(
                    TestFactoryImpl::<CodeGeneratorTest_AssembleTailCallGap_Test>::internal_new_10df4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTest_AssembleTailCallGap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

/// Avoid slot 0 for architectures which use it store the return address.
pub const CodeGeneratorTest_AssembleTailCallGap_Test_TestBody_first_slot: i32 = kReturnAddressStackSlotCount;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_PopTempStackSlots_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_PopTempStackSlots_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTest_PopTempStackSlots_Test),
    pub delete: unsafe fn(*mut CodeGeneratorTest_PopTempStackSlots_Test),
    pub SetUp: unsafe fn(*mut CodeGeneratorTest_PopTempStackSlots_Test),
    pub TearDown: unsafe fn(*mut CodeGeneratorTest_PopTempStackSlots_Test),
    pub TestBody: unsafe fn(*mut CodeGeneratorTest_PopTempStackSlots_Test),
    pub Setup: unsafe fn(*mut CodeGeneratorTest_PopTempStackSlots_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGeneratorTest_PopTempStackSlots_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTest_PopTempStackSlots_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTest_PopTempStackSlots_Test_vtable {
        destroy: CodeGeneratorTest_PopTempStackSlots_Test::dtor,
        delete: |p0| unsafe {
            CodeGeneratorTest_PopTempStackSlots_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGeneratorTest_PopTempStackSlots_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGeneratorTest_PopTempStackSlots_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const CodeGeneratorTest_PopTempStackSlots_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if kSystemPointerSize == 8 && !TestSimd128Moves() {
            return;
        }
        let kTwoSlotRep: MachineRepresentation =
            if kSystemPointerSize == 8 { machine_representation::kSimd128 } else { machine_representation::kFloat64 };
        rt::local!(env, TestEnvironment);
        TestEnvironment::ctor(
            env,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            kPreserveLayout,
        );
        let _env = rt::guard(env);
        let state_in = TestEnvironment::GenerateInitialState(env);
        // Test both a small number of temporary stack slots and a larger count whose
        // byte size exceeds 4095 and is not a multiple of 4096.
        {
            let mut t_1 = rt::room!([i32; 2]);
            *(&raw mut t_1 as *mut i32) = 4;
            *(&raw mut t_1 as *mut i32).add(1) = 260;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
            for num_cycles in rt::values(range_1.begin(), range_1.end()) {
                let scratch_slots = num_cycles.wrapping_mul(4);
                rt::local!(c, CodeGeneratorTester);
                CodeGeneratorTester::ctor(c, env, 0, scratch_slots);
                let _c = rt::guard(c);
                let moves = Zone::internal_New_T_102_41a51::<ParallelMove>(
                    WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                    ParallelMove::new(WithZoneMixin::<TestWithNativeContext>::zone(
                        this as *mut WithZoneMixin<TestWithNativeContext>,
                    )),
                );
                for i in 0..num_cycles {
                    let base = CodeGeneratorTester::first_scratch_spill_slot(c).wrapping_add(i.wrapping_mul(4));
                    let pair_lo = AllocatedOperand::new(LocationOperand::STACK_SLOT, kTwoSlotRep, base.wrapping_add(1));
                    let pair_hi = AllocatedOperand::new(LocationOperand::STACK_SLOT, kTwoSlotRep, base.wrapping_add(3));
                    let slot_0 =
                        AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kTagged, base);
                    let slot_1 = AllocatedOperand::new(
                        LocationOperand::STACK_SLOT,
                        machine_representation::kTagged,
                        base.wrapping_add(1),
                    );
                    let slot_2 = AllocatedOperand::new(
                        LocationOperand::STACK_SLOT,
                        machine_representation::kTagged,
                        base.wrapping_add(2),
                    );
                    let slot_3 = AllocatedOperand::new(
                        LocationOperand::STACK_SLOT,
                        machine_representation::kTagged,
                        base.wrapping_add(3),
                    );
                    ParallelMove::AddMove(moves, &raw const pair_lo.base.base, &raw const pair_hi.base.base);
                    ParallelMove::AddMove(moves, &raw const slot_2.base.base, &raw const slot_0.base.base);
                    ParallelMove::AddMove(moves, &raw const slot_3.base.base, &raw const slot_1.base.base);
                }
                CodeGeneratorTester::CheckAssembleMoves(c, moves);
                let test = CodeGeneratorTester::FinalizeForExecuting(c);
                if FlagValues::print_code.to_bool() {
                    Print_1_usize(test.internal_op_deref_const_a21ff().base.base);
                }
                let actual = TestEnvironment::Run(env, test, state_in);
                TestEnvironment::CheckState(
                    env,
                    actual,
                    DirectHandle::<FixedArray>::internal_new_T_674_f08ef(state_in),
                );
            }
        }
    }
}

pub static CodeGeneratorTest_PopTempStackSlots_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGeneratorTest_PopTempStackSlots_Test_test_info_() {
    *CodeGeneratorTest_PopTempStackSlots_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ca6b_cca6b);
        string::ctor_0(t_1.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PopTempStackSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1681,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1681,
            ),
            __Cr_unique_ptr_ca6b_cca6b::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CodeGeneratorTest_PopTempStackSlots_Test>>(TestFactoryImpl::<
                        CodeGeneratorTest_PopTempStackSlots_Test,
                    >::internal_new_14db5(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTest_PopTempStackSlots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_TurboFanFrameSlotAlignment_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_TurboFanFrameSlotAlignment_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTest_TurboFanFrameSlotAlignment_Test),
    pub delete: unsafe fn(*mut CodeGeneratorTest_TurboFanFrameSlotAlignment_Test),
    pub SetUp: unsafe fn(*mut CodeGeneratorTest_TurboFanFrameSlotAlignment_Test),
    pub TearDown: unsafe fn(*mut CodeGeneratorTest_TurboFanFrameSlotAlignment_Test),
    pub TestBody: unsafe fn(*mut CodeGeneratorTest_TurboFanFrameSlotAlignment_Test),
    pub Setup:
        unsafe fn(*mut CodeGeneratorTest_TurboFanFrameSlotAlignment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGeneratorTest_TurboFanFrameSlotAlignment_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTest_TurboFanFrameSlotAlignment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTest_TurboFanFrameSlotAlignment_Test_vtable {
        destroy: CodeGeneratorTest_TurboFanFrameSlotAlignment_Test::dtor,
        delete: |p0| unsafe {
            CodeGeneratorTest_TurboFanFrameSlotAlignment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGeneratorTest_TurboFanFrameSlotAlignment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGeneratorTest_TurboFanFrameSlotAlignment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const CodeGeneratorTest_TurboFanFrameSlotAlignment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, TestEnvironment);
        TestEnvironment::ctor(
            env,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            kPreserveLayout,
        );
        let _env = rt::guard(env);
        let isolate = TestEnvironment::main_isolate(env);
        let mut linkage = Linkage::new(TestEnvironment::test_descriptor(env));
        // Test both odd fixed headers (JSFunction = 5 slots, Stub = 3 slots)
        // and even fixed headers (CFunction = 2 slots, Wasm = 4 slots).
        {
            let mut t_1 = rt::room!([i32; 4]);
            *(&raw mut t_1 as *mut i32) = 2;
            *(&raw mut t_1 as *mut i32).add(1) = 3;
            *(&raw mut t_1 as *mut i32).add(2) = 4;
            *(&raw mut t_1 as *mut i32).add(3) = 5;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 4 };
            for fixed_slots in rt::values(range_1.begin(), range_1.end()) {
                {
                    rt::local!(t_2, [i32; 5]);
                    *(t_2 as *mut i32) = 0;
                    *(t_2 as *mut i32).add(1) = 1;
                    *(t_2 as *mut i32).add(2) = 2;
                    *(t_2 as *mut i32).add(3) = 3;
                    *(t_2 as *mut i32).add(4) = 4;
                    let range_2 = initializer_list::<i32> { __begin_: t_2 as *const i32, __size_: 5 };
                    for spill_slots in rt::values(range_2.begin(), range_2.end()) {
                        {
                            let mut t_3 = rt::room!([i32; 4]);
                            *(&raw mut t_3 as *mut i32) = 0;
                            *(&raw mut t_3 as *mut i32).add(1) = 1;
                            *(&raw mut t_3 as *mut i32).add(2) = 2;
                            *(&raw mut t_3 as *mut i32).add(3) = 3;
                            let range_3 = initializer_list::<i32> { __begin_: &raw mut t_3 as *const i32, __size_: 4 };
                            for return_slots in rt::values(range_3.begin(), range_3.end()) {
                                rt::local!(local_zone, Zone);
                                Zone::ctor(local_zone, Isolate::allocator(isolate), c"TestBody".as_ptr());
                                let _local_zone = rt::guard(local_zone);
                                rt::local!(frame, Frame);
                                Frame::ctor(frame, fixed_slots, local_zone);
                                for _ in 0..spill_slots {
                                    Frame::AllocateSpillSlot(frame, kSystemPointerSize, 0, false);
                                }
                                Frame::EnsureReturnSlots(frame, return_slots);
                                rt::local!(info, OptimizedCompilationInfo);
                                OptimizedCompilationInfo::ctor(
                                    info,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"test".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    local_zone,
                                    code_kind::FOR_TESTING,
                                    builtin::NoBuiltinId,
                                );
                                let _info = rt::guard(info);
                                rt::local!(codegen, CodeGenerator);
                                CodeGenerator::ctor(
                                    codegen,
                                    local_zone,
                                    frame,
                                    &raw mut linkage,
                                    TestEnvironment::instructions(env),
                                    info,
                                    isolate,
                                    __Cr_optional_15d95::<OsrHelper>::__Cr_new_0c043(),
                                    kNoSourcePosition,
                                    std::ptr::null_mut::<JumpOptimizationInfo>(),
                                    &AssemblerOptions::Default_(isolate),
                                    builtin::NoBuiltinId,
                                    0,
                                    0,
                                    std::ptr::null::<i8>(),
                                );
                                let _codegen = rt::guard(codegen);
                                // FinishFrame() has now run via CodeGenerator's constructor.
                                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                                    fixed_slots.wrapping_add(spill_slots).wrapping_add(return_slots),
                                    Frame::GetTotalFrameSlotCount(frame),
                                );
                                rt::check!(
                                    _cmp,
                                    V8_Fatal,
                                    c"fixed_slots + spill_slots + return_slots == frame.GetTotalFrameSlotCount()"
                                );
                                let _cmp = base_CmpEQImpl_T_T_424_52daf(return_slots, Frame::GetReturnSlotCount(frame));
                                rt::check!(_cmp, V8_Fatal, c"return_slots == frame.GetReturnSlotCount()");
                                CodeGeneratorTester::AssembleConstructFrameForTest(codegen);
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static CodeGeneratorTest_TurboFanFrameSlotAlignment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGeneratorTest_TurboFanFrameSlotAlignment_Test_test_info_() {
    *CodeGeneratorTest_TurboFanFrameSlotAlignment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_860d);
        string::ctor_0(t_1.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TurboFanFrameSlotAlignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1730,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1730,
            ),
            unique_ptr_860d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGeneratorTest_TurboFanFrameSlotAlignment_Test>>(
                    TestFactoryImpl::<CodeGeneratorTest_TurboFanFrameSlotAlignment_Test>::internal_new_fb436(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTest_TurboFanFrameSlotAlignment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveCycleMixedRep_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveCycleMixedRep_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTest_GapMoveCycleMixedRep_Test),
    pub delete: unsafe fn(*mut CodeGeneratorTest_GapMoveCycleMixedRep_Test),
    pub SetUp: unsafe fn(*mut CodeGeneratorTest_GapMoveCycleMixedRep_Test),
    pub TearDown: unsafe fn(*mut CodeGeneratorTest_GapMoveCycleMixedRep_Test),
    pub TestBody: unsafe fn(*mut CodeGeneratorTest_GapMoveCycleMixedRep_Test),
    pub Setup: unsafe fn(*mut CodeGeneratorTest_GapMoveCycleMixedRep_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGeneratorTest_GapMoveCycleMixedRep_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTest_GapMoveCycleMixedRep_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTest_GapMoveCycleMixedRep_Test_vtable {
        destroy: CodeGeneratorTest_GapMoveCycleMixedRep_Test::dtor,
        delete: |p0| unsafe {
            CodeGeneratorTest_GapMoveCycleMixedRep_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGeneratorTest_GapMoveCycleMixedRep_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGeneratorTest_GapMoveCycleMixedRep_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const CodeGeneratorTest_GapMoveCycleMixedRep_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut RunCycleCheck = CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_1803 { this_: this };
        let RunCycleTest =
            CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_2015 { RunCycleCheck: &raw mut RunCycleCheck };
        {
            rt::local!(t_1, [CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind; 6]);
            *(t_1 as *mut CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind) =
                code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kRegDstWithStackTemp;
            *(t_1 as *mut CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind).add(1) =
                code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kStackDstWithStackTemp;
            *(t_1 as *mut CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind).add(2) =
                code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kStackDstWithScratchReg;
            *(t_1 as *mut CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind).add(3) =
                code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kMixedStackToStack;
            *(t_1 as *mut CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind).add(4) =
                code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kMixedStackToReg;
            *(t_1 as *mut CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind).add(5) =
                code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kMixedTwoMoveCycle;
            let range_1 = initializer_list::<i32> {
                __begin_: t_1 as *const CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind,
                __size_: 6,
            };
            for kind in rt::values(range_1.begin(), range_1.end()) {
                // Narrower source to wider destination (f32 -> s128, f64 -> s128).
                CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_2015::call(
                    &raw const RunCycleTest,
                    machine_representation::kFloat32,
                    machine_representation::kSimd128,
                    kind,
                );
                CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_2015::call(
                    &raw const RunCycleTest,
                    machine_representation::kFloat64,
                    machine_representation::kSimd128,
                    kind,
                );
                // Wider source to narrower destination (s128 -> f32, s128 -> f64).
                CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_2015::call(
                    &raw const RunCycleTest,
                    machine_representation::kSimd128,
                    machine_representation::kFloat32,
                    kind,
                );
                CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_2015::call(
                    &raw const RunCycleTest,
                    machine_representation::kSimd128,
                    machine_representation::kFloat64,
                    kind,
                );
                // Same representation baseline (s128 -> s128).
                CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_2015::call(
                    &raw const RunCycleTest,
                    machine_representation::kSimd128,
                    machine_representation::kSimd128,
                    kind,
                );
            }
        }
    }
}

pub static CodeGeneratorTest_GapMoveCycleMixedRep_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGeneratorTest_GapMoveCycleMixedRep_Test_test_info_() {
    *CodeGeneratorTest_GapMoveCycleMixedRep_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e7c);
        string::ctor_0(t_1.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GapMoveCycleMixedRep".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1774,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                1774,
            ),
            unique_ptr_6e7c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGeneratorTest_GapMoveCycleMixedRep_Test>>(
                    TestFactoryImpl::<CodeGeneratorTest_GapMoveCycleMixedRep_Test>::internal_new_ee7bc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTest_GapMoveCycleMixedRep_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

pub type CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind = i32;
pub mod code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind {
    pub const kRegDstWithStackTemp: i32 = 0;
    pub const kStackDstWithStackTemp: i32 = 1;
    pub const kStackDstWithScratchReg: i32 = 2;
    pub const kMixedStackToStack: i32 = 3;
    pub const kMixedStackToReg: i32 = 4;
    pub const kMixedTwoMoveCycle: i32 = 5;
}

pub const CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kCanary0: isize = 0x123456789ABCDEF0;

pub const CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kCanary1: isize = 0x23456789ABCDEF01;

pub const CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kCanary2: isize = 0x3456789ABCDEF012;

pub const CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kPayload: isize = 0x5555555555555555;

pub const CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kPayload2: isize = 0x6666666666666666;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_1803 {
    pub this_: *mut CodeGeneratorTest_GapMoveCycleMixedRep_Test,
}

impl CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_1803 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        src_rep: MachineRepresentation,
        dst_rep: MachineRepresentation,
        kind: CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind,
        check_slot_idx: i32,
    ) {
        let _handles =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(local_zone, Zone);
        Zone::ctor(local_zone, Isolate::allocator(isolate), c"operator()".as_ptr());
        let _local_zone = rt::guard(local_zone);
        let zone = local_zone;
        let mut sig_builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 0);
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut sig_builder, MachineType::IntPtr());
        let desc = Linkage::GetSimplifiedCDescriptor(
            zone,
            SignatureBuilder_MachineSignature_MachineType::Get(&raw const sig_builder),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        );
        let mut linkage = Linkage::new(desc);
        let mut blocks = ZoneVector::<*mut InstructionBlock>::new(zone);
        let block = Zone::New_InstructionBlock(
            zone,
            zone,
            RpoNumber::FromInt(0),
            RpoNumber::Invalid(),
            RpoNumber::Invalid(),
            RpoNumber::Invalid(),
            false,
            false,
        );
        InstructionBlock::mark_needs_frame(block);
        InstructionBlock::mark_must_construct_frame(block);
        ZoneVector::<*mut InstructionBlock>::internal_push_back_T_8c5cf(&raw mut blocks, &raw const block);
        rt::local!(sequence, InstructionSequence);
        InstructionSequence::ctor(sequence, isolate, zone, &raw mut blocks);
        let _sequence = rt::guard(sequence);
        rt::local!(frame, Frame);
        Frame::ctor(frame, CallDescriptor::CalculateFixedFrameSize(desc, code_kind::FOR_TESTING), zone);
        // Bracket s1 and s2 with canary slots. Multi-slot stores grow toward
        // smaller slot indices (higher addresses), so an over-wide store into
        // narrow s2_dst overwrites pad_slot1.
        let s2_bytes = kSystemPointerSize.max(ElementSizeInBytes(dst_rep));
        let pad_slot0 = Frame::AllocateSpillSlot(frame, kSystemPointerSize, 0, false);
        let s1_index = Frame::AllocateSpillSlot(frame, kSimd128Size, 0, false);
        let pad_slot1 = Frame::AllocateSpillSlot(frame, kSystemPointerSize, 0, false);
        let s2_index = Frame::AllocateSpillSlot(frame, s2_bytes, 0, false);
        let pad_slot2 = Frame::AllocateSpillSlot(frame, kSystemPointerSize, 0, false);
        let s1_slots = kSimd128Size / kSystemPointerSize;
        let s2_slots = s2_bytes / kSystemPointerSize;
        let s1_hi_slot = s1_index.wrapping_sub(s1_slots).wrapping_add(1);
        let config = RegisterConfiguration::Default_();
        let allocated_regs = Zone::New_BitVector(zone, RegisterConfiguration::num_general_registers(config), zone);
        let range_1 = CallDescriptor::CalleeSavedRegisters(desc);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<Register>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<Register>::internal_op_deref_024c1(&raw mut begin_1);
            if RegisterConfiguration::IsAllocatableGeneralCode(config, reg.base.code() as i32) {
                BitVector::Add(allocated_regs, reg.base.code() as i32);
                break;
            }
            RegListBase_Iterator_::<Register>::internal_op_inc_39d95(&raw mut begin_1);
        }
        Frame::SetAllocatedRegisters(frame, allocated_regs);
        let allocated_double_regs =
            Zone::New_BitVector(zone, RegisterConfiguration::num_double_registers(config), zone);
        BitVector::Add(allocated_double_regs, RegisterConfiguration::GetAllocatableDoubleCode(config, 0));
        BitVector::Add(allocated_double_regs, RegisterConfiguration::GetAllocatableDoubleCode(config, 1));
        Frame::SetAllocatedDoubleRegisters(frame, allocated_double_regs);
        InstructionSequence::StartBlock(sequence, RpoNumber::FromInt(0));
        let AddPtrConstant = CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_call_Lambda { sequence };
        let canary0_op = CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_call_Lambda::call(
            &raw const AddPtrConstant,
            CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kCanary0,
        );
        let canary1_op = CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_call_Lambda::call(
            &raw const AddPtrConstant,
            CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kCanary1,
        );
        let canary2_op = CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_call_Lambda::call(
            &raw const AddPtrConstant,
            CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kCanary2,
        );
        let payload_op = CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_call_Lambda::call(
            &raw const AddPtrConstant,
            CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kPayload,
        );
        let payload2_op = CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_call_Lambda::call(
            &raw const AddPtrConstant,
            CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kPayload2,
        );
        let zero_fp_vreg = InstructionSequence::NextVirtualRegister(sequence);
        InstructionSequence::AddConstant(sequence, zero_fp_vreg, Constant::new_f64(0.0));
        let fp0_s128 = AllocatedOperand::new(
            LocationOperand::REGISTER,
            machine_representation::kSimd128,
            RegisterConfiguration::GetAllocatableDoubleCode(config, 0),
        );
        let fp0_src = AllocatedOperand::new(
            LocationOperand::REGISTER,
            src_rep,
            RegisterConfiguration::GetAllocatableDoubleCode(config, 0),
        );
        let fp1_f64 = AllocatedOperand::new(
            LocationOperand::REGISTER,
            machine_representation::kFloat64,
            RegisterConfiguration::GetAllocatableDoubleCode(config, 1),
        );
        let fp1_s128 = AllocatedOperand::new(
            LocationOperand::REGISTER,
            machine_representation::kSimd128,
            RegisterConfiguration::GetAllocatableDoubleCode(config, 1),
        );
        let fp1_dst = AllocatedOperand::new(
            LocationOperand::REGISTER,
            dst_rep,
            RegisterConfiguration::GetAllocatableDoubleCode(config, 1),
        );
        let s1_op = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kSimd128, s1_index);
        let s2_dst = AllocatedOperand::new(LocationOperand::STACK_SLOT, dst_rep, s2_index);
        let init_nop = Instruction::New(zone, kArchNop);
        let init_moves = Instruction::GetOrCreateParallelMove(init_nop, Instruction::START, zone);
        ParallelMove::AddMove(
            init_moves,
            &raw const canary0_op.base,
            &AllocatedOperand::new(LocationOperand::STACK_SLOT, MachineType::PointerRepresentation(), pad_slot0)
                .base
                .base,
        );
        ParallelMove::AddMove(
            init_moves,
            &raw const canary1_op.base,
            &AllocatedOperand::new(LocationOperand::STACK_SLOT, MachineType::PointerRepresentation(), pad_slot1)
                .base
                .base,
        );
        ParallelMove::AddMove(
            init_moves,
            &raw const canary2_op.base,
            &AllocatedOperand::new(LocationOperand::STACK_SLOT, MachineType::PointerRepresentation(), pad_slot2)
                .base
                .base,
        );
        for i in 0..s1_slots {
            ParallelMove::AddMove(
                init_moves,
                &raw const payload_op.base,
                &AllocatedOperand::new(
                    LocationOperand::STACK_SLOT,
                    MachineType::PointerRepresentation(),
                    s1_index.wrapping_sub(i),
                )
                .base
                .base,
            );
        }
        for i in 0..s2_slots {
            ParallelMove::AddMove(
                init_moves,
                &raw const payload2_op.base,
                &AllocatedOperand::new(
                    LocationOperand::STACK_SLOT,
                    MachineType::PointerRepresentation(),
                    s2_index.wrapping_sub(i),
                )
                .base
                .base,
            );
        }
        ParallelMove::AddMove(init_moves, &ConstantOperand::new(zero_fp_vreg).base, &raw const fp1_f64.base.base);
        let init_fp0 = Instruction::GetOrCreateParallelMove(init_nop, Instruction::END, zone);
        ParallelMove::AddMove(init_fp0, &raw const s1_op.base.base, &raw const fp0_s128.base.base);
        InstructionSequence::AddInstruction(sequence, init_nop);
        let cycle_nop = Instruction::New(zone, kArchNop);
        let cycle_moves = Instruction::GetOrCreateParallelMove(cycle_nop, Instruction::START, zone);
        match kind {
            code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kRegDstWithStackTemp => {
                ParallelMove::AddMove(cycle_moves, &raw const s1_op.base.base, &raw const fp0_s128.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const s2_dst.base.base, &raw const s1_op.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const fp1_s128.base.base, &raw const s2_dst.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const fp0_src.base.base, &raw const fp1_dst.base.base);
            }
            code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kStackDstWithStackTemp => {
                ParallelMove::AddMove(cycle_moves, &raw const s1_op.base.base, &raw const fp0_s128.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const s2_dst.base.base, &raw const s1_op.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const fp0_src.base.base, &raw const s2_dst.base.base);
            }
            code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kStackDstWithScratchReg => {
                ParallelMove::AddMove(cycle_moves, &raw const fp1_s128.base.base, &raw const fp0_s128.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const s2_dst.base.base, &raw const fp1_s128.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const fp0_src.base.base, &raw const s2_dst.base.base);
            }
            code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kMixedStackToStack => {
                ParallelMove::AddMove(cycle_moves, &raw const s2_dst.base.base, &raw const fp0_s128.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const s1_op.base.base, &raw const s2_dst.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const fp0_src.base.base, &raw const s1_op.base.base);
            }
            code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kMixedStackToReg => {
                ParallelMove::AddMove(cycle_moves, &raw const s1_op.base.base, &raw const fp1_dst.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const fp0_src.base.base, &raw const s1_op.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const fp1_s128.base.base, &raw const fp0_s128.base.base);
            }
            code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kMixedTwoMoveCycle => {
                ParallelMove::AddMove(cycle_moves, &raw const s2_dst.base.base, &raw const fp0_src.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const fp0_src.base.base, &raw const s2_dst.base.base);
            }
            _ => {}
        }
        if check_slot_idx == 3 {
            let spill_fp1 = Instruction::GetOrCreateParallelMove(cycle_nop, Instruction::END, zone);
            ParallelMove::AddMove(spill_fp1, &raw const fp1_s128.base.base, &raw const s1_op.base.base);
        }
        InstructionSequence::AddInstruction(sequence, cycle_nop);
        let checks: [pair<i32, isize>; 4] = [
            pair::<i32, isize>::__Cr_new_T_T_155_a811d(
                pad_slot0,
                CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kCanary0,
            ),
            pair::<i32, isize>::__Cr_new_T_T_155_a811d(
                pad_slot1,
                CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kCanary1,
            ),
            pair::<i32, isize>::__Cr_new_T_T_155_a811d(
                pad_slot2,
                CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kCanary2,
            ),
            pair::<i32, isize>::__Cr_new_T_T_141_d5787(
                s1_hi_slot,
                CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_kPayload,
            ),
        ];
        let parts = *(&raw const checks as *const pair<i32, isize>).offset(check_slot_idx as isize);
        let slot_to_read = __Cr_get_T_616_81f49::<i32, isize>(&raw const parts);
        let expected_val = __Cr_get_T_616_631ff::<i32, isize>(&raw const parts);
        let mut ret_inputs: [InstructionOperand; 2] = [
            ImmediateOperand::new(ImmediateOperand::INLINE_INT32, 0).base,
            AllocatedOperand::new(
                LocationOperand::REGISTER,
                MachineType::PointerRepresentation(),
                kReturnRegister0.base.code() as i32,
            )
            .base
            .base,
        ];
        let ret_instr = Instruction::New_usize(
            zone,
            kArchRet,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            rt::len(&raw const ret_inputs),
            &raw mut ret_inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        let pre_ret = Instruction::GetOrCreateParallelMove(ret_instr, Instruction::START, zone);
        ParallelMove::AddMove(
            pre_ret,
            &AllocatedOperand::new(LocationOperand::STACK_SLOT, MachineType::PointerRepresentation(), *slot_to_read)
                .base
                .base,
            &AllocatedOperand::new(
                LocationOperand::REGISTER,
                MachineType::PointerRepresentation(),
                kReturnRegister0.base.code() as i32,
            )
            .base
            .base,
        );
        InstructionSequence::AddInstruction(sequence, ret_instr);
        InstructionSequence::EndBlock(sequence, RpoNumber::FromInt(0));
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::ctor(
            info,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"gap_cycle_mixed_rep".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            zone,
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        let _info = rt::guard(info);
        rt::local!(codegen, CodeGenerator);
        CodeGenerator::ctor(
            codegen,
            zone,
            frame,
            &raw mut linkage,
            sequence,
            info,
            isolate,
            __Cr_optional_15d95::<OsrHelper>::__Cr_new_0c043(),
            kNoSourcePosition,
            std::ptr::null_mut::<JumpOptimizationInfo>(),
            &AssemblerOptions::Default_(isolate),
            builtin::NoBuiltinId,
            0,
            0,
            std::ptr::null::<i8>(),
        );
        let _codegen = rt::guard(codegen);
        CodeGenerator::AssembleCode(codegen);
        let code =
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeGenerator::FinalizeCode(codegen).ToHandleChecked());
        let mut fn_ = internal_GeneratedCode_f6563::<isize, unsafe fn() -> isize>::internal_FromCode_Isolate_ptr_Tagged_Code_6681f(isolate, code.internal_op_deref_const_6bcd5());
        let _cmp = CmpEQImpl_isize_isize(
            *expected_val,
            internal_GeneratedCode_f6563::<isize, unsafe fn() -> isize>::internal_Call_d48a2(&raw mut fn_),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_val == fn.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_call_Lambda {
    pub sequence: *mut InstructionSequence,
}

impl CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, val: isize) -> ConstantOperand {
        let vreg = InstructionSequence::NextVirtualRegister((*this).sequence);
        InstructionSequence::AddConstant((*this).sequence, vreg, Constant::new_isize(val));
        ConstantOperand::new(vreg)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_2015 {
    pub RunCycleCheck: *mut CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_1803,
}

impl CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_2015 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        src_rep: MachineRepresentation,
        dst_rep: MachineRepresentation,
        kind: CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind,
    ) {
        let check_fp1_upper = kind
            == code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kMixedStackToReg
            || (kind == code_generator_test_gap_move_cycle_mixed_rep_test_test_body_cycle_kind::kRegDstWithStackTemp
                && src_rep == machine_representation::kSimd128);
        let num_checks: i32 = if check_fp1_upper { 4 } else { 3 };
        for i in 0..num_checks {
            CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_Lambda_1803::call(
                (*this).RunCycleCheck,
                src_rep,
                dst_rep,
                kind,
                i,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveCycleMixedGpRep_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTest_GapMoveCycleMixedGpRep_Test),
    pub delete: unsafe fn(*mut CodeGeneratorTest_GapMoveCycleMixedGpRep_Test),
    pub SetUp: unsafe fn(*mut CodeGeneratorTest_GapMoveCycleMixedGpRep_Test),
    pub TearDown: unsafe fn(*mut CodeGeneratorTest_GapMoveCycleMixedGpRep_Test),
    pub TestBody: unsafe fn(*mut CodeGeneratorTest_GapMoveCycleMixedGpRep_Test),
    pub Setup: unsafe fn(*mut CodeGeneratorTest_GapMoveCycleMixedGpRep_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_vtable {
        destroy: CodeGeneratorTest_GapMoveCycleMixedGpRep_Test::dtor,
        delete: |p0| unsafe {
            CodeGeneratorTest_GapMoveCycleMixedGpRep_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGeneratorTest_GapMoveCycleMixedGpRep_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGeneratorTest_GapMoveCycleMixedGpRep_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let RunCycleCheck = CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda { this_: this };
        // Bit 31 set with zero upper 32 bits, to catch accidental sign-extension of
        // zero-extended 32-bit values moved into 64-bit destinations.
        {
            let mut t_1 = rt::room!([CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_CycleKind; 3]);
            *(&raw mut t_1 as *mut CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_CycleKind) =
                code_generator_test_gap_move_cycle_mixed_gp_rep_test_test_body_cycle_kind::kRegToRegWithScratchReg;
            *(&raw mut t_1 as *mut CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_CycleKind).add(1) =
                code_generator_test_gap_move_cycle_mixed_gp_rep_test_test_body_cycle_kind::kRegToRegWithStackTemp;
            *(&raw mut t_1 as *mut CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_CycleKind).add(2) =
                code_generator_test_gap_move_cycle_mixed_gp_rep_test_test_body_cycle_kind::kStackToRegWithScratchReg;
            let range_1 = initializer_list::<i32> {
                __begin_: &raw mut t_1 as *const CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_CycleKind,
                __size_: 3,
            };
            for kind in rt::values(range_1.begin(), range_1.end()) {
                // 64-bit source to 32-bit destination must preserve upper 32 bits.
                CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda::call(
                    &raw const RunCycleCheck,
                    machine_representation::kWord64,
                    machine_representation::kWord32,
                    kind,
                    CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_kFull64Payload,
                );
                CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda::call(
                    &raw const RunCycleCheck,
                    machine_representation::kSandboxedPointer,
                    machine_representation::kWord32,
                    kind,
                    CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_kFull64Payload,
                );
                CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda::call(
                    &raw const RunCycleCheck,
                    machine_representation::kTagged,
                    machine_representation::kWord32,
                    kind,
                    CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_kFull64Payload,
                );
                CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda::call(
                    &raw const RunCycleCheck,
                    machine_representation::kTaggedSigned,
                    machine_representation::kWord32,
                    kind,
                    CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_kFull64Payload,
                );
                CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda::call(
                    &raw const RunCycleCheck,
                    machine_representation::kWord64,
                    machine_representation::kCompressed,
                    kind,
                    CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_kFull64Payload,
                );
                CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda::call(
                    &raw const RunCycleCheck,
                    machine_representation::kTagged,
                    machine_representation::kCompressed,
                    kind,
                    CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_kFull64Payload,
                );
                // 32-bit source holding a zero-extended 64-bit value to 64-bit destination.
                CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda::call(
                    &raw const RunCycleCheck,
                    machine_representation::kWord32,
                    machine_representation::kWord64,
                    kind,
                    CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_kZeroExtended32Payload,
                );
                CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda::call(
                    &raw const RunCycleCheck,
                    machine_representation::kWord32,
                    machine_representation::kTagged,
                    kind,
                    CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_kZeroExtended32Payload,
                );
            }
        }
    }
}

pub static CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_test_info_() {
    *CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4d13_fbba2d38184c4d13);
        string::ctor_0(t_1.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GapMoveCycleMixedGpRep".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2048,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2048,
            ),
            __Cr_unique_ptr_4d13_fbba2d38184c4d13::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGeneratorTest_GapMoveCycleMixedGpRep_Test>>(
                    TestFactoryImpl::<CodeGeneratorTest_GapMoveCycleMixedGpRep_Test>::internal_new_24754(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTest_GapMoveCycleMixedGpRep_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

pub type CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_CycleKind = i32;
pub mod code_generator_test_gap_move_cycle_mixed_gp_rep_test_test_body_cycle_kind {
    pub const kRegToRegWithScratchReg: i32 = 0;
    pub const kRegToRegWithStackTemp: i32 = 1;
    pub const kStackToRegWithScratchReg: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda {
    pub this_: *mut CodeGeneratorTest_GapMoveCycleMixedGpRep_Test,
}

impl CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        src_rep: MachineRepresentation,
        dst_rep: MachineRepresentation,
        kind: CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_CycleKind,
        payload: usize,
    ) {
        let _handles =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(local_zone, Zone);
        Zone::ctor(local_zone, Isolate::allocator(isolate), c"operator()".as_ptr());
        let _local_zone = rt::guard(local_zone);
        let zone = local_zone;
        let mut sig_builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 0);
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut sig_builder, MachineType::Uint64());
        let desc = Linkage::GetSimplifiedCDescriptor(
            zone,
            SignatureBuilder_MachineSignature_MachineType::Get(&raw const sig_builder),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        );
        let mut linkage = Linkage::new(desc);
        let mut blocks = ZoneVector::<*mut InstructionBlock>::new(zone);
        let block = Zone::New_InstructionBlock(
            zone,
            zone,
            RpoNumber::FromInt(0),
            RpoNumber::Invalid(),
            RpoNumber::Invalid(),
            RpoNumber::Invalid(),
            false,
            false,
        );
        InstructionBlock::mark_needs_frame(block);
        InstructionBlock::mark_must_construct_frame(block);
        ZoneVector::<*mut InstructionBlock>::internal_push_back_T_8c5cf(&raw mut blocks, &raw const block);
        rt::local!(sequence, InstructionSequence);
        InstructionSequence::ctor(sequence, isolate, zone, &raw mut blocks);
        let _sequence = rt::guard(sequence);
        rt::local!(frame, Frame);
        Frame::ctor(frame, CallDescriptor::CalculateFixedFrameSize(desc, code_kind::FOR_TESTING), zone);
        let s0_index = Frame::AllocateSpillSlot(frame, kSystemPointerSize, 0, false);
        let s1_index = Frame::AllocateSpillSlot(frame, kSystemPointerSize, 0, false);
        let config = RegisterConfiguration::Default_();
        let mut r0_code: i32 = -1;
        let mut r1_code: i32 = -1;
        for i in 0..RegisterConfiguration::num_allocatable_general_registers(config) {
            let code = RegisterConfiguration::GetAllocatableGeneralCode(config, i);
            if code == kReturnRegister0.base.code() as i32 {
                continue;
            }
            if r0_code == -1 {
                r0_code = code;
            } else {
                r1_code = code;
                break;
            }
        }
        let _cmp = CmpNEImpl_i32_i32(r0_code, -1);
        rt::check!(_cmp, V8_Fatal, c"r0_code != -1");
        let _cmp = CmpNEImpl_i32_i32(r1_code, -1);
        rt::check!(_cmp, V8_Fatal, c"r1_code != -1");
        let allocated_regs = Zone::New_BitVector(zone, RegisterConfiguration::num_general_registers(config), zone);
        BitVector::Add(allocated_regs, r0_code);
        BitVector::Add(allocated_regs, r1_code);
        let range_1 = CallDescriptor::CalleeSavedRegisters(desc);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<Register>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<Register>::internal_op_deref_024c1(&raw mut begin_1);
            if RegisterConfiguration::IsAllocatableGeneralCode(config, reg.base.code() as i32) {
                BitVector::Add(allocated_regs, reg.base.code() as i32);
                break;
            }
            RegListBase_Iterator_::<Register>::internal_op_inc_39d95(&raw mut begin_1);
        }
        Frame::SetAllocatedRegisters(frame, allocated_regs);
        Frame::SetAllocatedDoubleRegisters(
            frame,
            Zone::New_BitVector(zone, RegisterConfiguration::num_double_registers(config), zone),
        );
        InstructionSequence::StartBlock(sequence, RpoNumber::FromInt(0));
        let AddU64Constant = CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda_call_Lambda { sequence };
        let payload_op = CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda_call_Lambda::call(
            &raw const AddU64Constant,
            payload,
        );
        let other0_op = CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda_call_Lambda::call(
            &raw const AddU64Constant,
            0x1122334455667788,
        );
        let other1_op = CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda_call_Lambda::call(
            &raw const AddU64Constant,
            0x99AABBCCDDEEFF00,
        );
        let other2_op = CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda_call_Lambda::call(
            &raw const AddU64Constant,
            0x2468ACE013579BDF,
        );
        let r0_w64 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kWord64, r0_code);
        let r0_src = AllocatedOperand::new(LocationOperand::REGISTER, src_rep, r0_code);
        let r1_w64 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kWord64, r1_code);
        let r1_dst = AllocatedOperand::new(LocationOperand::REGISTER, dst_rep, r1_code);
        let s0_w64 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord64, s0_index);
        let s0_src = AllocatedOperand::new(LocationOperand::STACK_SLOT, src_rep, s0_index);
        let s1_w64 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord64, s1_index);
        let init_nop = Instruction::New(zone, kArchNop);
        let init_moves = Instruction::GetOrCreateParallelMove(init_nop, Instruction::START, zone);
        if kind == code_generator_test_gap_move_cycle_mixed_gp_rep_test_test_body_cycle_kind::kStackToRegWithScratchReg
        {
            ParallelMove::AddMove(init_moves, &raw const payload_op.base, &raw const s0_w64.base.base);
            ParallelMove::AddMove(init_moves, &raw const other0_op.base, &raw const r0_w64.base.base);
        } else {
            ParallelMove::AddMove(init_moves, &raw const payload_op.base, &raw const r0_w64.base.base);
            ParallelMove::AddMove(init_moves, &raw const other0_op.base, &raw const s0_w64.base.base);
        }
        ParallelMove::AddMove(init_moves, &raw const other1_op.base, &raw const r1_w64.base.base);
        ParallelMove::AddMove(init_moves, &raw const other2_op.base, &raw const s1_w64.base.base);
        InstructionSequence::AddInstruction(sequence, init_nop);
        let cycle_nop = Instruction::New(zone, kArchNop);
        let cycle_moves = Instruction::GetOrCreateParallelMove(cycle_nop, Instruction::START, zone);
        // Order each cycle so that the mixed-width move into r1_dst is the direct
        // blocker of cycle_moves[0] and therefore becomes cycle.back() in
        // GapResolver::PerformCycle.
        match kind {
            code_generator_test_gap_move_cycle_mixed_gp_rep_test_test_body_cycle_kind::kRegToRegWithScratchReg => {
                ParallelMove::AddMove(cycle_moves, &raw const r1_w64.base.base, &raw const r0_w64.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const r0_src.base.base, &raw const r1_dst.base.base);
            }
            code_generator_test_gap_move_cycle_mixed_gp_rep_test_test_body_cycle_kind::kRegToRegWithStackTemp => {
                ParallelMove::AddMove(cycle_moves, &raw const s1_w64.base.base, &raw const r0_w64.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const s0_w64.base.base, &raw const s1_w64.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const r1_w64.base.base, &raw const s0_w64.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const r0_src.base.base, &raw const r1_dst.base.base);
            }
            code_generator_test_gap_move_cycle_mixed_gp_rep_test_test_body_cycle_kind::kStackToRegWithScratchReg => {
                ParallelMove::AddMove(cycle_moves, &raw const r1_w64.base.base, &raw const s0_w64.base.base);
                ParallelMove::AddMove(cycle_moves, &raw const s0_src.base.base, &raw const r1_dst.base.base);
            }
            _ => {}
        }
        InstructionSequence::AddInstruction(sequence, cycle_nop);
        let mut ret_inputs: [InstructionOperand; 2] = [
            ImmediateOperand::new(ImmediateOperand::INLINE_INT32, 0).base,
            AllocatedOperand::new(
                LocationOperand::REGISTER,
                machine_representation::kWord64,
                kReturnRegister0.base.code() as i32,
            )
            .base
            .base,
        ];
        let ret_instr = Instruction::New_usize(
            zone,
            kArchRet,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            rt::len(&raw const ret_inputs),
            &raw mut ret_inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        let pre_ret = Instruction::GetOrCreateParallelMove(ret_instr, Instruction::START, zone);
        ParallelMove::AddMove(
            pre_ret,
            &raw const r1_w64.base.base,
            &AllocatedOperand::new(
                LocationOperand::REGISTER,
                machine_representation::kWord64,
                kReturnRegister0.base.code() as i32,
            )
            .base
            .base,
        );
        InstructionSequence::AddInstruction(sequence, ret_instr);
        InstructionSequence::EndBlock(sequence, RpoNumber::FromInt(0));
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::ctor(
            info,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"gap_cycle_mixed_gp_rep".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            zone,
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        let _info = rt::guard(info);
        rt::local!(codegen, CodeGenerator);
        CodeGenerator::ctor(
            codegen,
            zone,
            frame,
            &raw mut linkage,
            sequence,
            info,
            isolate,
            __Cr_optional_15d95::<OsrHelper>::__Cr_new_0c043(),
            kNoSourcePosition,
            std::ptr::null_mut::<JumpOptimizationInfo>(),
            &AssemblerOptions::Default_(isolate),
            builtin::NoBuiltinId,
            0,
            0,
            std::ptr::null::<i8>(),
        );
        let _codegen = rt::guard(codegen);
        CodeGenerator::AssembleCode(codegen);
        let code =
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeGenerator::FinalizeCode(codegen).ToHandleChecked());
        let mut fn_ = internal_GeneratedCode_f6563::<usize, unsafe fn() -> usize>::internal_FromCode_Isolate_ptr_Tagged_Code_f343f(isolate, code.internal_op_deref_const_6bcd5());
        let _cmp = CmpEQImpl_usize_usize(
            payload,
            internal_GeneratedCode_f6563::<usize, unsafe fn() -> usize>::internal_Call_259a8(&raw mut fn_),
        );
        rt::check!(_cmp, V8_Fatal, c"payload == fn.Call()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda_call_Lambda {
    pub sequence: *mut InstructionSequence,
}

impl CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, val: usize) -> ConstantOperand {
        let vreg = InstructionSequence::NextVirtualRegister((*this).sequence);
        InstructionSequence::AddConstant((*this).sequence, vreg, Constant::new_isize(val as isize));
        ConstantOperand::new(vreg)
    }
}

pub const CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_kFull64Payload: usize = 0x7123456789ABCDEF;

/// Bit 31 set with zero upper 32 bits, to catch accidental sign-extension of
/// zero-extended 32-bit values moved into 64-bit destinations.
pub const CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_kZeroExtended32Payload: usize = 0x0000000089ABCDEF;

pub const kGapTempVal0: usize = 0x4004000011111111;

pub const kGapTempVal1: usize = 0x4010000022222222;

pub const kGapTempVal2: usize = 0x4018000033333333;

pub const kGapTempVal3: usize = 0x4020000044444444;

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

impl rt::Destroy for GapMoveTempSlotHarness {
    #[inline(always)]
    unsafe fn destroy(this: *mut GapMoveTempSlotHarness) { GapMoveTempSlotHarness::dtor(this) }
}

impl GapMoveTempSlotHarness {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InstructionSequence::dtor(&raw mut (*this).sequence);
        Zone::dtor(&raw mut (*this).zone);
        HandleScope::dtor(&raw mut (*this).handles);
    }

    #[inline]
    pub unsafe fn CreateDescriptor(zone: *mut Zone) -> *mut CallDescriptor {
        let mut sig_builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 0);
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut sig_builder, MachineType::IntPtr());
        Linkage::GetSimplifiedCDescriptor(
            zone,
            SignatureBuilder_MachineSignature_MachineType::Get(&raw const sig_builder),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        )
    }

    #[inline]
    pub unsafe fn CreateBlocks(ret: *mut ZoneVector<*mut InstructionBlock>, zone: *mut Zone) {
        *ret = ZoneVector::<*mut InstructionBlock>::new(zone);
        let block = Zone::New_InstructionBlock(
            zone,
            zone,
            RpoNumber::FromInt(0),
            RpoNumber::Invalid(),
            RpoNumber::Invalid(),
            RpoNumber::Invalid(),
            false,
            false,
        );
        InstructionBlock::mark_needs_frame(block);
        InstructionBlock::mark_must_construct_frame(block);
        ZoneVector::<*mut InstructionBlock>::internal_push_back_T_8c5cf(ret, &raw const block);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, invalidates_sp: bool) {
        (*this).isolate = isolate;
        (*this).handles = HandleScope::new(isolate);
        Zone::ctor(&raw mut (*this).zone, Isolate::allocator(isolate), c"GapMoveTempSlotHarness".as_ptr());
        (*this).desc = Self::CreateDescriptor(&raw mut (*this).zone);
        (*this).linkage = Linkage::new((*this).desc);
        Self::CreateBlocks(&raw mut (*this).blocks, &raw mut (*this).zone);
        InstructionSequence::ctor(&raw mut (*this).sequence, isolate, &raw mut (*this).zone, &raw mut (*this).blocks);
        Frame::ctor(
            &raw mut (*this).frame,
            CallDescriptor::CalculateFixedFrameSize((*this).desc, code_kind::FOR_TESTING),
            &raw mut (*this).zone,
        );
        (*this).config = RegisterConfiguration::Default_();
        (*this).allocated_regs = Zone::New_BitVector(
            &raw mut (*this).zone,
            RegisterConfiguration::num_general_registers((*this).config),
            &raw mut (*this).zone,
        );
        (*this).allocated_double_regs = Zone::New_BitVector(
            &raw mut (*this).zone,
            RegisterConfiguration::num_double_registers((*this).config),
            &raw mut (*this).zone,
        );
        (*this).multi_base =
            Frame::AllocateSpillSlot(&raw mut (*this).frame, 4 * kSystemPointerSize, kSimd128Size, false)
                .wrapping_sub(3);
        (*this).pair_lo = AllocatedOperand::new(
            LocationOperand::STACK_SLOT,
            if kSystemPointerSize == 8 { machine_representation::kSimd128 } else { machine_representation::kFloat64 },
            (*this).multi_base.wrapping_add(1),
        );
        (*this).pair_hi = AllocatedOperand::new(
            LocationOperand::STACK_SLOT,
            if kSystemPointerSize == 8 { machine_representation::kSimd128 } else { machine_representation::kFloat64 },
            (*this).multi_base.wrapping_add(3),
        );
        (*this).slot0 = AllocatedOperand::new(
            LocationOperand::STACK_SLOT,
            MachineType::PointerRepresentation(),
            (*this).multi_base,
        );
        (*this).slot1 = AllocatedOperand::new(
            LocationOperand::STACK_SLOT,
            MachineType::PointerRepresentation(),
            (*this).multi_base.wrapping_add(1),
        );
        (*this).slot2 = AllocatedOperand::new(
            LocationOperand::STACK_SLOT,
            MachineType::PointerRepresentation(),
            (*this).multi_base.wrapping_add(2),
        );
        (*this).slot3 = AllocatedOperand::new(
            LocationOperand::STACK_SLOT,
            MachineType::PointerRepresentation(),
            (*this).multi_base.wrapping_add(3),
        );
        if invalidates_sp {
            Frame::set_invalidates_sp(&raw mut (*this).frame);
        }
        InstructionSequence::StartBlock(&raw mut (*this).sequence, RpoNumber::FromInt(0));
    }

    #[inline]
    pub unsafe fn AddPtrConstant(this: *mut Self, val: isize) -> ConstantOperand {
        let vreg = InstructionSequence::NextVirtualRegister(&raw mut (*this).sequence);
        InstructionSequence::AddConstant(&raw mut (*this).sequence, vreg, Constant::new_isize(val));
        ConstantOperand::new(vreg)
    }

    #[inline]
    pub unsafe fn InitMultiSlots(this: *mut Self, moves: *mut ParallelMove) {
        ParallelMove::AddMove(
            moves,
            &Self::AddPtrConstant(this, kGapTempVal0 as isize).base,
            &raw const (*this).slot0.base.base,
        );
        ParallelMove::AddMove(
            moves,
            &Self::AddPtrConstant(this, kGapTempVal1 as isize).base,
            &raw const (*this).slot1.base.base,
        );
        ParallelMove::AddMove(
            moves,
            &Self::AddPtrConstant(this, kGapTempVal2 as isize).base,
            &raw const (*this).slot2.base.base,
        );
        ParallelMove::AddMove(
            moves,
            &Self::AddPtrConstant(this, kGapTempVal3 as isize).base,
            &raw const (*this).slot3.base.base,
        );
    }

    /// Multi-cycle parallel move where slot2 -> slot0 is shared by two cycles,
    /// forcing GapResolver::PerformMove to Push(slot2) and later read the returned
    /// scratch operand via AssembleMove.
    #[inline]
    pub unsafe fn AddMultiCycleMoves(this: *const Self, gap: *mut ParallelMove) {
        ParallelMove::AddMove(gap, &raw const (*this).slot2.base.base, &raw const (*this).slot0.base.base);
        ParallelMove::AddMove(gap, &raw const (*this).pair_lo.base.base, &raw const (*this).pair_hi.base.base);
        ParallelMove::AddMove(gap, &raw const (*this).slot0.base.base, &raw const (*this).slot1.base.base);
    }

    #[inline]
    pub unsafe fn MultiCycleCheck(this: *const Self, check_idx: i32) -> pair<i32, isize> {
        let checks: [pair<i32, isize>; 4] = [
            pair::<i32, isize>::__Cr_new_T_T_155_a811d((*this).multi_base, kGapTempVal2 as isize),
            pair::<i32, isize>::__Cr_new_T_T_155_a811d((*this).multi_base.wrapping_add(1), kGapTempVal0 as isize),
            pair::<i32, isize>::__Cr_new_T_T_155_a811d((*this).multi_base.wrapping_add(2), kGapTempVal0 as isize),
            pair::<i32, isize>::__Cr_new_T_T_155_a811d((*this).multi_base.wrapping_add(3), kGapTempVal1 as isize),
        ];
        *(&raw const checks as *const pair<i32, isize>).offset(check_idx as isize)
    }

    #[inline]
    pub unsafe fn FinalizeAndRun(this: *mut Self, name: *const i8, read_slot: i32, expected: isize) {
        Frame::SetAllocatedRegisters(&raw mut (*this).frame, (*this).allocated_regs);
        Frame::SetAllocatedDoubleRegisters(&raw mut (*this).frame, (*this).allocated_double_regs);
        let mut ret_inputs: [InstructionOperand; 2] = [
            ImmediateOperand::new(ImmediateOperand::INLINE_INT32, 0).base,
            AllocatedOperand::new(
                LocationOperand::REGISTER,
                MachineType::PointerRepresentation(),
                kReturnRegister0.base.code() as i32,
            )
            .base
            .base,
        ];
        let ret_instr = Instruction::New_usize(
            &raw mut (*this).zone,
            kArchRet,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            rt::len(&raw const ret_inputs),
            &raw mut ret_inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        ParallelMove::AddMove(
            Instruction::GetOrCreateParallelMove(ret_instr, Instruction::START, &raw mut (*this).zone),
            &AllocatedOperand::new(LocationOperand::STACK_SLOT, MachineType::PointerRepresentation(), read_slot)
                .base
                .base,
            &AllocatedOperand::new(
                LocationOperand::REGISTER,
                MachineType::PointerRepresentation(),
                kReturnRegister0.base.code() as i32,
            )
            .base
            .base,
        );
        InstructionSequence::AddInstruction(&raw mut (*this).sequence, ret_instr);
        InstructionSequence::EndBlock(&raw mut (*this).sequence, RpoNumber::FromInt(0));
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::ctor(
            info,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
            &raw mut (*this).zone,
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        let _info = rt::guard(info);
        rt::local!(codegen, CodeGenerator);
        CodeGenerator::ctor(
            codegen,
            &raw mut (*this).zone,
            &raw mut (*this).frame,
            &raw mut (*this).linkage,
            &raw mut (*this).sequence,
            info,
            (*this).isolate,
            __Cr_optional_15d95::<OsrHelper>::__Cr_new_0c043(),
            kNoSourcePosition,
            std::ptr::null_mut::<JumpOptimizationInfo>(),
            &AssemblerOptions::Default_((*this).isolate),
            builtin::NoBuiltinId,
            0,
            0,
            std::ptr::null::<i8>(),
        );
        let _codegen = rt::guard(codegen);
        CodeGenerator::AssembleCode(codegen);
        let code =
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeGenerator::FinalizeCode(codegen).ToHandleChecked());
        let mut fn_ = internal_GeneratedCode_f6563::<isize, unsafe fn() -> isize>::internal_FromCode_Isolate_ptr_Tagged_Code_6681f((*this).isolate, code.internal_op_deref_const_6bcd5());
        let _cmp = CmpEQImpl_isize_isize(
            expected,
            internal_GeneratedCode_f6563::<isize, unsafe fn() -> isize>::internal_Call_d48a2(&raw mut fn_),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == fn.Call()");
    }
}

pub unsafe fn NoOpCFunction() -> isize { 0 }

/// Regression test for https://crbug.com/592265138: GapResolver temporary stack
/// slots pushed between kArchPrepareCallCFunction (which dynamically aligns SP
/// without updating sp_delta) and kArchCallCFunction must be addressed
/// SP-relatively, not FP-relatively (which would alias the saved SP or C stack
/// arguments).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test),
    pub delete: unsafe fn(*mut CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test),
    pub SetUp: unsafe fn(*mut CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test),
    pub TearDown: unsafe fn(*mut CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test),
    pub TestBody: unsafe fn(*mut CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test),
    pub Setup: unsafe fn(
        *mut CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_vtable {
        destroy: CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test::dtor,
        delete: |p0| unsafe {
            CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for https://crbug.com/592265138: GapResolver temporary stack
        // slots pushed between kArchPrepareCallCFunction (which dynamically aligns SP
        // without updating sp_delta) and kArchCallCFunction must be addressed
        // SP-relatively, not FP-relatively (which would alias the saved SP or C stack
        // arguments).
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let RunCheck =
            CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda { this_: this };
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list::<bool> { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for extra_pad_slot in rt::values(range_1.begin(), range_1.end()) {
                {
                    let mut t_2 = rt::room!([i32; 2]);
                    *(&raw mut t_2 as *mut i32) = 1;
                    *(&raw mut t_2 as *mut i32).add(1) = 7;
                    let range_2 = initializer_list::<i32> { __begin_: &raw mut t_2 as *const i32, __size_: 2 };
                    for num_c_params in rt::values(range_2.begin(), range_2.end()) {
                        // Include kSimd128 alongside kFloat64: on ARM with VFP32DREGS, two
                        // scratch D registers are available so kFloat64 cycles still fit in a
                        // scratch register, whereas kSimd128 exhausts the single scratch Q
                        // register and exercises the sub sp / AssembleMove Push()/Pop() paths.
                        {
                            let mut t_3 = rt::room!([MachineRepresentation; 2]);
                            *(&raw mut t_3 as *mut MachineRepresentation) = machine_representation::kFloat64;
                            *(&raw mut t_3 as *mut MachineRepresentation).add(1) = machine_representation::kSimd128;
                            let range_3 = initializer_list::<u8> {
                                __begin_: &raw mut t_3 as *const MachineRepresentation,
                                __size_: 2,
                            };
                            for fp_rep in rt::values(range_3.begin(), range_3.end()) {
                                if fp_rep == machine_representation::kSimd128 && !TestSimd128Moves() {
                                    continue;
                                }
                                {
                                    let mut t_4 = rt::room!([i32; 2]);
                                    *(&raw mut t_4 as *mut i32) = 0;
                                    *(&raw mut t_4 as *mut i32).add(1) = 1;
                                    let range_4 =
                                        initializer_list::<i32> { __begin_: &raw mut t_4 as *const i32, __size_: 2 };
                                    for i in rt::values(range_4.begin(), range_4.end()) {
                                        CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda::call(&raw const RunCheck, code_generator_test_gap_move_temp_stack_slot_after_prepare_call_c_function_test_test_body_pattern::kPushFpRegPopFpSlot, fp_rep, extra_pad_slot, num_c_params, i);
                                    }
                                }
                                {
                                    let mut t_5 = rt::room!([i32; 3]);
                                    *(&raw mut t_5 as *mut i32) = 0;
                                    *(&raw mut t_5 as *mut i32).add(1) = 1;
                                    *(&raw mut t_5 as *mut i32).add(2) = 2;
                                    let range_5 =
                                        initializer_list::<i32> { __begin_: &raw mut t_5 as *const i32, __size_: 3 };
                                    for i in rt::values(range_5.begin(), range_5.end()) {
                                        CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda::call(&raw const RunCheck, code_generator_test_gap_move_temp_stack_slot_after_prepare_call_c_function_test_test_body_pattern::kPushFpSlotPopFpReg, fp_rep, extra_pad_slot, num_c_params, i);
                                    }
                                }
                            }
                        }
                        if kSystemPointerSize != 8 || TestSimd128Moves() {
                            {
                                let mut t_6 = rt::room!([i32; 4]);
                                *(&raw mut t_6 as *mut i32) = 0;
                                *(&raw mut t_6 as *mut i32).add(1) = 1;
                                *(&raw mut t_6 as *mut i32).add(2) = 2;
                                *(&raw mut t_6 as *mut i32).add(3) = 3;
                                let range_6 =
                                    initializer_list::<i32> { __begin_: &raw mut t_6 as *const i32, __size_: 4 };
                                for i in rt::values(range_6.begin(), range_6.end()) {
                                    CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda::call(&raw const RunCheck, code_generator_test_gap_move_temp_stack_slot_after_prepare_call_c_function_test_test_body_pattern::kMultiCycleBailout, machine_representation::kFloat64, extra_pad_slot, num_c_params, i);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_test_info_() {
    *CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4810);
        string::ctor_0(t_1.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GapMoveTempStackSlotAfterPrepareCallCFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2406,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2406,
            ),
            unique_ptr_4810::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test>,
                >(TestFactoryImpl::<
                    CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test,
                >::internal_new_1b687());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

pub type CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Pattern = i32;
pub mod code_generator_test_gap_move_temp_stack_slot_after_prepare_call_c_function_test_test_body_pattern {
    pub const kPushFpRegPopFpSlot: i32 = 0;
    pub const kPushFpSlotPopFpReg: i32 = 1;
    pub const kMultiCycleBailout: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda {
    pub this_: *mut CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test,
}

impl CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut pattern: CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Pattern,
        fp_rep: MachineRepresentation,
        extra_pad_slot: bool,
        num_c_params: i32,
        mut check_idx: i32,
    ) {
        rt::local!(h, GapMoveTempSlotHarness);
        GapMoveTempSlotHarness::ctor(
            h,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            /* invalidates_sp= */ false,
        );
        let _h = rt::guard(h);
        let mut zone = &raw mut (*h).zone;
        let fp_size = ElementSizeInBytes(fp_rep);
        let fp_slots = fp_size / kSystemPointerSize;
        let s0_slot = Frame::AllocateSpillSlot(&raw mut (*h).frame, fp_size, 0, false);
        let mut s1_slot = Frame::AllocateSpillSlot(&raw mut (*h).frame, fp_size, 0, false);
        let mut s2_slot = Frame::AllocateSpillSlot(&raw mut (*h).frame, fp_size, 0, false);
        let mut s3_slot = Frame::AllocateSpillSlot(&raw mut (*h).frame, fp_size, 0, false);
        // Allocate extra_pad_slot after all aligned spill slots (and past any
        // alignment holes left in AlignedSlotAllocator) so it genuinely flips the
        // frame's slot-count parity before PrepareCallCFunction.
        if extra_pad_slot {
            let slots_before = Frame::GetTotalFrameSlotCount(&raw const (*h).frame);
            while Frame::GetTotalFrameSlotCount(&raw const (*h).frame) == slots_before {
                Frame::AllocateSpillSlot(&raw mut (*h).frame, kSystemPointerSize, 0, false);
            }
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                Frame::GetTotalFrameSlotCount(&raw const (*h).frame),
                slots_before.wrapping_add(1),
            );
            rt::check!(_cmp, V8_Fatal, c"h.frame.GetTotalFrameSlotCount() == slots_before + 1");
        }
        let fp0_code: i32 = if fp_rep == machine_representation::kSimd128 {
            RegisterConfiguration::GetAllocatableSimd128Code((*h).config, 0)
        } else {
            RegisterConfiguration::GetAllocatableDoubleCode((*h).config, 0)
        };
        BitVector::Add((*h).allocated_double_regs, RegisterConfiguration::GetAllocatableDoubleCode((*h).config, 0));
        let mut callee_op = InstructionSequence::AddImmediate(
            &raw mut (*h).sequence,
            &Constant::new_ExternalReference(ExternalReference::Create_usize(
                rt::fn_address(NoOpCFunction as unsafe fn() -> isize),
                ExternalReference::BUILTIN_CALL,
            )),
        );
        let fp0 = AllocatedOperand::new(LocationOperand::REGISTER, fp_rep, fp0_code);
        let s0 = AllocatedOperand::new(LocationOperand::STACK_SLOT, fp_rep, s0_slot);
        let s1 = AllocatedOperand::new(LocationOperand::STACK_SLOT, fp_rep, s1_slot);
        let s2 = AllocatedOperand::new(LocationOperand::STACK_SLOT, fp_rep, s2_slot);
        let s3 = AllocatedOperand::new(LocationOperand::STACK_SLOT, fp_rep, s3_slot);
        // Initialize every pointer-sized sub-slot of s0..s3, then load fp0 from s0
        // in the END gap so both kFloat64 and kSimd128 work uniformly.
        let init_nop = Instruction::New(zone, kArchNop);
        let mut init_moves = Instruction::GetOrCreateParallelMove(init_nop, Instruction::START, zone);
        let InitFpSlot =
            CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2458 {
                fp_slots: &raw const fp_slots,
                init_moves: &raw mut init_moves,
                h,
            };
        CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2458::call(
            &raw const InitFpSlot,
            s0_slot,
            kGapTempVal0,
        );
        CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2458::call(
            &raw const InitFpSlot,
            s1_slot,
            kGapTempVal1,
        );
        CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2458::call(
            &raw const InitFpSlot,
            s2_slot,
            kGapTempVal2,
        );
        CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2458::call(
            &raw const InitFpSlot,
            s3_slot,
            0,
        );
        GapMoveTempSlotHarness::InitMultiSlots(h, init_moves);
        ParallelMove::AddMove(
            Instruction::GetOrCreateParallelMove(init_nop, Instruction::END, zone),
            &raw const s0.base.base,
            &raw const fp0.base.base,
        );
        InstructionSequence::AddInstruction(&raw mut (*h).sequence, init_nop);
        let EmitPrepareCallC =
            CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2475 {
                h,
                zone: &raw mut zone,
            };
        let CreateCallC =
            CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2489 {
                callee_op: &raw mut callee_op,
                zone: &raw mut zone,
            };
        CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2475::call(
            &raw const EmitPrepareCallC,
            num_c_params,
        );
        let call1 =
            CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2489::call(
                &raw const CreateCallC,
                num_c_params,
            );
        if pattern == code_generator_test_gap_move_temp_stack_slot_after_prepare_call_c_function_test_test_body_pattern::kPushFpSlotPopFpReg {
            // Spill fp0 in the END gap before CallCFunction clobbers caller-saved
            // FP registers.
            let cycle_nop = Instruction::New(zone, kArchNop);
            let gap = Instruction::GetOrCreateParallelMove(cycle_nop, Instruction::START, zone);
            ParallelMove::AddMove(gap, &raw const s2.base.base, &raw const s1.base.base);
            ParallelMove::AddMove(gap, &raw const s1.base.base, &raw const fp0.base.base);
            ParallelMove::AddMove(gap, &raw const fp0.base.base, &raw const s2.base.base);
            ParallelMove::AddMove(Instruction::GetOrCreateParallelMove(cycle_nop, Instruction::END, zone), &raw const fp0.base.base, &raw const s3.base.base);
            InstructionSequence::AddInstruction(&raw mut (*h).sequence, cycle_nop);
        } else if pattern == code_generator_test_gap_move_temp_stack_slot_after_prepare_call_c_function_test_test_body_pattern::kPushFpRegPopFpSlot {
            let gap = Instruction::GetOrCreateParallelMove(call1, Instruction::START, zone);
            ParallelMove::AddMove(gap, &raw const s1.base.base, &raw const fp0.base.base);
            ParallelMove::AddMove(gap, &raw const fp0.base.base, &raw const s2.base.base);
            ParallelMove::AddMove(gap, &raw const s2.base.base, &raw const s1.base.base);
        } else {
            GapMoveTempSlotHarness::AddMultiCycleMoves(h, Instruction::GetOrCreateParallelMove(call1, Instruction::START, zone));
        }
        InstructionSequence::AddInstruction(&raw mut (*h).sequence, call1);
        // Emit a second C call so any stack pointer corruption left behind by the
        // first call is immediately observed instead of being masked by the
        // frame epilogue's mov sp, fp.
        CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2475::call(
            &raw const EmitPrepareCallC,
            1,
        );
        InstructionSequence::AddInstruction(
            &raw mut (*h).sequence,
            CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2489::call(
                &raw const CreateCallC,
                1,
            ),
        );
        let parts = CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2534::call(&CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2534 { pattern: &raw mut pattern, h, check_idx: &raw mut check_idx, s1_slot: &raw mut s1_slot, s2_slot: &raw mut s2_slot, s3_slot: &raw mut s3_slot });
        let read_slot = __Cr_get_T_616_81f49::<i32, isize>(&raw const parts);
        let expected = __Cr_get_T_616_631ff::<i32, isize>(&raw const parts);
        GapMoveTempSlotHarness::FinalizeAndRun(h, c"gap_temp_after_prepare_c_call".as_ptr(), *read_slot, *expected);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2458 {
    pub fp_slots: *const i32,
    pub init_moves: *mut *mut ParallelMove,
    pub h: *mut GapMoveTempSlotHarness,
}

impl CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2458 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_end: i32, base_val: usize) {
        for i in 0..*(*this).fp_slots {
            ParallelMove::AddMove(
                *(*this).init_moves,
                &GapMoveTempSlotHarness::AddPtrConstant((*this).h, base_val.wrapping_add(i as usize) as isize).base,
                &AllocatedOperand::new(
                    LocationOperand::STACK_SLOT,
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
pub struct CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2475 {
    pub h: *mut GapMoveTempSlotHarness,
    pub zone: *mut *mut Zone,
}

impl CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2475 {
    #[inline]
    pub unsafe fn call(this: *const Self, params: i32) {
        InstructionSequence::AddInstruction(
            &raw mut (*(*this).h).sequence,
            Instruction::New(
                *(*this).zone,
                kArchPrepareCallCFunction
                    | BitField_i32_23_9::base_encode_i32_4bdc3::<
                        { BitField_i32_23_9::base_kMax_140e4 },
                        { base_kShift_ac8b2 },
                    >(params),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2489 {
    pub callee_op: *mut ImmediateOperand,
    pub zone: *mut *mut Zone,
}

impl CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2489 {
    #[inline]
    pub unsafe fn call(this: *const Self, params: i32) -> *mut Instruction {
        let mut call_inputs: [InstructionOperand; 2] =
            [
                (*(*this).callee_op).base,
                ImmediateOperand::new(
                    ImmediateOperand::INLINE_INT32,
                    (BitField_i32_0_5::base_encode_i32_4bdc3::<
                        { BitField_i32_0_5::base_kMax_7ab95 },
                        { base_kShift_185f4 },
                    >(params)
                        | BitField_i32_5_5::base_encode_i32_4bdc3::<
                            { BitField_i32_5_5::base_kMax_29f41 },
                            { base_kShift_aba77 },
                        >(0)) as i32,
                )
                .base,
            ];
        let call = Instruction::New_usize(
            *(*this).zone,
            kArchCallCFunction,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            rt::len(&raw const call_inputs),
            &raw mut call_inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        Instruction::MarkAsCall(call);
        call
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2534 {
    pub pattern: *mut CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Pattern,
    pub h: *mut GapMoveTempSlotHarness,
    pub check_idx: *mut i32,
    pub s1_slot: *mut i32,
    pub s2_slot: *mut i32,
    pub s3_slot: *mut i32,
}

impl CodeGeneratorTest_GapMoveTempStackSlotAfterPrepareCallCFunction_Test_TestBody_Lambda_call_Lambda_2534 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> pair<i32, isize> {
        if *(*this).pattern == code_generator_test_gap_move_temp_stack_slot_after_prepare_call_c_function_test_test_body_pattern::kMultiCycleBailout {
            return GapMoveTempSlotHarness::MultiCycleCheck((*this).h, *(*this).check_idx);
        }
        let checks: [pair<i32, isize>; 3] = [
            pair::<i32, isize>::__Cr_new_T_T_155_a811d(*(*this).s1_slot, kGapTempVal2 as isize),
            pair::<i32, isize>::__Cr_new_T_T_155_a811d(*(*this).s2_slot, kGapTempVal0 as isize),
            pair::<i32, isize>::__Cr_new_T_T_155_a811d(*(*this).s3_slot, kGapTempVal1 as isize),
        ];
        *(&raw const checks as *const pair<i32, isize>).offset(*(*this).check_idx as isize)
    }
}

/// Regression test for GapResolver temporary stack slots while SP has been
/// switched away from FP via kArchSetStackPointer (as in Wasm stack switching).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test),
    pub delete: unsafe fn(*mut CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test),
    pub SetUp: unsafe fn(*mut CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test),
    pub TearDown: unsafe fn(*mut CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test),
    pub TestBody: unsafe fn(*mut CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test),
    pub Setup: unsafe fn(
        *mut CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test_vtable {
        destroy: CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test::dtor,
        delete: |p0| unsafe {
            CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for GapResolver temporary stack slots while SP has been
        // switched away from FP via kArchSetStackPointer (as in Wasm stack switching).
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if kSystemPointerSize == 8 && !TestSimd128Moves() {
            return;
        }
        let kSpShiftBytes: i32 = 64;
        {
            let mut t_1 = rt::room!([i32; 4]);
            *(&raw mut t_1 as *mut i32) = 0;
            *(&raw mut t_1 as *mut i32).add(1) = 1;
            *(&raw mut t_1 as *mut i32).add(2) = 2;
            *(&raw mut t_1 as *mut i32).add(3) = 3;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 4 };
            for check_idx in rt::values(range_1.begin(), range_1.end()) {
                rt::local!(h, GapMoveTempSlotHarness);
                GapMoveTempSlotHarness::ctor(
                    h,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    /* invalidates_sp= */ true,
                );
                let _h = rt::guard(h);
                let zone = &raw mut (*h).zone;
                let saved_sp_slot = Frame::AllocateSpillSlot(&raw mut (*h).frame, kSystemPointerSize, 0, false);
                let gp0_code = RegisterConfiguration::GetAllocatableGeneralCode((*h).config, 0);
                BitVector::Add((*h).allocated_regs, gp0_code);
                let gp0 =
                    AllocatedOperand::new(LocationOperand::REGISTER, MachineType::PointerRepresentation(), gp0_code);
                let saved_sp = AllocatedOperand::new(
                    LocationOperand::STACK_SLOT,
                    MachineType::PointerRepresentation(),
                    saved_sp_slot,
                );
                // Initialize slots and read current SP into gp0.
                let mut sp_out = gp0.base.base;
                let load_sp = Instruction::New_usize(
                    zone,
                    kArchStackPointer,
                    1,
                    &raw mut sp_out,
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                GapMoveTempSlotHarness::InitMultiSlots(
                    h,
                    Instruction::GetOrCreateParallelMove(load_sp, Instruction::START, zone),
                );
                InstructionSequence::AddInstruction(&raw mut (*h).sequence, load_sp);
                // Spill the original SP in the START gap (after load_sp has executed), then
                // shift SP downward by kSpShiftBytes without updating sp_delta. Staying on
                // the same stack below FP also keeps simulator stack-bounds checks valid.
                let mut sub_out = gp0.base.base;
                let mut sub_inputs: [InstructionOperand; 2] =
                    [gp0.base.base, ImmediateOperand::new(ImmediateOperand::INLINE_INT32, kSpShiftBytes).base];
                let sub_op = kX64Sub;
                let sub_sp = Instruction::New_usize(
                    zone,
                    sub_op,
                    1,
                    &raw mut sub_out,
                    rt::len(&raw const sub_inputs),
                    &raw mut sub_inputs as *mut InstructionOperand,
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                ParallelMove::AddMove(
                    Instruction::GetOrCreateParallelMove(sub_sp, Instruction::START, zone),
                    &raw const gp0.base.base,
                    &raw const saved_sp.base.base,
                );
                InstructionSequence::AddInstruction(&raw mut (*h).sequence, sub_sp);
                let mut set_sp_in = gp0.base.base;
                InstructionSequence::AddInstruction(
                    &raw mut (*h).sequence,
                    Instruction::New_usize(
                        zone,
                        kArchSetStackPointer,
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                        1,
                        &raw mut set_sp_in,
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    ),
                );
                let cycle_nop = Instruction::New(zone, kArchNop);
                GapMoveTempSlotHarness::AddMultiCycleMoves(
                    h,
                    Instruction::GetOrCreateParallelMove(cycle_nop, Instruction::START, zone),
                );
                InstructionSequence::AddInstruction(&raw mut (*h).sequence, cycle_nop);
                // Restore original SP before returning (epilogue pops callee-saved regs).
                let restore_sp = Instruction::New_usize(
                    zone,
                    kArchSetStackPointer,
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                    1,
                    &raw mut set_sp_in,
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                ParallelMove::AddMove(
                    Instruction::GetOrCreateParallelMove(restore_sp, Instruction::START, zone),
                    &raw const saved_sp.base.base,
                    &raw const gp0.base.base,
                );
                InstructionSequence::AddInstruction(&raw mut (*h).sequence, restore_sp);
                let parts = GapMoveTempSlotHarness::MultiCycleCheck(h, check_idx);
                let read_slot = __Cr_get_T_616_81f49::<i32, isize>(&raw const parts);
                let expected = __Cr_get_T_616_631ff::<i32, isize>(&raw const parts);
                GapMoveTempSlotHarness::FinalizeAndRun(h, c"gap_temp_after_set_sp".as_ptr(), *read_slot, *expected);
            }
        }
    }
}

pub static CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test_test_info_() {
    *CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9989);
        string::ctor_0(t_1.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GapMoveTempStackSlotAfterSetStackPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2583,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2583,
            ),
            unique_ptr_9989::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test>,
                >(TestFactoryImpl::<
                    CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test,
                >::internal_new_63db0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTest_GapMoveTempStackSlotAfterSetStackPointer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

pub unsafe fn AllocateNativeModule(
    isolate: *mut Isolate,
    code_size: usize,
) -> shared_ptr<NativeModule, *mut NativeModule> {
    let p_1 = rt::operator_new(size_of::<WasmModule>()) as *mut WasmModule;
    WasmModule::ctor(p_1);
    let mut module = shared_ptr::<WasmModule, *mut WasmModule>::new_WasmModule_0(p_1);
    let _module = rt::guard(&raw mut module);
    (*module.op_arrow()).num_declared_functions = 1;
    // We have to add the code object to a NativeModule, because the
    // WasmCallDescriptor assumes that code is on the native heap and not
    // within a code object.
    let mut native_module: shared_ptr<NativeModule, *mut NativeModule> = {
        rt::temp!(t_2, CompileTimeImports);
        WasmEngine::NewNativeModule(
            GetWasmEngine(),
            isolate,
            WasmEnabledFeatures::All(),
            WasmDetectedFeatures::new(),
            {
                CompileTimeImports::ctor(t_2.p());
                t_2.live()
            },
            shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_418_96f2b(&raw mut module),
            code_size,
        )
    };
    let _native_module = rt::guard(&raw mut native_module);
    NativeModule::SetWireBytes(
        native_module.op_arrow(),
        &mut rt::scoped(UniqueArray::<u8, *const u8>::base_new_b2129()).0,
    );
    core::mem::forget(_native_module);
    native_module
}

/// Test stack argument pushing with some gaps that require stack pointer
/// adjustment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_Regress_1171759_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorTest_Regress_1171759_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGeneratorTest_Regress_1171759_Test),
    pub delete: unsafe fn(*mut CodeGeneratorTest_Regress_1171759_Test),
    pub SetUp: unsafe fn(*mut CodeGeneratorTest_Regress_1171759_Test),
    pub TearDown: unsafe fn(*mut CodeGeneratorTest_Regress_1171759_Test),
    pub TestBody: unsafe fn(*mut CodeGeneratorTest_Regress_1171759_Test),
    pub Setup: unsafe fn(*mut CodeGeneratorTest_Regress_1171759_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGeneratorTest_Regress_1171759_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGeneratorTest_Regress_1171759_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorTest_Regress_1171759_Test_vtable {
        destroy: CodeGeneratorTest_Regress_1171759_Test::dtor,
        delete: |p0| unsafe {
            CodeGeneratorTest_Regress_1171759_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGeneratorTest_Regress_1171759_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGeneratorTest_Regress_1171759_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const CodeGeneratorTest_Regress_1171759_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test stack argument pushing with some gaps that require stack pointer
        // adjustment.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Create a minimal callee with enlough parameters to exhaust parameter
        // registers and force some stack parameters.
        let kDoubleParams: i32 = 16;
        // These are followed by a single, and another double to create a gap.
        let kTotalParams: i32 = 16 + 2;
        let mut builder = SignatureBuilder_FunctionSig_ValueType::new(
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            1,
            kTotalParams as usize,
        );
        // Make the first parameter slots double width.
        for _ in 0..kDoubleParams {
            SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut builder, ValueType::For(MachineType::Float64()));
        }
        // Allocate a single parameter.
        SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut builder, ValueType::For(MachineType::Float32()));
        // Allocate a double parameter which should create a stack gap.
        SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut builder, ValueType::For(MachineType::Float64()));
        SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut builder, ValueType::For(MachineType::Int32()));
        let desc = GetWasmCallDescriptor_ValueType(
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            SignatureBuilder_FunctionSig_ValueType::Get(&raw const builder),
            kWasmIndirectFunction,
            false,
        );
        rt::local!(m, RawMachineAssembler);
        RawMachineAssembler::ctor(
            m,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Zone::New_TFGraph(
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            ),
            desc,
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        RawMachineAssembler::Return(m, RawMachineAssembler::Int32Constant(m, 0));
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::ctor(
            info,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"testing".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            code_kind::WASM_FUNCTION,
            builtin::NoBuiltinId,
        );
        let _info = rt::guard(info);
        rt::local!(result, WasmCompilationResult);
        Pipeline::GenerateWasmCodeForTesting(
            result,
            info,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            desc,
            RawMachineAssembler::graph(m),
            AssemblerOptions::Default_(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            RawMachineAssembler::ExportForTest(m),
        );
        let _result = rt::guard(result);
        rt::check!(WasmCompilationResult::succeeded(result), V8_Fatal, c"result.succeeded()");
        let mut module = AllocateNativeModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            (*result).code_desc.instr_size as usize,
        );
        let _module = rt::guard(&raw mut module);
        rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(wasm_code_ref_scope);
        let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
        let wasm_code =
            NativeModule::AddCodeForTesting(module.op_arrow(), result, CallDescriptor::signature_hash(desc));
        let code_pointer = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            WasmCode::instruction_start(wasm_code),
            WasmCode::signature_hash(wasm_code),
        );
        // Generate a minimal calling function, to push stack arguments.
        rt::local!(mt, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor(
            mt,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        let _mt = rt::guard(mt);
        let function =
            RawMachineAssembler::IntPtrConstant(&raw mut (*mt).base_RawMachineAssembler, code_pointer.value() as isize);
        let dummy_context = RawMachineAssembler::PointerConstant(
            &raw mut (*mt).base_RawMachineAssembler,
            std::ptr::null_mut::<rt::c_void>(),
        );
        let double_slot = RawMachineAssembler::Float64Constant(&raw mut (*mt).base_RawMachineAssembler, 0.0);
        let single_slot_that_creates_gap =
            RawMachineAssembler::Float32Constant(&raw mut (*mt).base_RawMachineAssembler, 0.0);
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
        let call = RawMachineAssembler::AddNode_i32(
            &raw mut (*mt).base_RawMachineAssembler,
            CommonOperatorBuilder::Call(RawMachineAssembler::common(&raw mut (*mt).base_RawMachineAssembler), desc),
            2 + (16 + 2),
            &raw mut call_inputs as *const *mut Node,
        );
        RawMachineAssembler::Return(&raw mut (*mt).base_RawMachineAssembler, call);
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(0, CallHelper::<i32>::compiler_Call_27_e7059(mt as *mut CallHelper<i32>));
        rt::check!(_cmp, V8_Fatal, c"0 == mt.Call()");
        WasmCodePointerTable::FreeEntry(GetProcessWideWasmCodePointerTable(), code_pointer);
    }
}

pub static CodeGeneratorTest_Regress_1171759_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGeneratorTest_Regress_1171759_Test_test_info_() {
    *CodeGeneratorTest_Regress_1171759_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5a26);
        string::ctor_0(t_1.p(), c"CodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress_1171759".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2676,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/code-generator-unittest.cc".as_ptr(),
                2676,
            ),
            unique_ptr_5a26::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CodeGeneratorTest_Regress_1171759_Test>>(TestFactoryImpl::<
                        CodeGeneratorTest_Regress_1171759_Test,
                    >::internal_new_50fcb(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGeneratorTest_Regress_1171759_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}
