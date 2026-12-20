// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc

use crate::lib::array::{array, array_0};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::vector_of;
use crate::src::copies::base::small_vector::{INLINE_SIZE_10, INLINE_SIZE_16};
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunner0, ManuallyImportedJSFunction, TestExecutionTier, WasmRunnerBase,
};
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::{
    ConstantInputs, FLOAT_REPRESENTATION_FROM_F32, FLOAT_REPRESENTATION_TO_F32, FROM_F32,
    Float32CrossCompilerDeterminismTest, Float32CrossCompilerDeterminismTestFloatRepresentation, IntRepresentation,
    OneParamInput, TO_F32,
};

impl Float32CrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn get_bin_op_result_float_representation(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            runner = CommonWasmRunner0::<f32>::construct(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 16>, bytecode = <SmallVector<u8, 16>>::construct::<{ INLINE_SIZE_16 }>());
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, 5>, array<u8, 5>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            &ConstantInputs::<Float32CrossCompilerDeterminismTestFloatRepresentation>::get_param::<5>(lhs),
        );
        <SmallVector<u8, 16>>::insert_as::<array_0<u8, 1>, array_0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            *FLOAT_REPRESENTATION_TO_F32.p(),
        );
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, 5>, array<u8, 5>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            &ConstantInputs::<Float32CrossCompilerDeterminismTestFloatRepresentation>::get_param::<5>(rhs),
        );
        <SmallVector<u8, 16>>::insert_as::<array_0<u8, 1>, array_0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            *FLOAT_REPRESENTATION_TO_F32.p(),
        );
        <SmallVector<u8, 16>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 16>>::insert_as::<array_0<u8, 1>, array_0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            *FLOAT_REPRESENTATION_FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 16>, u8>(bytecode).to_u8_vector(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTestFloatRepresentation::to_float32(ConstantInputs::<
            Float32CrossCompilerDeterminismTestFloatRepresentation,
        >::call::<f32>(
            runner,
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(lhs),
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(rhs),
        ))
    }

    #[inline]
    pub unsafe fn get_bin_op_result_int_representation(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            runner = CommonWasmRunner0::<u32>::construct(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 16>, bytecode = <SmallVector<u8, 16>>::construct::<{ INLINE_SIZE_16 }>());
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, 6>, array<u8, 6>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            &ConstantInputs::<IntRepresentation>::get_param::<6>(lhs),
        );
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            TO_F32.p(),
        );
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, 6>, array<u8, 6>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            &ConstantInputs::<IntRepresentation>::get_param::<6>(rhs),
        );
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            TO_F32.p(),
        );
        <SmallVector<u8, 16>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 16>, u8>(bytecode).to_u8_vector(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        IntRepresentation::to_float32(ConstantInputs::<IntRepresentation>::call::<u32>(
            runner,
            IntRepresentation::from_float32(lhs),
            IntRepresentation::from_float32(rhs),
        ))
    }

    #[inline]
    pub unsafe fn get_un_op_result_float_representation_constant_inputs(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            runner = CommonWasmRunner0::<f32>::construct(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 10>, bytecode = <SmallVector<u8, 10>>::construct::<{ INLINE_SIZE_10 }>());
        <SmallVector<u8, 10>>::insert_as::<*const array<u8, 5>, array<u8, 5>>(
            bytecode,
            <SmallVector<u8, 10>>::end_mut(bytecode),
            &ConstantInputs::<Float32CrossCompilerDeterminismTestFloatRepresentation>::get_param::<5>(input),
        );
        <SmallVector<u8, 10>>::insert_as::<array_0<u8, 1>, array_0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end_mut(bytecode),
            *FLOAT_REPRESENTATION_TO_F32.p(),
        );
        <SmallVector<u8, 10>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 10>>::insert_as::<array_0<u8, 1>, array_0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end_mut(bytecode),
            *FLOAT_REPRESENTATION_FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 10>, u8>(bytecode).to_u8_vector(),
        );
        // Convert argument from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTestFloatRepresentation::to_float32(ConstantInputs::<
            Float32CrossCompilerDeterminismTestFloatRepresentation,
        >::call_common_wasm_runner_ref::<f32>(
            runner,
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(input),
        ))
    }

    #[inline]
    pub unsafe fn get_un_op_result_int_representation_constant_inputs(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            runner = CommonWasmRunner0::<u32>::construct(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 10>, bytecode = <SmallVector<u8, 10>>::construct::<{ INLINE_SIZE_10 }>());
        <SmallVector<u8, 10>>::insert_as::<*const array<u8, 6>, array<u8, 6>>(
            bytecode,
            <SmallVector<u8, 10>>::end_mut(bytecode),
            &ConstantInputs::<IntRepresentation>::get_param::<6>(input),
        );
        <SmallVector<u8, 10>>::insert_as::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end_mut(bytecode),
            TO_F32.p(),
        );
        <SmallVector<u8, 10>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 10>>::insert_as::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end_mut(bytecode),
            FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 10>, u8>(bytecode).to_u8_vector(),
        );
        // Convert argument from Float32, call Wasm, convert result to Float32.
        IntRepresentation::to_float32(ConstantInputs::<IntRepresentation>::call_common_wasm_runner_ref::<u32>(
            runner,
            IntRepresentation::from_float32(input),
        ))
    }

    #[inline]
    pub unsafe fn get_un_op_result_float_representation_one_param_input(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            runner = CommonWasmRunner::<f32, f32>::construct(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 10>, bytecode = <SmallVector<u8, 10>>::construct::<{ INLINE_SIZE_10 }>());
        <SmallVector<u8, 10>>::insert_as::<*const array<u8, 2>, array<u8, 2>>(
            bytecode,
            <SmallVector<u8, 10>>::end_mut(bytecode),
            &OneParamInput::<Float32CrossCompilerDeterminismTestFloatRepresentation>::get_param(input),
        );
        <SmallVector<u8, 10>>::insert_as::<array_0<u8, 1>, array_0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end_mut(bytecode),
            *FLOAT_REPRESENTATION_TO_F32.p(),
        );
        <SmallVector<u8, 10>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 10>>::insert_as::<array_0<u8, 1>, array_0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end_mut(bytecode),
            *FLOAT_REPRESENTATION_FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 10>, u8>(bytecode).to_u8_vector(),
        );
        // Convert argument from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTestFloatRepresentation::to_float32(OneParamInput::<
            Float32CrossCompilerDeterminismTestFloatRepresentation,
        >::call::<f32>(
            runner,
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(input),
        ))
    }

    #[inline]
    pub unsafe fn get_un_op_result_int_representation_one_param_input(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            runner = CommonWasmRunner::<u32, u32>::construct(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 10>, bytecode = <SmallVector<u8, 10>>::construct::<{ INLINE_SIZE_10 }>());
        <SmallVector<u8, 10>>::insert_as::<*const array<u8, 2>, array<u8, 2>>(
            bytecode,
            <SmallVector<u8, 10>>::end_mut(bytecode),
            &OneParamInput::<IntRepresentation>::get_param(input),
        );
        <SmallVector<u8, 10>>::insert_as::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end_mut(bytecode),
            TO_F32.p(),
        );
        <SmallVector<u8, 10>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 10>>::insert_as::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end_mut(bytecode),
            FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 10>, u8>(bytecode).to_u8_vector(),
        );
        // Convert argument from Float32, call Wasm, convert result to Float32.
        IntRepresentation::to_float32(OneParamInput::<IntRepresentation>::call::<u32>(
            runner,
            IntRepresentation::from_float32(input),
        ))
    }
}
