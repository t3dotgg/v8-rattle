// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc

use crate::lib::array::array;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::vector_of;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::wasm::wasm_run_utils::{CommonWasmRunner, CommonWasmRunner0, TestExecutionTier};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::{
    ConstantInputs, FLOAT_REPRESENTATION_FROM_F32, FLOAT_REPRESENTATION_TO_F32, FROM_F32,
    Float32CrossCompilerDeterminismTest, Float32CrossCompilerDeterminismTestFloatRepresentation, IntRepresentation,
    OneParamInput, TO_F32,
};
use rt::{Place as _, Ptr, Text as _};

impl Float32CrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn get_bin_op_result_float_representation(
        &self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(runner = CommonWasmRunner0::<f32>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        // Build the bytecode.
        rt::object!(SmallVector<u8, 16>, bytecode = <SmallVector<u8, 16>>::construct());
        bytecode.insert_as::<_, Ptr<array<u8, 5>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut ConstantInputs::<Float32CrossCompilerDeterminismTestFloatRepresentation>::get_param::<5>(lhs)),
        );
        bytecode.insert_as(bytecode.end_mut(), *FLOAT_REPRESENTATION_TO_F32.p());
        bytecode.insert_as::<_, Ptr<array<u8, 5>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut ConstantInputs::<Float32CrossCompilerDeterminismTestFloatRepresentation>::get_param::<5>(rhs)),
        );
        bytecode.insert_as(bytecode.end_mut(), *FLOAT_REPRESENTATION_TO_F32.p());
        bytecode.push_back(opcode as u8);
        bytecode.insert_as(bytecode.end_mut(), *FLOAT_REPRESENTATION_FROM_F32.p());
        // Compile.
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.build_vector(vector_of::<_, u8, SmallVector<u8, 16>>(bytecode).to_vector());
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTestFloatRepresentation::to_float32(ConstantInputs::<
            Float32CrossCompilerDeterminismTestFloatRepresentation,
        >::call(
            runner,
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(lhs),
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(rhs),
        ))
    }

    #[inline]
    pub unsafe fn get_bin_op_result_int_representation(
        &self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(runner = CommonWasmRunner0::<u32>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        // Build the bytecode.
        rt::object!(SmallVector<u8, 16>, bytecode = <SmallVector<u8, 16>>::construct());
        bytecode.insert_as::<_, Ptr<array<u8, 6>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut ConstantInputs::<IntRepresentation>::get_param::<6>(lhs)),
        );
        bytecode.insert_as::<_, Ptr<array<u8, 1>>, _>(bytecode.end_mut(), TO_F32.p());
        bytecode.insert_as::<_, Ptr<array<u8, 6>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut ConstantInputs::<IntRepresentation>::get_param::<6>(rhs)),
        );
        bytecode.insert_as::<_, Ptr<array<u8, 1>>, _>(bytecode.end_mut(), TO_F32.p());
        bytecode.push_back(opcode as u8);
        bytecode.insert_as::<_, Ptr<array<u8, 1>>, _>(bytecode.end_mut(), FROM_F32.p());
        // Compile.
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.build_vector(vector_of::<_, u8, SmallVector<u8, 16>>(bytecode).to_vector());
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        IntRepresentation::to_float32(ConstantInputs::<IntRepresentation>::call(
            runner,
            IntRepresentation::from_float32(lhs),
            IntRepresentation::from_float32(rhs),
        ))
    }

    #[inline]
    pub unsafe fn get_un_op_result_float_representation_constant_inputs(
        &self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(runner = CommonWasmRunner0::<f32>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        // Build the bytecode.
        rt::object!(SmallVector<u8, 10>, bytecode = <SmallVector<u8, 10>>::construct());
        bytecode.insert_as::<_, Ptr<array<u8, 5>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut ConstantInputs::<Float32CrossCompilerDeterminismTestFloatRepresentation>::get_param::<5>(
                input,
            )),
        );
        bytecode.insert_as(bytecode.end_mut(), *FLOAT_REPRESENTATION_TO_F32.p());
        bytecode.push_back(opcode as u8);
        bytecode.insert_as(bytecode.end_mut(), *FLOAT_REPRESENTATION_FROM_F32.p());
        // Compile.
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.build_vector(vector_of::<_, u8, SmallVector<u8, 10>>(bytecode).to_vector());
        // Convert argument from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTestFloatRepresentation::to_float32(ConstantInputs::<
            Float32CrossCompilerDeterminismTestFloatRepresentation,
        >::call_common_wasm_runner_ref(
            runner,
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(input),
        ))
    }

    #[inline]
    pub unsafe fn get_un_op_result_int_representation_constant_inputs(
        &self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(runner = CommonWasmRunner0::<u32>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        // Build the bytecode.
        rt::object!(SmallVector<u8, 10>, bytecode = <SmallVector<u8, 10>>::construct());
        bytecode.insert_as::<_, Ptr<array<u8, 6>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut ConstantInputs::<IntRepresentation>::get_param::<6>(input)),
        );
        bytecode.insert_as::<_, Ptr<array<u8, 1>>, _>(bytecode.end_mut(), TO_F32.p());
        bytecode.push_back(opcode as u8);
        bytecode.insert_as::<_, Ptr<array<u8, 1>>, _>(bytecode.end_mut(), FROM_F32.p());
        // Compile.
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.build_vector(vector_of::<_, u8, SmallVector<u8, 10>>(bytecode).to_vector());
        // Convert argument from Float32, call Wasm, convert result to Float32.
        IntRepresentation::to_float32(ConstantInputs::<IntRepresentation>::call_common_wasm_runner_ref(
            runner,
            IntRepresentation::from_float32(input),
        ))
    }

    #[inline]
    pub unsafe fn get_un_op_result_float_representation_one_param_input(
        &self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(runner = CommonWasmRunner::<f32, f32>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        // Build the bytecode.
        rt::object!(SmallVector<u8, 10>, bytecode = <SmallVector<u8, 10>>::construct());
        bytecode.insert_as::<_, Ptr<array<u8, 2>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut OneParamInput::<Float32CrossCompilerDeterminismTestFloatRepresentation>::get_param(input)),
        );
        bytecode.insert_as(bytecode.end_mut(), *FLOAT_REPRESENTATION_TO_F32.p());
        bytecode.push_back(opcode as u8);
        bytecode.insert_as(bytecode.end_mut(), *FLOAT_REPRESENTATION_FROM_F32.p());
        // Compile.
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.build_vector(vector_of::<_, u8, SmallVector<u8, 10>>(bytecode).to_vector());
        // Convert argument from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTestFloatRepresentation::to_float32(OneParamInput::<
            Float32CrossCompilerDeterminismTestFloatRepresentation,
        >::call(
            runner,
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(input),
        ))
    }

    #[inline]
    pub unsafe fn get_un_op_result_int_representation_one_param_input(
        &self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(runner = CommonWasmRunner::<u32, u32>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        // Build the bytecode.
        rt::object!(SmallVector<u8, 10>, bytecode = <SmallVector<u8, 10>>::construct());
        bytecode.insert_as::<_, Ptr<array<u8, 2>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut OneParamInput::<IntRepresentation>::get_param(input)),
        );
        bytecode.insert_as::<_, Ptr<array<u8, 1>>, _>(bytecode.end_mut(), TO_F32.p());
        bytecode.push_back(opcode as u8);
        bytecode.insert_as::<_, Ptr<array<u8, 1>>, _>(bytecode.end_mut(), FROM_F32.p());
        // Compile.
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.build_vector(vector_of::<_, u8, SmallVector<u8, 10>>(bytecode).to_vector());
        // Convert argument from Float32, call Wasm, convert result to Float32.
        IntRepresentation::to_float32(OneParamInput::<IntRepresentation>::call(
            runner,
            IntRepresentation::from_float32(input),
        ))
    }
}
