// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-simd-utils.cc, test/unittests/wasm/wasm-simd-utils.h

use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_8eaa9, __policy_storage};
use crate::lib::__math::abs::{abs, abs_f64, fabs};
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::unique_ptr::unique_ptr_WasmRevecVerifier;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i8_i32_424, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181,
    base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_d0d1d,
    base_CmpEQImpl_T_T_424_eb435,
};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::codegen::cpu_features::{AVX, AVX2, CpuFeatures};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::kSimd128Size;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OperationIterator};
use crate::src::compiler::turboshaft::operations::{
    Operation, OperationT, Simd256BinopOp, Simd256SplatOp, Simd256TernaryOp, Simd256UnaryOp, opcode,
};
use crate::src::compiler::turboshaft::wasm_revec_phase::WasmRevecVerifier;
use crate::src::copies::base::logging::{CmpEQImpl_isize_isize, CmpLEImpl_f32_f32, CmpLEImpl_f64_f64};
use crate::src::copies::lib::__math::traits::{signbit_void, signbit_void_f64};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::wasm::value_type::{kWasmI32, kWasmS128};
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, WasmOpcodes, kExprF16x8Splat, kExprF32x4Splat, kExprF64x2ReplaceLane, kExprF64x2Splat, kExprGlobalSet,
    kExprI16x8ExtractLaneS, kExprI16x8Splat, kExprI32Const, kExprI32x4Splat, kExprI64x2Splat, kExprI8x16ExtractLaneS,
    kExprI8x16Splat, kExprLocalGet, kExprLocalSet, kExprS128LoadMem, kExprS128StoreMem, kSimdPrefix,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::logging::{CmpEQImpl_f32_f32, CmpEQImpl_f64_f64};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::common::wasm::wasm_macro_gen::{ExtractPrefixedOpcodeBytes, LoadStoreOpcodeOf};
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_i32_f32_f32, CommonWasmRunner_i32_f64_f64, CommonWasmRunner_i32_i16_i16,
    CommonWasmRunner_i32_i32_i32, CommonWasmRunner_i32_i32_i32_i32, CommonWasmRunner_i32_i8_i8,
    CommonWasmRunner_i32_isize_isize, CommonWasmRunner_i32_u16_u16, CommonWasmRunner_i32_u8_u8, IsSameNan,
    IsSameNan_f64, IsSameNan_u16, TestExecutionTier, TestingModuleBuilder, WasmRunnerBase, test_execution_tier,
    wasm_CommonWasmRunner_ed68f,
};
use crate::test_::shared::copies::src::base::logging::CmpGEImpl_f64_f64;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_b91c;
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_f64_isize, CmpEQImpl_i16_i16, CmpEQImpl_i16_i32, CmpGEImpl_f32_f32,
};
use crate::test_::unittests::copies::src::base::numerics::safe_conversions::{
    saturated_cast_i16_SaturationDefaultLimits_i32, saturated_cast_i8_SaturationDefaultLimits_i16,
    saturated_cast_u16_SaturationDefaultLimits_i32, saturated_cast_u8_SaturationDefaultLimits_i16,
};
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner_i32_f32_f32, WasmRunner_i32_f64_f64, WasmRunner_i32_i16_i16,
    WasmRunner_i32_i32_i32, WasmRunner_i32_i32_i32_i32, WasmRunner_i32_i8_i8, WasmRunner_i32_isize_isize,
    WasmRunner_i32_u16_u16, WasmRunner_i32_u8_u8, wasm_WasmRunner_97b6d,
};
use crate::third_party::fp16::src::include::fp16::fp16::{fp16_ieee_from_fp32_value, fp16_ieee_to_fp32_value};

pub unsafe fn RunI8x16UnOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i8) -> i8>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    let range_1 = ValueHelper::int8_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            x as i32,
        );
        let expected: i8 = rt::known(expected_op)(x);
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..16i32 {
            let _cmp = base_CmpEQImpl_T_T_424_d0d1d(
                expected,
                *__Cr_array_b7f31::<i8, 16>::op_index(&mut Simd128::to_i8x16(&raw const actual), i as usize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == actual.to_i8x16()[i]");
        }
    }
}

pub unsafe fn RunI8x16BinOpTest_i8_fn(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i8, i8) -> i8>,
) {
    rt::local!(r, WasmRunner_i32_i8_i8);
    WasmRunner_i32_i8_i8::wasm_ctor_TestExecutionTier_91_762a6(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    let range_1 = ValueHelper::GetVector_i8();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i8();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunner_i32_i8_i8::Call(r as *mut CommonWasmRunner_i32_i8_i8, x, y);
            let expected: i8 = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..16i32 {
                let _cmp = base_CmpEQImpl_T_T_424_d0d1d(
                    expected,
                    *__Cr_array_b7f31::<i8, 16>::op_index(&mut Simd128::to_i8x16(&raw const actual), i as usize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected == static_cast<T>(actual.to_i8x16()[i])");
            }
        }
    }
}

pub unsafe fn RunI8x16BinOpTest_u8_fn(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(u8, u8) -> u8>,
) {
    rt::local!(r, WasmRunner_i32_u8_u8);
    WasmRunner_i32_u8_u8::wasm_ctor_TestExecutionTier_91_cb753(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    let range_1 = ValueHelper::GetVector_u8();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_u8();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunner_i32_u8_u8::Call_u8_u8(r as *mut CommonWasmRunner_i32_u8_u8, x, y);
            let expected: u8 = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..16i32 {
                let _cmp = base_CmpEQImpl_T_T_424_16181(
                    expected,
                    *__Cr_array_b7f31::<i8, 16>::op_index(&mut Simd128::to_i8x16(&raw const actual), i as usize) as u8,
                );
                rt::check!(_cmp, V8_Fatal, c"expected == static_cast<T>(actual.to_i8x16()[i])");
            }
        }
    }
}

pub unsafe fn RunI8x16ShiftOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i8, i32) -> i8>,
) {
    // Intentionally shift by 8, should be no-op.
    let mut shift: i32 = 1;
    while shift <= 8 {
        {
            rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
            wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, execution_tier);
            let _r = rt::guard(r);
            let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                1,
                address_type::kI32,
            );
            let g_imm = TestingModuleBuilder::AddGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                kWasmS128.to_ValueType(),
            );
            let g_mem = TestingModuleBuilder::AddGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                kWasmS128.to_ValueType(),
            );
            let value: u8 = 0;
            let simd = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
            // Shift using an immediate, and shift using a value loaded from memory.
            WasmRunnerBase::Build_initializer_list_const_u8(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprLocalGet as u8,
                        value,
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        kExprLocalSet as u8,
                        simd,
                        kExprLocalGet as u8,
                        simd,
                        kExprI32Const as u8,
                        ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((shift >> 28) & ((1 << 7) - 1)) as u8,
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        kExprGlobalSet as u8,
                        0u8,
                        kExprLocalGet as u8,
                        simd,
                        kExprI32Const as u8,
                        (0i32 & ((1 << 7) - 1)) as u8,
                        LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                        0u8,
                        0u8,
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        kExprGlobalSet as u8,
                        1u8,
                        kExprI32Const as u8,
                        (1i32 & ((1 << 7) - 1)) as u8,
                    ] as *const [u8; 34] as *const u8,
                    __size_: 34,
                },
            );
            TestingModuleBuilder::WriteMemory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                shift,
            );
            let range_1 = ValueHelper::int8_vector();
            for x in rt::values(range_1.begin(), range_1.end()) {
                wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
                    r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
                    x as i32,
                );
                let expected: i8 = rt::known(expected_op)(x, shift);
                let actual_imm = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_imm,
                ));
                let actual_mem = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_mem,
                ));
                for i in 0..16i32 {
                    let _cmp = base_CmpEQImpl_T_T_424_d0d1d(
                        expected,
                        *__Cr_array_b7f31::<i8, 16>::op_index(
                            &mut Simd128::to_i8x16(&raw const actual_imm),
                            i as usize,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expected == actual_imm.to_i8x16()[i]");
                    let _cmp = base_CmpEQImpl_T_T_424_d0d1d(
                        expected,
                        *__Cr_array_b7f31::<i8, 16>::op_index(
                            &mut Simd128::to_i8x16(&raw const actual_mem),
                            i as usize,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expected == actual_mem.to_i8x16()[i]");
                }
            }
        }
        shift = shift.wrapping_add(1);
    }
}

pub unsafe fn RunI8x16MixedRelationalOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i8, i8) -> i8>,
) {
    rt::local!(r, WasmRunner_i32_i32_i32);
    WasmRunner_i32_i32_i32::wasm_ctor_TestExecutionTier_91_dde95(r, execution_tier);
    let _r = rt::guard(r);
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp3 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp3,
                kExprLocalGet as u8,
                temp3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16ExtractLaneS) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16ExtractLaneS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
            ] as *const [u8; 29] as *const u8,
            __size_: 29,
        },
    );
    let _cmp = CmpEQImpl_i8_i32_424(
        rt::known(expected_op)(-1, -1),
        CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0xff, 0x7fff),
    );
    rt::check!(_cmp, V8_Fatal, c"expected_op(0xff, static_cast<uint8_t>(0x7fff)) == r.Call(0xff, 0x7fff)");
    let _cmp = CmpEQImpl_i8_i32_424(
        rt::known(expected_op)(-2, -1),
        CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0xfe, 0x7fff),
    );
    rt::check!(_cmp, V8_Fatal, c"expected_op(0xfe, static_cast<uint8_t>(0x7fff)) == r.Call(0xfe, 0x7fff)");
    let _cmp = CmpEQImpl_i8_i32_424(
        rt::known(expected_op)(-1, -2),
        CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0xff, 0x7ffe),
    );
    rt::check!(_cmp, V8_Fatal, c"expected_op(0xff, static_cast<uint8_t>(0x7ffe)) == r.Call(0xff, 0x7ffe)");
}

pub unsafe fn RunI16x8UnOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i16) -> i16>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    let range_1 = ValueHelper::int16_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            x as i32,
        );
        let expected: i16 = rt::known(expected_op)(x);
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..8i32 {
            let _cmp = CmpEQImpl_i16_i16(
                expected,
                *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == actual.to_i16x8()[i]");
        }
    }
}

pub unsafe fn RunI16x8BinOpTest_i16_fn(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i16, i16) -> i16>,
) {
    rt::local!(r, WasmRunner_i32_i16_i16);
    WasmRunner_i32_i16_i16::wasm_ctor_TestExecutionTier_91_efcd1(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    let range_1 = ValueHelper::GetVector_i16();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunner_i32_i16_i16::Call_i16_i16(r as *mut CommonWasmRunner_i32_i16_i16, x, y);
            let expected: i16 = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..8i32 {
                let _cmp = CmpEQImpl_i16_i16(
                    expected,
                    *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected == static_cast<T>(actual.to_i16x8()[i])");
            }
        }
    }
}

pub unsafe fn RunI16x8BinOpTest_u16_fn(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> u16>,
) {
    rt::local!(r, WasmRunner_i32_u16_u16);
    WasmRunner_i32_u16_u16::wasm_ctor_TestExecutionTier_91_0d02f(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    let range_1 = ValueHelper::GetVector_u16();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_u16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunner_i32_u16_u16::Call_u16_u16(r as *mut CommonWasmRunner_i32_u16_u16, x, y);
            let expected: u16 = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..8i32 {
                let _cmp = base_CmpEQImpl_T_T_424_eb435(
                    expected,
                    *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16,
                );
                rt::check!(_cmp, V8_Fatal, c"expected == static_cast<T>(actual.to_i16x8()[i])");
            }
        }
    }
}

pub unsafe fn RunI16x8ShiftOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i16, i32) -> i16>,
) {
    // Intentionally shift by 16, should be no-op.
    let mut shift: i32 = 1;
    while shift <= 16 {
        {
            rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
            wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, execution_tier);
            let _r = rt::guard(r);
            let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                1,
                address_type::kI32,
            );
            let g_imm = TestingModuleBuilder::AddGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                kWasmS128.to_ValueType(),
            );
            let g_mem = TestingModuleBuilder::AddGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                kWasmS128.to_ValueType(),
            );
            let value: u8 = 0;
            let simd = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
            // Shift using an immediate, and shift using a value loaded from memory.
            WasmRunnerBase::Build_initializer_list_const_u8(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprLocalGet as u8,
                        value,
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        kExprLocalSet as u8,
                        simd,
                        kExprLocalGet as u8,
                        simd,
                        kExprI32Const as u8,
                        ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((shift >> 28) & ((1 << 7) - 1)) as u8,
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        kExprGlobalSet as u8,
                        0u8,
                        kExprLocalGet as u8,
                        simd,
                        kExprI32Const as u8,
                        (0i32 & ((1 << 7) - 1)) as u8,
                        LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                        0u8,
                        0u8,
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        kExprGlobalSet as u8,
                        1u8,
                        kExprI32Const as u8,
                        (1i32 & ((1 << 7) - 1)) as u8,
                    ] as *const [u8; 34] as *const u8,
                    __size_: 34,
                },
            );
            TestingModuleBuilder::WriteMemory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                shift,
            );
            let range_1 = ValueHelper::int16_vector();
            for x in rt::values(range_1.begin(), range_1.end()) {
                wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
                    r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
                    x as i32,
                );
                let expected: i16 = rt::known(expected_op)(x, shift);
                let actual_imm = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_imm,
                ));
                let actual_mem = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_mem,
                ));
                for i in 0..8i32 {
                    let _cmp = CmpEQImpl_i16_i16(
                        expected,
                        *__Cr_array_b7f31::<i16, 8>::op_index(
                            &mut Simd128::to_i16x8(&raw const actual_imm),
                            i as usize,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expected == actual_imm.to_i16x8()[i]");
                    let _cmp = CmpEQImpl_i16_i16(
                        expected,
                        *__Cr_array_b7f31::<i16, 8>::op_index(
                            &mut Simd128::to_i16x8(&raw const actual_mem),
                            i as usize,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expected == actual_mem.to_i16x8()[i]");
                }
            }
        }
        shift = shift.wrapping_add(1);
    }
}

pub unsafe fn RunI16x8MixedRelationalOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i16, i16) -> i16>,
) {
    rt::local!(r, WasmRunner_i32_i32_i32);
    WasmRunner_i32_i32_i32::wasm_ctor_TestExecutionTier_91_dde95(r, execution_tier);
    let _r = rt::guard(r);
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp3 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp3,
                kExprLocalGet as u8,
                temp3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8ExtractLaneS) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8ExtractLaneS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
            ] as *const [u8; 29] as *const u8,
            __size_: 29,
        },
    );
    let _cmp = CmpEQImpl_i16_i32(
        rt::known(expected_op)(-1, -1),
        CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(
            r as *mut CommonWasmRunner_i32_i32_i32,
            0xffff,
            0x7fffffff,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"expected_op(0xffff, static_cast<uint16_t>(0x7fffffff)) == r.Call(0xffff, 0x7fffffff)");
    let _cmp = CmpEQImpl_i16_i32(
        rt::known(expected_op)(-257, -1),
        CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(
            r as *mut CommonWasmRunner_i32_i32_i32,
            0xfeff,
            0x7fffffff,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"expected_op(0xfeff, static_cast<uint16_t>(0x7fffffff)) == r.Call(0xfeff, 0x7fffffff)");
    let _cmp = CmpEQImpl_i16_i32(
        rt::known(expected_op)(-1, -257),
        CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(
            r as *mut CommonWasmRunner_i32_i32_i32,
            0xffff,
            0x7ffffeff,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"expected_op(0xffff, static_cast<uint16_t>(0x7ffffeff)) == r.Call(0xffff, 0x7ffffeff)");
}

pub unsafe fn RunI32x4UnOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i32) -> i32>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    let range_1 = ValueHelper::int32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            x,
        );
        let expected: i32 = rt::known(expected_op)(x);
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..4i32 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                expected,
                *__Cr_array_b7f31::<i32, 4>::op_index(&mut Simd128::to_i32x4(&raw const actual), i as usize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == actual.to_i32x4()[i]");
        }
    }
}

pub unsafe fn RunI32x4BinOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i32, i32) -> i32>,
) {
    rt::local!(r, WasmRunner_i32_i32_i32);
    WasmRunner_i32_i32_i32::wasm_ctor_TestExecutionTier_91_dde95(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    let range_1 = ValueHelper::int32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, x, y);
            let expected: i32 = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..4i32 {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expected,
                    *__Cr_array_b7f31::<i32, 4>::op_index(&mut Simd128::to_i32x4(&raw const actual), i as usize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected == actual.to_i32x4()[i]");
            }
        }
    }
}

pub unsafe fn RunI32x4ShiftOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i32, i32) -> i32>,
) {
    // Intentionally shift by 32, should be no-op.
    let mut shift: i32 = 1;
    while shift <= 32 {
        {
            rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
            wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, execution_tier);
            let _r = rt::guard(r);
            let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                1,
                address_type::kI32,
            );
            let g_imm = TestingModuleBuilder::AddGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                kWasmS128.to_ValueType(),
            );
            let g_mem = TestingModuleBuilder::AddGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                kWasmS128.to_ValueType(),
            );
            let value: u8 = 0;
            let simd = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
            // Shift using an immediate, and shift using a value loaded from memory.
            WasmRunnerBase::Build_initializer_list_const_u8(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprLocalGet as u8,
                        value,
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        kExprLocalSet as u8,
                        simd,
                        kExprLocalGet as u8,
                        simd,
                        kExprI32Const as u8,
                        ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((shift >> 28) & ((1 << 7) - 1)) as u8,
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        kExprGlobalSet as u8,
                        0u8,
                        kExprLocalGet as u8,
                        simd,
                        kExprI32Const as u8,
                        (0i32 & ((1 << 7) - 1)) as u8,
                        LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                        0u8,
                        0u8,
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        kExprGlobalSet as u8,
                        1u8,
                        kExprI32Const as u8,
                        (1i32 & ((1 << 7) - 1)) as u8,
                    ] as *const [u8; 34] as *const u8,
                    __size_: 34,
                },
            );
            TestingModuleBuilder::WriteMemory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                shift,
            );
            let range_1 = ValueHelper::int32_vector();
            for x in rt::values(range_1.begin(), range_1.end()) {
                wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
                    r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
                    x,
                );
                let expected: i32 = rt::known(expected_op)(x, shift);
                let actual_imm = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_imm,
                ));
                let actual_mem = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_mem,
                ));
                for i in 0..4i32 {
                    let _cmp = base_CmpEQImpl_T_T_424_52daf(
                        expected,
                        *__Cr_array_b7f31::<i32, 4>::op_index(
                            &mut Simd128::to_i32x4(&raw const actual_imm),
                            i as usize,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expected == actual_imm.to_i32x4()[i]");
                    let _cmp = base_CmpEQImpl_T_T_424_52daf(
                        expected,
                        *__Cr_array_b7f31::<i32, 4>::op_index(
                            &mut Simd128::to_i32x4(&raw const actual_mem),
                            i as usize,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expected == actual_mem.to_i32x4()[i]");
                }
            }
        }
        shift = shift.wrapping_add(1);
    }
}

pub unsafe fn RunI64x2UnOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(isize) -> isize>,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, isize>);
    wasm_WasmRunner_97b6d::<i32, isize>::wasm_ctor_TestExecutionTier_91_634b6(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        wasm_CommonWasmRunner_ed68f::<i32, isize>::wasm_Call_isize_0e6ca(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, isize>,
            x,
        );
        let expected: isize = rt::known(expected_op)(x);
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..2i32 {
            let _cmp = CmpEQImpl_isize_isize(
                expected,
                *__Cr_array_b7f31::<isize, 2>::op_index(&mut Simd128::to_i64x2(&raw const actual), i as usize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == actual.to_i64x2()[i]");
        }
    }
}

pub unsafe fn RunI64x2BinOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(isize, isize) -> isize>,
) {
    rt::local!(r, WasmRunner_i32_isize_isize);
    WasmRunner_i32_isize_isize::wasm_ctor_TestExecutionTier_91_6d35c(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    let range_1 = ValueHelper::int64_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunner_i32_isize_isize::wasm_Call_isize_isize_97911(
                r as *mut CommonWasmRunner_i32_isize_isize,
                x,
                y,
            );
            let expected: isize = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..2i32 {
                let _cmp = CmpEQImpl_isize_isize(
                    expected,
                    *__Cr_array_b7f31::<isize, 2>::op_index(&mut Simd128::to_i64x2(&raw const actual), i as usize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected == actual.to_i64x2()[i]");
            }
        }
    }
}

pub unsafe fn RunI64x2ShiftOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(isize, i32) -> isize>,
) {
    // Intentionally shift by 64, should be no-op.
    let mut shift: i32 = 1;
    while shift <= 64 {
        {
            rt::local!(r, wasm_WasmRunner_97b6d<i32, isize>);
            wasm_WasmRunner_97b6d::<i32, isize>::wasm_ctor_TestExecutionTier_91_634b6(r, execution_tier);
            let _r = rt::guard(r);
            let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                1,
                address_type::kI32,
            );
            let g_imm = TestingModuleBuilder::AddGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                kWasmS128.to_ValueType(),
            );
            let g_mem = TestingModuleBuilder::AddGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                kWasmS128.to_ValueType(),
            );
            let value: u8 = 0;
            let simd = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
            // Shift using an immediate, and shift using a value loaded from memory.
            WasmRunnerBase::Build_initializer_list_const_u8(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprLocalGet as u8,
                        value,
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprI64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprI64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        kExprLocalSet as u8,
                        simd,
                        kExprLocalGet as u8,
                        simd,
                        kExprI32Const as u8,
                        ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((shift >> 28) & ((1 << 7) - 1)) as u8,
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        kExprGlobalSet as u8,
                        0u8,
                        kExprLocalGet as u8,
                        simd,
                        kExprI32Const as u8,
                        (0i32 & ((1 << 7) - 1)) as u8,
                        LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                        0u8,
                        0u8,
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        kExprGlobalSet as u8,
                        1u8,
                        kExprI32Const as u8,
                        (1i32 & ((1 << 7) - 1)) as u8,
                    ] as *const [u8; 34] as *const u8,
                    __size_: 34,
                },
            );
            TestingModuleBuilder::WriteMemory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                shift,
            );
            let range_1 = ValueHelper::int64_vector();
            for x in rt::values(range_1.begin(), range_1.end()) {
                wasm_CommonWasmRunner_ed68f::<i32, isize>::wasm_Call_isize_0e6ca(
                    r as *mut wasm_CommonWasmRunner_ed68f<i32, isize>,
                    x,
                );
                let expected: isize = rt::known(expected_op)(x, shift);
                let actual_imm = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_imm,
                ));
                let actual_mem = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_mem,
                ));
                for i in 0..2i32 {
                    let _cmp = CmpEQImpl_isize_isize(
                        expected,
                        *__Cr_array_b7f31::<isize, 2>::op_index(
                            &mut Simd128::to_i64x2(&raw const actual_imm),
                            i as usize,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expected == actual_imm.to_i64x2()[i]");
                    let _cmp = CmpEQImpl_isize_isize(
                        expected,
                        *__Cr_array_b7f31::<isize, 2>::op_index(
                            &mut Simd128::to_i64x2(&raw const actual_mem),
                            i as usize,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expected == actual_mem.to_i64x2()[i]");
                }
            }
        }
        shift = shift.wrapping_add(1);
    }
}

pub unsafe fn IsCanonical_u16(actual: u16) -> bool {
    // Canonical NaN has quiet bit and no payload.
    isnan(actual) && (actual & 0xFE00) == actual
}

pub unsafe fn isnan(f: u16) -> bool { (f & 0x7C00) == 0x7C00 && (f & 0x03FF) != 0 }

pub unsafe fn CheckFloat16LaneResult(x: f32, y: f32, expected: u16, actual: u16, exact: bool) {
    CheckFloat16LaneResult_f32(x, y, y, expected, actual, exact);
}

pub unsafe fn CheckFloat16LaneResult_f32(x: f32, y: f32, z: f32, expected: u16, actual: u16, exact: bool) {
    if isnan(expected) {
        rt::check!(isnan(actual), V8_Fatal, c"isnan(actual)");
        if crate::lib::__math::traits::isnan(x) && IsSameNan_u16(fp16_ieee_from_fp32_value(x), actual) {
            return;
        }
        if crate::lib::__math::traits::isnan(y) && IsSameNan_u16(fp16_ieee_from_fp32_value(y), actual) {
            return;
        }
        if crate::lib::__math::traits::isnan(z) && IsSameNan_u16(fp16_ieee_from_fp32_value(z), actual) {
            return;
        }
        if IsSameNan_u16(expected, actual) {
            return;
        }
        if IsCanonical_u16(actual) {
            return;
        }
        // This is expected to assert; it's useful for debugging.
        let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, actual);
        rt::check!(_cmp, V8_Fatal, c"expected == actual");
    } else {
        if exact {
            let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, actual);
            rt::check!(_cmp, V8_Fatal, c"expected == actual");
            return;
        }
        // Otherwise, perform an approximate equality test. First check for
        // equality to handle +/-Infinity where approximate equality doesn't work.
        if expected == actual {
            return;
        }
        // 1% error allows all platforms to pass easily.
        let kApproximationError: f32 = 0.01;
        let f32_expected = fp16_ieee_to_fp32_value(expected);
        let f32_actual = fp16_ieee_to_fp32_value(actual);
        let abs_error = abs(f32_expected) * kApproximationError;
        let min = f32_expected - abs_error;
        let max = f32_expected + abs_error;
        let _cmp = CmpLEImpl_f32_f32(min, f32_actual);
        rt::check!(_cmp, V8_Fatal, c"min <= f32_actual");
        let _cmp = CmpGEImpl_f32_f32(max, f32_actual);
        rt::check!(_cmp, V8_Fatal, c"max >= f32_actual");
    }
}

pub unsafe fn RunF16x8UnOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(u16) -> u16>,
    exact: bool,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f32>);
    wasm_WasmRunner_97b6d::<i32, f32>::wasm_ctor_TestExecutionTier_91_e7d5e(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f32>(x) {
            continue;
        }
        // Extreme values have larger errors so skip them for approximation tests.
        if !exact && IsExtreme(x) {
            continue;
        }
        let expected: u16 = rt::known(expected_op)(fp16_ieee_from_fp32_value(x));
        if !PlatformCanRepresent::<u16>(expected) {
            continue;
        }
        wasm_CommonWasmRunner_ed68f::<i32, f32>::wasm_Call_f32_e05ee(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, f32>,
            x,
        );
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..8i32 {
            let actual_lane =
                *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            CheckFloat16LaneResult(x, x, expected, actual_lane, exact);
        }
    }
}

pub unsafe fn RunF16x8BinOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> u16>,
) {
    rt::local!(r, WasmRunner_i32_f32_f32);
    WasmRunner_i32_f32_f32::wasm_ctor_TestExecutionTier_91_e38a4(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f32>(x) {
            continue;
        }
        let range_2 = ValueHelper::float32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !PlatformCanRepresent::<f32>(y) {
                continue;
            }
            let expected: u16 = rt::known(expected_op)(fp16_ieee_from_fp32_value(x), fp16_ieee_from_fp32_value(y));
            if !PlatformCanRepresent::<u16>(expected) {
                continue;
            }
            CommonWasmRunner_i32_f32_f32::wasm_Call_f32_f32_8a1dd(r as *mut CommonWasmRunner_i32_f32_f32, x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..8i32 {
                let actual_lane =
                    *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
                // exact
                CheckFloat16LaneResult(x, y, expected, actual_lane, true);
            }
        }
    }
}

pub unsafe fn RunF16x8CompareOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> i16>,
) {
    rt::local!(r, WasmRunner_i32_f32_f32);
    WasmRunner_i32_f32_f32::wasm_ctor_TestExecutionTier_91_e38a4(r, execution_tier);
    let _r = rt::guard(r);
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f32>(x) {
            continue;
        }
        let range_2 = ValueHelper::float32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !PlatformCanRepresent::<f32>(y) {
                continue;
            }
            let diff = x - y; // Model comparison as subtraction.
            if !PlatformCanRepresent::<f32>(diff) {
                continue;
            }
            CommonWasmRunner_i32_f32_f32::wasm_Call_f32_f32_8a1dd(r as *mut CommonWasmRunner_i32_f32_f32, x, y);
            let expected: i16 = rt::known(expected_op)(fp16_ieee_from_fp32_value(x), fp16_ieee_from_fp32_value(y));
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..8i32 {
                let _cmp = CmpEQImpl_i16_i16(
                    expected,
                    *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected == actual.to_i16x8()[i]");
            }
        }
    }
}

/// Returns true for very small and very large numbers. We skip these test
/// values for the approximation instructions, which don't work at the extremes.
pub unsafe fn IsExtreme(x: f32) -> bool {
    let abs_x = fabs(x);
    let kSmallFloatThreshold: f32 = 1.0e-32;
    let kLargeFloatThreshold: f32 = 1.0e32;
    // 0 or -0 are fine.
    abs_x != 0.0 && (abs_x < kSmallFloatThreshold || abs_x > kLargeFloatThreshold)
}

pub unsafe fn IsCanonical(actual: f32) -> bool {
    let actual_bits = base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const actual);
    // Canonical NaN has quiet bit and no payload.
    (actual_bits & 0xFFC00000) == actual_bits
}

pub unsafe fn CheckFloatResult(x: f32, y: f32, expected: f32, actual: f32, exact: bool) {
    if crate::lib::__math::traits::isnan(expected) {
        rt::check!(crate::lib::__math::traits::isnan(actual), V8_Fatal, c"std::isnan(actual)");
        if crate::lib::__math::traits::isnan(x) && IsSameNan(x, actual) {
            return;
        }
        if crate::lib::__math::traits::isnan(y) && IsSameNan(y, actual) {
            return;
        }
        if IsSameNan(expected, actual) {
            return;
        }
        if IsCanonical(actual) {
            return;
        }
        // This is expected to assert; it's useful for debugging.
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const expected),
            base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const actual),
        );
        rt::check!(_cmp, V8_Fatal, c"base::bit_cast<uint32_t>(expected) == base::bit_cast<uint32_t>(actual)");
    } else {
        if exact {
            let _cmp = CmpEQImpl_f32_f32(expected, actual);
            rt::check!(_cmp, V8_Fatal, c"expected == actual");
            // The sign of 0's must match.
            let _cmp = CmpEQImpl_bool_bool(signbit_void(expected), signbit_void(actual));
            rt::check!(_cmp, V8_Fatal, c"std::signbit(expected) == std::signbit(actual)");
            return;
        }
        // Otherwise, perform an approximate equality test. First check for
        // equality to handle +/-Infinity where approximate equality doesn't work.
        if expected == actual {
            return;
        }
        // 1% error allows all platforms to pass easily.
        let kApproximationError: f32 = 0.01;
        let abs_error = abs(expected) * kApproximationError;
        let min = expected - abs_error;
        let max = expected + abs_error;
        let _cmp = CmpLEImpl_f32_f32(min, actual);
        rt::check!(_cmp, V8_Fatal, c"min <= actual");
        let _cmp = CmpGEImpl_f32_f32(max, actual);
        rt::check!(_cmp, V8_Fatal, c"max >= actual");
    }
}

pub unsafe fn RunF32x4UnOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f32) -> f32>,
    exact: bool,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f32>);
    wasm_WasmRunner_97b6d::<i32, f32>::wasm_ctor_TestExecutionTier_91_e7d5e(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f32>(x) {
            continue;
        }
        // Extreme values have larger errors so skip them for approximation tests.
        if !exact && IsExtreme(x) {
            continue;
        }
        let expected: f32 = rt::known(expected_op)(x);
        if !PlatformCanRepresent::<f32>(expected) {
            continue;
        }
        wasm_CommonWasmRunner_ed68f::<i32, f32>::wasm_Call_f32_e05ee(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, f32>,
            x,
        );
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..4i32 {
            let actual_lane =
                *__Cr_array_b7f31::<f32, 4>::op_index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
            CheckFloatResult(x, x, expected, actual_lane, exact);
        }
    }
    let mut f: usize = 0;
    while f < rt::len(nan_test_array.p()) {
        'next: {
            let x = base_bit_cast_T_144_2b5b3::<u32, f32>((nan_test_array.p() as *const u32).add(f));
            if !PlatformCanRepresent::<f32>(x) {
                break 'next;
            }
            // Extreme values have larger errors so skip them for approximation tests.
            if !exact && IsExtreme(x) {
                break 'next;
            }
            let expected: f32 = rt::known(expected_op)(x);
            if !PlatformCanRepresent::<f32>(expected) {
                break 'next;
            }
            wasm_CommonWasmRunner_ed68f::<i32, f32>::wasm_Call_f32_e05ee(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, f32>,
                x,
            );
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..4i32 {
                let actual_lane =
                    *__Cr_array_b7f31::<f32, 4>::op_index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
                CheckFloatResult(x, x, expected, actual_lane, exact);
            }
        }
        f = f.wrapping_add(1);
    }
}

/// Relaxed-simd operations are deterministic only for some range of values.
/// Exclude those from being tested. Currently this is only used for f32x4, f64x2
/// relaxed min and max.
pub unsafe fn ShouldSkipTestingConstants_f64(opcode: WasmOpcode, lhs: f64, rhs: f64) -> bool {
    let has_nan = isnan_f64(lhs) || isnan_f64(rhs);
    let zeroes_of_opposite_signs = lhs == 0.0 && rhs == 0.0 && signbit_void_f64(lhs) != signbit_void_f64(rhs);
    WasmOpcodes::IsRelaxedSimdOpcode(opcode) && (has_nan || zeroes_of_opposite_signs)
}

pub unsafe fn ShouldSkipTestingConstants_f32(opcode: WasmOpcode, lhs: f32, rhs: f32) -> bool {
    let has_nan = crate::lib::__math::traits::isnan(lhs) || crate::lib::__math::traits::isnan(rhs);
    let zeroes_of_opposite_signs = lhs == 0.0 && rhs == 0.0 && signbit_void(lhs) != signbit_void(rhs);
    WasmOpcodes::IsRelaxedSimdOpcode(opcode) && (has_nan || zeroes_of_opposite_signs)
}

pub unsafe fn RunF32x4BinOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f32, f32) -> f32>,
) {
    rt::local!(r, WasmRunner_i32_f32_f32);
    WasmRunner_i32_f32_f32::wasm_ctor_TestExecutionTier_91_e38a4(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f32>(x) {
            continue;
        }
        let range_2 = ValueHelper::float32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !PlatformCanRepresent::<f32>(y) {
                continue;
            }
            if ShouldSkipTestingConstants_f32(opcode, x, y) {
                continue;
            }
            let expected: f32 = rt::known(expected_op)(x, y);
            if !PlatformCanRepresent::<f32>(expected) {
                continue;
            }
            CommonWasmRunner_i32_f32_f32::wasm_Call_f32_f32_8a1dd(r as *mut CommonWasmRunner_i32_f32_f32, x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..4i32 {
                let actual_lane =
                    *__Cr_array_b7f31::<f32, 4>::op_index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
                // exact
                CheckFloatResult(x, y, expected, actual_lane, true);
            }
        }
    }
    let mut f: usize = 0;
    while f < rt::len(nan_test_array.p()) {
        'next: {
            let x = base_bit_cast_T_144_2b5b3::<u32, f32>((nan_test_array.p() as *const u32).add(f));
            if !PlatformCanRepresent::<f32>(x) {
                break 'next;
            }
            let mut j: usize = 0;
            while j < rt::len(nan_test_array.p()) {
                'next2: {
                    let y = base_bit_cast_T_144_2b5b3::<u32, f32>((nan_test_array.p() as *const u32).add(j));
                    if !PlatformCanRepresent::<f32>(y) {
                        break 'next2;
                    }
                    if ShouldSkipTestingConstants_f32(opcode, x, y) {
                        break 'next2;
                    }
                    let expected: f32 = rt::known(expected_op)(x, y);
                    if !PlatformCanRepresent::<f32>(expected) {
                        break 'next2;
                    }
                    CommonWasmRunner_i32_f32_f32::wasm_Call_f32_f32_8a1dd(r as *mut CommonWasmRunner_i32_f32_f32, x, y);
                    let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                        g,
                    ));
                    for i in 0..4i32 {
                        let actual_lane = *__Cr_array_b7f31::<f32, 4>::op_index(
                            &mut Simd128::to_f32x4(&raw const actual),
                            i as usize,
                        );
                        // exact
                        CheckFloatResult(x, y, expected, actual_lane, true);
                    }
                }
                j = j.wrapping_add(1);
            }
        }
        f = f.wrapping_add(1);
    }
}

pub unsafe fn RunF32x4CompareOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f32, f32) -> i32>,
) {
    rt::local!(r, WasmRunner_i32_f32_f32);
    WasmRunner_i32_f32_f32::wasm_ctor_TestExecutionTier_91_e38a4(r, execution_tier);
    let _r = rt::guard(r);
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f32>(x) {
            continue;
        }
        let range_2 = ValueHelper::float32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !PlatformCanRepresent::<f32>(y) {
                continue;
            }
            let diff = x - y; // Model comparison as subtraction.
            if !PlatformCanRepresent::<f32>(diff) {
                continue;
            }
            CommonWasmRunner_i32_f32_f32::wasm_Call_f32_f32_8a1dd(r as *mut CommonWasmRunner_i32_f32_f32, x, y);
            let expected: i32 = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..4i32 {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expected,
                    *__Cr_array_b7f31::<i32, 4>::op_index(&mut Simd128::to_i32x4(&raw const actual), i as usize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected == actual.to_i32x4()[i]");
            }
        }
    }
}

pub unsafe fn IsExtreme_f64(x: f64) -> bool {
    let abs_x: f64 = rt::math::fabs(x);
    let kSmallFloatThreshold: f64 = 1.0e-298;
    let kLargeFloatThreshold: f64 = 1.0e298;
    // 0 or -0 are fine.
    abs_x != 0.0f32 as f64 && (abs_x < kSmallFloatThreshold || abs_x > kLargeFloatThreshold)
}

pub unsafe fn IsCanonical_f64(actual: f64) -> bool {
    let actual_bits = base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const actual);
    // Canonical NaN has quiet bit and no payload.
    (actual_bits & 0xFFF8000000000000) == actual_bits
}

pub unsafe fn CheckDoubleResult(x: f64, y: f64, expected: f64, actual: f64, exact: bool) {
    if isnan_f64(expected) {
        rt::check!(isnan_f64(actual), V8_Fatal, c"std::isnan(actual)");
        if isnan_f64(x) && IsSameNan_f64(x, actual) {
            return;
        }
        if isnan_f64(y) && IsSameNan_f64(y, actual) {
            return;
        }
        if IsSameNan_f64(expected, actual) {
            return;
        }
        if IsCanonical_f64(actual) {
            return;
        }
        // This is expected to assert; it's useful for debugging.
        let _cmp = CmpEQImpl_usize_usize(
            base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const expected),
            base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const actual),
        );
        rt::check!(_cmp, V8_Fatal, c"base::bit_cast<uint64_t>(expected) == base::bit_cast<uint64_t>(actual)");
    } else {
        if exact {
            let _cmp = CmpEQImpl_f64_f64(expected, actual);
            rt::check!(_cmp, V8_Fatal, c"expected == actual");
            // The sign of 0's must match.
            let _cmp = CmpEQImpl_bool_bool(signbit_void_f64(expected), signbit_void_f64(actual));
            rt::check!(_cmp, V8_Fatal, c"std::signbit(expected) == std::signbit(actual)");
            return;
        }
        // Otherwise, perform an approximate equality test. First check for
        // equality to handle +/-Infinity where approximate equality doesn't work.
        if expected == actual {
            return;
        }
        // 1% error allows all platforms to pass easily.
        let kApproximationError: f64 = 0.009999999776482582;
        let abs_error = abs_f64(expected) * kApproximationError;
        let min = expected - abs_error;
        let max = expected + abs_error;
        let _cmp = CmpLEImpl_f64_f64(min, actual);
        rt::check!(_cmp, V8_Fatal, c"min <= actual");
        let _cmp = CmpGEImpl_f64_f64(max, actual);
        rt::check!(_cmp, V8_Fatal, c"max >= actual");
    }
}

pub unsafe fn RunF64x2UnOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f64) -> f64>,
    exact: bool,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f64>);
    wasm_WasmRunner_97b6d::<i32, f64>::wasm_ctor_TestExecutionTier_91_e8812(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    let range_1 = ValueHelper::float64_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f64>(x) {
            continue;
        }
        // Extreme values have larger errors so skip them for approximation tests.
        if !exact && IsExtreme_f64(x) {
            continue;
        }
        let expected: f64 = rt::known(expected_op)(x);
        if !PlatformCanRepresent::<f64>(expected) {
            continue;
        }
        wasm_CommonWasmRunner_ed68f::<i32, f64>::wasm_Call_f64_a7b7b(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, f64>,
            x,
        );
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..2i32 {
            let actual_lane =
                *__Cr_array_b7f31::<f64, 2>::op_index(&mut Simd128::to_f64x2(&raw const actual), i as usize);
            CheckDoubleResult(x, x, expected, actual_lane, exact);
        }
    }
    let mut d: usize = 0;
    while d < rt::len(double_nan_test_array.p()) {
        'next: {
            let x = base_bit_cast_T_144_2b5b3::<usize, f64>((double_nan_test_array.p() as *const usize).add(d));
            if !PlatformCanRepresent::<f64>(x) {
                break 'next;
            }
            // Extreme values have larger errors so skip them for approximation tests.
            if !exact && IsExtreme_f64(x) {
                break 'next;
            }
            let expected: f64 = rt::known(expected_op)(x);
            if !PlatformCanRepresent::<f64>(expected) {
                break 'next;
            }
            wasm_CommonWasmRunner_ed68f::<i32, f64>::wasm_Call_f64_a7b7b(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, f64>,
                x,
            );
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..2i32 {
                let actual_lane =
                    *__Cr_array_b7f31::<f64, 2>::op_index(&mut Simd128::to_f64x2(&raw const actual), i as usize);
                CheckDoubleResult(x, x, expected, actual_lane, exact);
            }
        }
        d = d.wrapping_add(1);
    }
}

pub unsafe fn RunF64x2BinOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f64, f64) -> f64>,
) {
    rt::local!(r, WasmRunner_i32_f64_f64);
    WasmRunner_i32_f64_f64::wasm_ctor_TestExecutionTier_91_fc24e(r, execution_tier);
    let _r = rt::guard(r);
    // Global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test value, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    let range_1 = ValueHelper::float64_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f64>(x) {
            continue;
        }
        let range_2 = ValueHelper::float64_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !PlatformCanRepresent::<f64>(x) {
                continue;
            }
            if ShouldSkipTestingConstants_f64(opcode, x, y) {
                continue;
            }
            let expected: f64 = rt::known(expected_op)(x, y);
            if !PlatformCanRepresent::<f64>(expected) {
                continue;
            }
            CommonWasmRunner_i32_f64_f64::wasm_Call_f64_f64_84150(r as *mut CommonWasmRunner_i32_f64_f64, x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..2i32 {
                let actual_lane =
                    *__Cr_array_b7f31::<f64, 2>::op_index(&mut Simd128::to_f64x2(&raw const actual), i as usize);
                // exact
                CheckDoubleResult(x, y, expected, actual_lane, true);
            }
        }
    }
    let mut d: usize = 0;
    while d < rt::len(double_nan_test_array.p()) {
        'next: {
            let x = base_bit_cast_T_144_2b5b3::<usize, f64>((double_nan_test_array.p() as *const usize).add(d));
            if !PlatformCanRepresent::<f64>(x) {
                break 'next;
            }
            let mut j: usize = 0;
            while j < rt::len(double_nan_test_array.p()) {
                'next2: {
                    let y = base_bit_cast_T_144_2b5b3::<usize, f64>((double_nan_test_array.p() as *const usize).add(j));
                    let expected: f64 = rt::known(expected_op)(x, y);
                    if !PlatformCanRepresent::<f64>(expected) {
                        break 'next2;
                    }
                    if ShouldSkipTestingConstants_f64(opcode, x, y) {
                        break 'next2;
                    }
                    CommonWasmRunner_i32_f64_f64::wasm_Call_f64_f64_84150(r as *mut CommonWasmRunner_i32_f64_f64, x, y);
                    let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                        g,
                    ));
                    for i in 0..2i32 {
                        let actual_lane = *__Cr_array_b7f31::<f64, 2>::op_index(
                            &mut Simd128::to_f64x2(&raw const actual),
                            i as usize,
                        );
                        // exact
                        CheckDoubleResult(x, y, expected, actual_lane, true);
                    }
                }
                j = j.wrapping_add(1);
            }
        }
        d = d.wrapping_add(1);
    }
}

pub unsafe fn RunF64x2CompareOpTest(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f64, f64) -> isize>,
) {
    rt::local!(r, WasmRunner_i32_f64_f64);
    WasmRunner_i32_f64_f64::wasm_ctor_TestExecutionTier_91_fc24e(r, execution_tier);
    let _r = rt::guard(r);
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    // Make the lanes of each temp compare differently:
    // temp1 = y, x and temp2 = y, y.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2ReplaceLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2ReplaceLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                1u8,
                kExprLocalSet as u8,
                temp1,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 35] as *const u8,
            __size_: 35,
        },
    );
    let range_1 = ValueHelper::float64_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f64>(x) {
            continue;
        }
        let range_2 = ValueHelper::float64_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !PlatformCanRepresent::<f64>(y) {
                continue;
            }
            let diff = x - y; // Model comparison as subtraction.
            if !PlatformCanRepresent::<f64>(diff) {
                continue;
            }
            CommonWasmRunner_i32_f64_f64::wasm_Call_f64_f64_84150(r as *mut CommonWasmRunner_i32_f64_f64, x, y);
            let expected0: isize = rt::known(expected_op)(x, y);
            let expected1: isize = rt::known(expected_op)(y, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            let _cmp = CmpEQImpl_isize_isize(
                expected0,
                *__Cr_array_b7f31::<isize, 2>::op_index(&mut Simd128::to_i64x2(&raw const actual), 0),
            );
            rt::check!(_cmp, V8_Fatal, c"expected0 == actual.to_i64x2()[0]");
            let _cmp = CmpEQImpl_isize_isize(
                expected1,
                *__Cr_array_b7f31::<isize, 2>::op_index(&mut Simd128::to_i64x2(&raw const actual), 1),
            );
            rt::check!(_cmp, V8_Fatal, c"expected1 == actual.to_i64x2()[1]");
        }
    }
}

pub unsafe fn RunI8x32BinOpRevecTest_i8_fn(opcode: WasmOpcode, expected_op: Option<unsafe fn(i8, i8) -> i8>) {
    rt::local!(scope_wasm_revectorize0, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize0,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize0 = rt::guard(scope_wasm_revectorize0);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<i8>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        96,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let range_1 = ValueHelper::GetVector_i8();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i8();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..16i32 {
                TestingModuleBuilder::WriteMemory::<i8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(16) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(32) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<i8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(48) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let expected: i8 = rt::known(expected_op)(x, y);
            for i in 0..16i32 {
                let _cmp = base_CmpEQImpl_T_T_424_d0d1d(expected, *memory.offset(i.wrapping_add(64) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 64]");
                let _cmp = base_CmpEQImpl_T_T_424_d0d1d(expected, *memory.offset(i.wrapping_add(80) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 80]");
            }
        }
    }
}

pub unsafe fn RunI8x32BinOpRevecTest_u8_fn(opcode: WasmOpcode, expected_op: Option<unsafe fn(u8, u8) -> u8>) {
    rt::local!(scope_wasm_revectorize0, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize0,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize0 = rt::guard(scope_wasm_revectorize0);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        96,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let range_1 = ValueHelper::GetVector_u8();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_u8();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..16i32 {
                TestingModuleBuilder::WriteMemory::<u8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<u8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(16) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<u8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(32) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<u8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(48) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let expected: u8 = rt::known(expected_op)(x, y);
            for i in 0..16i32 {
                let _cmp = base_CmpEQImpl_T_T_424_16181(expected, *memory.offset(i.wrapping_add(64) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 64]");
                let _cmp = base_CmpEQImpl_T_T_424_16181(expected, *memory.offset(i.wrapping_add(80) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 80]");
            }
        }
    }
}

pub unsafe fn RunI16x16UnOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(i16) -> i16>) {
    rt::local!(scope_wasm_revectorize1, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize1,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize1 = rt::guard(scope_wasm_revectorize1);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32);
    WasmRunner_i32_i32_i32::wasm_ctor_TestExecutionTier_91_dde95(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<i16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        32,
        address_type::kI32,
    );
    // Build fn to load an I16x16 vector with test value, perform unop, and write
    // the result to another array.
    let param1: u8 = 0;
    let param2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param2,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 44] as *const u8,
                __size_: 44,
            },
        );
    }
    let range_1 = ValueHelper::int16_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        TestingModuleBuilder::WriteMemory::<i16>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(1), x);
        TestingModuleBuilder::WriteMemory::<i16>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(10), x);
        CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0, 32);
        let expected: i16 = rt::known(expected_op)(x);
        let _cmp = CmpEQImpl_i16_i16(expected, *memory.add(17));
        rt::check!(_cmp, V8_Fatal, c"expected == memory[17]");
        let _cmp = CmpEQImpl_i16_i16(expected, *memory.add(26));
        rt::check!(_cmp, V8_Fatal, c"expected == memory[26]");
    }
}

pub unsafe fn RunI16x16BinOpRevecTest_i16_fn(opcode: WasmOpcode, expected_op: Option<unsafe fn(i16, i16) -> i16>) {
    rt::local!(scope_wasm_revectorize2, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize2,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize2 = rt::guard(scope_wasm_revectorize2);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<i16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        48,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let range_1 = ValueHelper::GetVector_i16();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..8i32 {
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(8) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(16) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(24) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let expected: i16 = rt::known(expected_op)(x, y);
            for i in 0..8i32 {
                let _cmp = CmpEQImpl_i16_i16(expected, *memory.offset(i.wrapping_add(32) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 32]");
                let _cmp = CmpEQImpl_i16_i16(expected, *memory.offset(i.wrapping_add(40) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 40]");
            }
        }
    }
}

pub unsafe fn RunI16x16BinOpRevecTest_u16_fn(opcode: WasmOpcode, expected_op: Option<unsafe fn(u16, u16) -> u16>) {
    rt::local!(scope_wasm_revectorize2, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize2,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize2 = rt::guard(scope_wasm_revectorize2);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        48,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let range_1 = ValueHelper::GetVector_u16();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_u16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..8i32 {
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(8) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(16) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(24) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let expected: u16 = rt::known(expected_op)(x, y);
            for i in 0..8i32 {
                let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, *memory.offset(i.wrapping_add(32) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 32]");
                let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, *memory.offset(i.wrapping_add(40) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 40]");
            }
        }
    }
}

pub unsafe fn RunI16x16ShiftOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(i16, i32) -> i16>) {
    rt::local!(scope_wasm_revectorize3, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize3,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize3 = rt::guard(scope_wasm_revectorize3);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    let mut shift: i32 = 1;
    while shift <= 8 {
        {
            rt::local!(r, WasmRunner_i32_i32_i32);
            WasmRunner_i32_i32_i32::wasm_ctor_TestExecutionTier_91_dde95(r, test_execution_tier::kTurbofan);
            let _r = rt::guard(r);
            let memory = TestingModuleBuilder::AddMemoryElems::<i16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                34,
                address_type::kI32,
            );
            // Build fn to load an I16x16 vector with test value, shift using an
            // immediate and a value loaded from memory. Write the result to another
            // array.
            let param1: u8 = 0;
            let param2: u8 = 1;
            let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmI32.to_ValueType());
            let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
            let temp3 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
            let offset: u8 = 16;
            {
                rt::local!(ts_scope, TSSimd256VerifyScope);
                {
                    rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
                    TSSimd256VerifyScope::ctor(
                        ts_scope,
                        WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                        {
                            __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                                t_1.p(),
                                Some(TSSimd256VerifyScope::VerifyHaveOpcode_56),
                            );
                            t_1.live()
                        },
                        expected_result::kPass,
                    );
                }
                let _ts_scope = rt::guard(ts_scope);
                WasmRunnerBase::Build_initializer_list_const_u8(
                    r as *mut WasmRunnerBase,
                    initializer_list::<u8> {
                        __begin_: &[
                            kExprLocalGet as u8,
                            param1,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            0u8,
                            kExprI32Const as u8,
                            ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((shift >> 28) & ((1 << 7) - 1)) as u8,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            kExprLocalSet as u8,
                            temp2,
                            kExprLocalGet as u8,
                            param1,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            offset,
                            kExprI32Const as u8,
                            ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((shift >> 28) & ((1 << 7) - 1)) as u8,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            kExprLocalSet as u8,
                            temp3,
                            kExprI32Const as u8,
                            ((64i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                            LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                            0u8,
                            0u8,
                            kExprLocalSet as u8,
                            temp1,
                            kExprLocalGet as u8,
                            param2,
                            kExprLocalGet as u8,
                            temp2,
                            kExprLocalGet as u8,
                            temp1,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            0u8,
                            kExprLocalGet as u8,
                            param2,
                            kExprLocalGet as u8,
                            temp3,
                            kExprLocalGet as u8,
                            temp1,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            offset,
                            kExprI32Const as u8,
                            (1i32 & ((1 << 7) - 1)) as u8,
                        ] as *const [u8; 77] as *const u8,
                        __size_: 77,
                    },
                );
            }
            TestingModuleBuilder::WriteMemory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(32) as *mut i32,
                shift,
            );
            let range_1 = ValueHelper::int16_vector();
            for x in rt::values(range_1.begin(), range_1.end()) {
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(1),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(10),
                    x,
                );
                CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0, 32);
                // Shift twice
                let expected: i16 = rt::known(expected_op)(rt::known(expected_op)(x, shift), shift);
                let _cmp = CmpEQImpl_i16_i16(expected, *memory.add(17));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[17]");
                let _cmp = CmpEQImpl_i16_i16(expected, *memory.add(26));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[26]");
            }
        }
        shift = shift.wrapping_add(1);
    }
}

pub unsafe fn RunI32x8UnOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(i32) -> i32>) {
    rt::local!(scope_wasm_revectorize4, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize4,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize4 = rt::guard(scope_wasm_revectorize4);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32);
    WasmRunner_i32_i32_i32::wasm_ctor_TestExecutionTier_91_dde95(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        16,
        address_type::kI32,
    );
    // Build fn to load an I32x8 vector with test value, perform unop, and write
    // the result to another array.
    let param1: u8 = 0;
    let param2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param2,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 44] as *const u8,
                __size_: 44,
            },
        );
    }
    let range_1 = ValueHelper::int32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        TestingModuleBuilder::WriteMemory::<i32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(1), x);
        TestingModuleBuilder::WriteMemory::<i32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(6), x);
        CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0, 32);
        let expected: i32 = rt::known(expected_op)(x);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, *memory.add(9));
        rt::check!(_cmp, V8_Fatal, c"expected == memory[9]");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, *memory.add(14));
        rt::check!(_cmp, V8_Fatal, c"expected == memory[14]");
    }
}

pub unsafe fn RunI32x8BinOpRevecTest_i32_fn(opcode: WasmOpcode, expected_op: Option<unsafe fn(i32, i32) -> i32>) {
    rt::local!(scope_wasm_revectorize5, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize5,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize5 = rt::guard(scope_wasm_revectorize5);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        24,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let range_1 = ValueHelper::GetVector_i32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i32();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..4i32 {
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(4) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(8) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(12) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let expected: i32 = rt::known(expected_op)(x, y);
            for i in 0..4i32 {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, *memory.offset(i.wrapping_add(16) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 16]");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, *memory.offset(i.wrapping_add(20) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 20]");
            }
        }
    }
}

pub unsafe fn RunI32x8BinOpRevecTest_u32_fn(opcode: WasmOpcode, expected_op: Option<unsafe fn(u32, u32) -> u32>) {
    rt::local!(scope_wasm_revectorize5, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize5,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize5 = rt::guard(scope_wasm_revectorize5);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        24,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let range_1 = ValueHelper::GetVector_u32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_u32();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..4i32 {
                TestingModuleBuilder::WriteMemory::<u32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<u32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(4) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<u32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(8) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<u32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(12) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let expected: u32 = rt::known(expected_op)(x, y);
            for i in 0..4i32 {
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, *memory.offset(i.wrapping_add(16) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 16]");
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, *memory.offset(i.wrapping_add(20) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 20]");
            }
        }
    }
}

pub unsafe fn RunI32x8ShiftOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(i32, i32) -> i32>) {
    rt::local!(scope_wasm_revectorize6, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize6,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize6 = rt::guard(scope_wasm_revectorize6);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    let mut shift: i32 = 1;
    while shift <= 16 {
        {
            rt::local!(r, WasmRunner_i32_i32_i32);
            WasmRunner_i32_i32_i32::wasm_ctor_TestExecutionTier_91_dde95(r, test_execution_tier::kTurbofan);
            let _r = rt::guard(r);
            let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                17,
                address_type::kI32,
            );
            // Build fn to load an I32x8 vector with test value, shift using an
            // immediate and a value loaded from memory. Write the result to another
            // array.
            let param1: u8 = 0;
            let param2: u8 = 1;
            let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmI32.to_ValueType());
            let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
            let temp3 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
            let offset: u8 = 16;
            {
                rt::local!(ts_scope, TSSimd256VerifyScope);
                {
                    rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
                    TSSimd256VerifyScope::ctor(
                        ts_scope,
                        WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                        {
                            __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                                t_1.p(),
                                Some(TSSimd256VerifyScope::VerifyHaveOpcode_56),
                            );
                            t_1.live()
                        },
                        expected_result::kPass,
                    );
                }
                let _ts_scope = rt::guard(ts_scope);
                WasmRunnerBase::Build_initializer_list_const_u8(
                    r as *mut WasmRunnerBase,
                    initializer_list::<u8> {
                        __begin_: &[
                            kExprLocalGet as u8,
                            param1,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            0u8,
                            kExprI32Const as u8,
                            ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((shift >> 28) & ((1 << 7) - 1)) as u8,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            kExprLocalSet as u8,
                            temp2,
                            kExprLocalGet as u8,
                            param1,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            offset,
                            kExprI32Const as u8,
                            ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((shift >> 28) & ((1 << 7) - 1)) as u8,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            kExprLocalSet as u8,
                            temp3,
                            kExprI32Const as u8,
                            ((64i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                            LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                            0u8,
                            0u8,
                            kExprLocalSet as u8,
                            temp1,
                            kExprLocalGet as u8,
                            param2,
                            kExprLocalGet as u8,
                            temp2,
                            kExprLocalGet as u8,
                            temp1,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            0u8,
                            kExprLocalGet as u8,
                            param2,
                            kExprLocalGet as u8,
                            temp3,
                            kExprLocalGet as u8,
                            temp1,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            offset,
                            kExprI32Const as u8,
                            (1i32 & ((1 << 7) - 1)) as u8,
                        ] as *const [u8; 77] as *const u8,
                        __size_: 77,
                    },
                );
            }
            TestingModuleBuilder::WriteMemory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(16),
                shift,
            );
            let range_1 = ValueHelper::int32_vector();
            for x in rt::values(range_1.begin(), range_1.end()) {
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(1),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(6),
                    x,
                );
                CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0, 32);
                // Shift twice
                let expected: i32 = rt::known(expected_op)(rt::known(expected_op)(x, shift), shift);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, *memory.add(9));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[9]");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, *memory.add(14));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[14]");
            }
        }
        shift = shift.wrapping_add(1);
    }
}

pub unsafe fn RunI64x4BinOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(isize, isize) -> isize>) {
    rt::local!(scope_wasm_revectorize7, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize7,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize7 = rt::guard(scope_wasm_revectorize7);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        12,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let range_1 = ValueHelper::int64_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int64_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..2i32 {
                TestingModuleBuilder::WriteMemory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(2) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(4) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(6) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let expected: isize = rt::known(expected_op)(x, y);
            for i in 0..2i32 {
                let _cmp = CmpEQImpl_isize_isize(expected, *memory.offset(i.wrapping_add(8) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 8]");
                let _cmp = CmpEQImpl_isize_isize(expected, *memory.offset(i.wrapping_add(10) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[i + 10]");
            }
        }
    }
}

pub unsafe fn RunI64x4ShiftOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(isize, i32) -> isize>) {
    rt::local!(scope_wasm_revectorize8, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize8,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize8 = rt::guard(scope_wasm_revectorize8);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    let mut shift: i32 = 1;
    while shift <= 32 {
        {
            rt::local!(r, WasmRunner_i32_i32_i32);
            WasmRunner_i32_i32_i32::wasm_ctor_TestExecutionTier_91_dde95(r, test_execution_tier::kTurbofan);
            let _r = rt::guard(r);
            let memory = TestingModuleBuilder::AddMemoryElems::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                9,
                address_type::kI32,
            );
            // Build fn to load an I64x4 vector with test value, shift using an
            // immediate and a value loaded from memory. Write the result to another
            // array.
            let param1: u8 = 0;
            let param2: u8 = 1;
            let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmI32.to_ValueType());
            let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
            let temp3 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
            let offset: u8 = 16;
            {
                rt::local!(ts_scope, TSSimd256VerifyScope);
                {
                    rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
                    TSSimd256VerifyScope::ctor(
                        ts_scope,
                        WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                        {
                            __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                                t_1.p(),
                                Some(TSSimd256VerifyScope::VerifyHaveOpcode_56),
                            );
                            t_1.live()
                        },
                        expected_result::kPass,
                    );
                }
                let _ts_scope = rt::guard(ts_scope);
                WasmRunnerBase::Build_initializer_list_const_u8(
                    r as *mut WasmRunnerBase,
                    initializer_list::<u8> {
                        __begin_: &[
                            kExprLocalGet as u8,
                            param1,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            0u8,
                            kExprI32Const as u8,
                            ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((shift >> 28) & ((1 << 7) - 1)) as u8,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            kExprLocalSet as u8,
                            temp2,
                            kExprLocalGet as u8,
                            param1,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            offset,
                            kExprI32Const as u8,
                            ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((shift >> 28) & ((1 << 7) - 1)) as u8,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            kExprLocalSet as u8,
                            temp3,
                            kExprI32Const as u8,
                            ((64i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                            LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                            0u8,
                            0u8,
                            kExprLocalSet as u8,
                            temp1,
                            kExprLocalGet as u8,
                            param2,
                            kExprLocalGet as u8,
                            temp2,
                            kExprLocalGet as u8,
                            temp1,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            0u8,
                            kExprLocalGet as u8,
                            param2,
                            kExprLocalGet as u8,
                            temp3,
                            kExprLocalGet as u8,
                            temp1,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            offset,
                            kExprI32Const as u8,
                            (1i32 & ((1 << 7) - 1)) as u8,
                        ] as *const [u8; 77] as *const u8,
                        __size_: 77,
                    },
                );
            }
            TestingModuleBuilder::WriteMemory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(8) as *mut i32,
                shift,
            );
            let range_1 = ValueHelper::int64_vector();
            for x in rt::values(range_1.begin(), range_1.end()) {
                TestingModuleBuilder::WriteMemory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(3),
                    x,
                );
                CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0, 32);
                // Shift twice
                let expected: isize = rt::known(expected_op)(rt::known(expected_op)(x, shift), shift);
                let _cmp = CmpEQImpl_isize_isize(expected, *memory.add(4));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[4]");
                let _cmp = CmpEQImpl_isize_isize(expected, *memory.add(7));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[7]");
            }
        }
        shift = shift.wrapping_add(1);
    }
}

pub unsafe fn RunF32x8UnOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(f32) -> f32>) {
    rt::local!(scope_wasm_revectorize9, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize9,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize9 = rt::guard(scope_wasm_revectorize9);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32);
    WasmRunner_i32_i32_i32::wasm_ctor_TestExecutionTier_91_dde95(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<f32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        16,
        address_type::kI32,
    );
    // Build fn to load a F32x8 vector with test value, perform unop, and write
    // the result to another array.
    let param1: u8 = 0;
    let param2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param2,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 44] as *const u8,
                __size_: 44,
            },
        );
    }
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f32>(x) {
            continue;
        }
        let expected: f32 = rt::known(expected_op)(x);
        if !PlatformCanRepresent::<f32>(expected) {
            continue;
        }
        TestingModuleBuilder::WriteMemory::<f32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(1), x);
        TestingModuleBuilder::WriteMemory::<f32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(6), x);
        CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0, 32);
        CheckFloatResult(x, x, expected, *memory.add(9), true);
        CheckFloatResult(x, x, expected, *memory.add(14), true);
    }
    let mut f: usize = 0;
    while f < rt::len(nan_test_array.p()) {
        'next: {
            let x = base_bit_cast_T_144_2b5b3::<u32, f32>((nan_test_array.p() as *const u32).add(f));
            if !PlatformCanRepresent::<f32>(x) {
                break 'next;
            }
            let expected: f32 = rt::known(expected_op)(x);
            if !PlatformCanRepresent::<f32>(expected) {
                break 'next;
            }
            TestingModuleBuilder::WriteMemory::<f32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(1),
                x,
            );
            TestingModuleBuilder::WriteMemory::<f32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(6),
                x,
            );
            CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0, 32);
            CheckFloatResult(x, x, expected, *memory.add(9), true);
            CheckFloatResult(x, x, expected, *memory.add(14), true);
        }
        f = f.wrapping_add(1);
    }
}

pub unsafe fn RunF32x8BinOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(f32, f32) -> f32>) {
    rt::local!(scope_wasm_revectorize10, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize10,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize10 = rt::guard(scope_wasm_revectorize10);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<f32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        24,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f32>(x) {
            continue;
        }
        let range_2 = ValueHelper::float32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !PlatformCanRepresent::<f32>(y) {
                continue;
            }
            if ShouldSkipTestingConstants_f32(opcode, x, y) {
                continue;
            }
            let expected: f32 = rt::known(expected_op)(x, y);
            if !PlatformCanRepresent::<f32>(expected) {
                continue;
            }
            for i in 0..4i32 {
                TestingModuleBuilder::WriteMemory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(4) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(8) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(12) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            for i in 0..4i32 {
                // exact
                CheckFloatResult(x, y, expected, *memory.offset(i.wrapping_add(16) as isize), true);
                // exact
                CheckFloatResult(x, y, expected, *memory.offset(i.wrapping_add(20) as isize), true);
            }
        }
    }
    let mut f: usize = 0;
    while f < rt::len(nan_test_array.p()) {
        'next: {
            let x = base_bit_cast_T_144_2b5b3::<u32, f32>((nan_test_array.p() as *const u32).add(f));
            if !PlatformCanRepresent::<f32>(x) {
                break 'next;
            }
            let mut j: usize = 0;
            while j < rt::len(nan_test_array.p()) {
                'next2: {
                    let y = base_bit_cast_T_144_2b5b3::<u32, f32>((nan_test_array.p() as *const u32).add(j));
                    if !PlatformCanRepresent::<f32>(y) {
                        break 'next2;
                    }
                    if ShouldSkipTestingConstants_f32(opcode, x, y) {
                        break 'next2;
                    }
                    let expected: f32 = rt::known(expected_op)(x, y);
                    if !PlatformCanRepresent::<f32>(expected) {
                        break 'next2;
                    }
                    for i in 0..4i32 {
                        TestingModuleBuilder::WriteMemory::<f32>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset(i as isize),
                            x,
                        );
                        TestingModuleBuilder::WriteMemory::<f32>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset(i.wrapping_add(4) as isize),
                            x,
                        );
                        TestingModuleBuilder::WriteMemory::<f32>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset(i.wrapping_add(8) as isize),
                            y,
                        );
                        TestingModuleBuilder::WriteMemory::<f32>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset(i.wrapping_add(12) as isize),
                            y,
                        );
                    }
                    CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                        r as *mut CommonWasmRunner_i32_i32_i32_i32,
                        0,
                        32,
                        64,
                    );
                    for i in 0..4i32 {
                        // exact
                        CheckFloatResult(x, y, expected, *memory.offset(i.wrapping_add(16) as isize), true);
                        // exact
                        CheckFloatResult(x, y, expected, *memory.offset(i.wrapping_add(20) as isize), true);
                    }
                }
                j = j.wrapping_add(1);
            }
        }
        f = f.wrapping_add(1);
    }
}

pub unsafe fn RunF32x8CompareOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(f32, f32) -> f32>) {
    rt::local!(scope_wasm_revectorize11, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize11,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize11 = rt::guard(scope_wasm_revectorize11);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<f32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        24,
        address_type::kI32,
    );
    // Build fn perform compare operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = cmp(*a, *b);
    //   *(c+1) = cmp(*(a+1), *(b+1));
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f32>(x) {
            continue;
        }
        let range_2 = ValueHelper::float32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !PlatformCanRepresent::<f32>(y) {
                continue;
            }
            let diff = x - y; // Model comparison as subtraction.
            if !PlatformCanRepresent::<f32>(diff) {
                continue;
            }
            let expected: i32 = rt::f32_to_i32(rt::known(expected_op)(x, y));
            for i in 0..8i32 {
                TestingModuleBuilder::WriteMemory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(8) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let output = memory.add(16) as *mut i32;
            for i in 0..8i32 {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, *output.offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == output[i]");
            }
        }
    }
}

pub unsafe fn RunF64x4UnOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(f64) -> f64>) {
    rt::local!(scope_wasm_revectorize12, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize12,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize12 = rt::guard(scope_wasm_revectorize12);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32);
    WasmRunner_i32_i32_i32::wasm_ctor_TestExecutionTier_91_dde95(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<f64>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8,
        address_type::kI32,
    );
    // Build fn to load a F64x4 vector with test value, perform unop, and write
    // the result to another array.
    let param1: u8 = 0;
    let param2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param2,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 44] as *const u8,
                __size_: 44,
            },
        );
    }
    let range_1 = ValueHelper::float64_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f64>(x) {
            continue;
        }
        let expected: f64 = rt::known(expected_op)(x);
        if !PlatformCanRepresent::<f64>(expected) {
            continue;
        }
        TestingModuleBuilder::WriteMemory::<f64>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0), x);
        TestingModuleBuilder::WriteMemory::<f64>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(3), x);
        CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0, 32);
        CheckDoubleResult(x, x, expected, *memory.add(4), true);
        CheckDoubleResult(x, x, expected, *memory.add(7), true);
    }
    let mut d: usize = 0;
    while d < rt::len(double_nan_test_array.p()) {
        'next: {
            let x = base_bit_cast_T_144_2b5b3::<usize, f64>((double_nan_test_array.p() as *const usize).add(d));
            if !PlatformCanRepresent::<f64>(x) {
                break 'next;
            }
            let expected: f64 = rt::known(expected_op)(x);
            if !PlatformCanRepresent::<f64>(expected) {
                break 'next;
            }
            TestingModuleBuilder::WriteMemory::<f64>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                x,
            );
            TestingModuleBuilder::WriteMemory::<f64>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(3),
                x,
            );
            CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0, 32);
            CheckDoubleResult(x, x, expected, *memory.add(4), true);
            CheckDoubleResult(x, x, expected, *memory.add(7), true);
        }
        d = d.wrapping_add(1);
    }
}

pub unsafe fn RunF64x4BinOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(f64, f64) -> f64>) {
    rt::local!(scope_wasm_revectorize13, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize13,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize13 = rt::guard(scope_wasm_revectorize13);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<f64>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        12,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let range_1 = ValueHelper::float64_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f64>(x) {
            continue;
        }
        let range_2 = ValueHelper::float64_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !PlatformCanRepresent::<f64>(y) {
                continue;
            }
            if ShouldSkipTestingConstants_f64(opcode, x, y) {
                continue;
            }
            let expected: f64 = rt::known(expected_op)(x, y);
            if !PlatformCanRepresent::<f64>(expected) {
                continue;
            }
            for i in 0..2i32 {
                TestingModuleBuilder::WriteMemory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(2) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(4) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(6) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            for i in 0..2i32 {
                // exact
                CheckDoubleResult(x, y, expected, *memory.offset(i.wrapping_add(8) as isize), true);
                // exact
                CheckDoubleResult(x, y, expected, *memory.offset(i.wrapping_add(10) as isize), true);
            }
        }
    }
    let mut f: usize = 0;
    while f < rt::len(double_nan_test_array.p()) {
        'next: {
            let x = base_bit_cast_T_144_2b5b3::<usize, f64>((double_nan_test_array.p() as *const usize).add(f));
            if !PlatformCanRepresent::<f64>(x) {
                break 'next;
            }
            let mut j: usize = 0;
            while j < rt::len(double_nan_test_array.p()) {
                'next2: {
                    let y = base_bit_cast_T_144_2b5b3::<usize, f64>((double_nan_test_array.p() as *const usize).add(j));
                    if !PlatformCanRepresent::<f64>(y) {
                        break 'next2;
                    }
                    if ShouldSkipTestingConstants_f64(opcode, x, y) {
                        break 'next2;
                    }
                    let expected: f64 = rt::known(expected_op)(x, y);
                    if !PlatformCanRepresent::<f64>(expected) {
                        break 'next2;
                    }
                    for i in 0..2i32 {
                        TestingModuleBuilder::WriteMemory::<f64>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset(i as isize),
                            x,
                        );
                        TestingModuleBuilder::WriteMemory::<f64>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset(i.wrapping_add(2) as isize),
                            x,
                        );
                        TestingModuleBuilder::WriteMemory::<f64>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset(i.wrapping_add(4) as isize),
                            y,
                        );
                        TestingModuleBuilder::WriteMemory::<f64>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset(i.wrapping_add(6) as isize),
                            y,
                        );
                    }
                    CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                        r as *mut CommonWasmRunner_i32_i32_i32_i32,
                        0,
                        32,
                        64,
                    );
                    for i in 0..2i32 {
                        // exact
                        CheckDoubleResult(x, y, expected, *memory.offset(i.wrapping_add(8) as isize), true);
                        // exact
                        CheckDoubleResult(x, y, expected, *memory.offset(i.wrapping_add(10) as isize), true);
                    }
                }
                j = j.wrapping_add(1);
            }
        }
        f = f.wrapping_add(1);
    }
}

pub unsafe fn RunF64x4CompareOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(f64, f64) -> f64>) {
    rt::local!(scope_wasm_revectorize14, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize14,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize14 = rt::guard(scope_wasm_revectorize14);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<f64>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        12,
        address_type::kI32,
    );
    // Build fn perform compare operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = cmp(*a, *b);
    //   *(c+1) = cmp(*(a+1), *(b+1));
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let range_1 = ValueHelper::float64_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f64>(x) {
            continue;
        }
        let range_2 = ValueHelper::float64_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !PlatformCanRepresent::<f64>(y) {
                continue;
            }
            let diff = x - y; // Model comparison as subtraction.
            if !PlatformCanRepresent::<f64>(diff) {
                continue;
            }
            for i in 0..4i32 {
                TestingModuleBuilder::WriteMemory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(4) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let expected: f64 = rt::known(expected_op)(x, y);
            let output = memory.add(8) as *mut isize;
            for i in 0..4i32 {
                let _cmp = CmpEQImpl_f64_isize(expected, *output.offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == output[i]");
            }
        }
    }
}

pub unsafe fn RunI8x32UnOpRevecTest(opcode: WasmOpcode, expected_op: Option<unsafe fn(i8) -> i8>) {
    rt::local!(scope_wasm_revectorize15, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize15,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize15 = rt::guard(scope_wasm_revectorize15);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32);
    WasmRunner_i32_i32_i32::wasm_ctor_TestExecutionTier_91_dde95(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<i8>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        64,
        address_type::kI32,
    );
    // Build fn to load an I8x32 vector with test value, perform unop, and write
    // the result to another array.
    let param1: u8 = 0;
    let param2: u8 = 1;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param2,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 44] as *const u8,
                __size_: 44,
            },
        );
    }
    let range_1 = ValueHelper::int8_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        TestingModuleBuilder::WriteMemory::<i8>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(1), x);
        TestingModuleBuilder::WriteMemory::<i8>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(18), x);
        CommonWasmRunner_i32_i32_i32::wasm_Call_i32_i32_e3fde(r as *mut CommonWasmRunner_i32_i32_i32, 0, 32);
        let expected: i8 = rt::known(expected_op)(x);
        let _cmp = base_CmpEQImpl_T_T_424_d0d1d(expected, *memory.add(33));
        rt::check!(_cmp, V8_Fatal, c"expected == memory[33]");
        let _cmp = base_CmpEQImpl_T_T_424_d0d1d(expected, *memory.add(50));
        rt::check!(_cmp, V8_Fatal, c"expected == memory[50]");
    }
}

pub unsafe fn RunI32x8ConvertF32x8RevecTest_i32(opcode: WasmOpcode, expected_op: Option<unsafe fn(f64, bool) -> i32>) {
    rt::local!(scope_wasm_revectorize16, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize16,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize16 = rt::guard(scope_wasm_revectorize16);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f32>);
    wasm_WasmRunner_97b6d::<i32, f32>::wasm_ctor_TestExecutionTier_91_e7d5e(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 32] as *const u8,
                __size_: 32,
            },
        );
    }
    let is_unsigned = false;
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f32>(x) {
            continue;
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_ed68f::<i32, f32>::wasm_Call_f32_e05ee(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, f32>,
                x,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call(x)");
        let expected_value: i32 = rt::known(expected_op)(x as f64, is_unsigned);
        for i in 0..8i32 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, V8_Fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn RunI32x8ConvertF32x8RevecTest_u32(opcode: WasmOpcode, expected_op: Option<unsafe fn(f64, bool) -> i32>) {
    rt::local!(scope_wasm_revectorize16, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize16,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize16 = rt::guard(scope_wasm_revectorize16);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f32>);
    wasm_WasmRunner_97b6d::<i32, f32>::wasm_ctor_TestExecutionTier_91_e7d5e(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 32] as *const u8,
                __size_: 32,
            },
        );
    }
    let is_unsigned = true;
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f32>(x) {
            continue;
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_ed68f::<i32, f32>::wasm_Call_f32_e05ee(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, f32>,
                x,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call(x)");
        let expected_value = rt::known(expected_op)(x as f64, is_unsigned) as u32;
        for i in 0..8i32 {
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, V8_Fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn RunF32x8ConvertI32x8RevecTest<const N: bool>(opcode: WasmOpcode) {
    rt::local!(scope_wasm_revectorize17, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize17,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize17 = rt::guard(scope_wasm_revectorize17);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<f32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 32] as *const u8,
                __size_: 32,
            },
        );
    }
    let is_unsigned = N;
    let range_1 = ValueHelper::int32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
                x,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call(x)");
        let expected_value: f32 = if is_unsigned { x as u32 as f32 } else { x as f32 };
        for i in 0..8i32 {
            let _cmp = CmpEQImpl_f32_f32(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, V8_Fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn RunIntExtensionRevecTest_i32_isize(
    opcode_low: WasmOpcode,
    opcode_high: WasmOpcode,
    splat_op: WasmOpcode,
) {
    rt::local!(scope_wasm_revectorize18, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize18,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize18 = rt::guard(scope_wasm_revectorize18);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (64 / size_of::<isize>()) as u32,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let temp = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(splat_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (3i32 * 16) as u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (2i32 * 16) as u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 57] as *const u8,
                __size_: 57,
            },
        );
    }
    let range_1 = ValueHelper::GetVector_i32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
                x,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call(x)");
        let expected_value = x as isize;
        for i in 0..(64 / size_of::<isize>()) as i32 {
            let _cmp = CmpEQImpl_isize_isize(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, V8_Fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn RunIntExtensionRevecTest_i16_i32(opcode_low: WasmOpcode, opcode_high: WasmOpcode, splat_op: WasmOpcode) {
    rt::local!(scope_wasm_revectorize18, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize18,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize18 = rt::guard(scope_wasm_revectorize18);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (64 / size_of::<i32>()) as u32,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let temp = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(splat_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (3i32 * 16) as u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (2i32 * 16) as u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 57] as *const u8,
                __size_: 57,
            },
        );
    }
    let range_1 = ValueHelper::GetVector_i16();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
                x as i32,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call(x)");
        let expected_value = x as i32;
        for i in 0..(64 / size_of::<i32>()) as i32 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, V8_Fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn RunIntExtensionRevecTest_i8_i16(opcode_low: WasmOpcode, opcode_high: WasmOpcode, splat_op: WasmOpcode) {
    rt::local!(scope_wasm_revectorize18, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize18,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize18 = rt::guard(scope_wasm_revectorize18);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<i16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (64 / size_of::<i16>()) as u32,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let temp = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(splat_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (3i32 * 16) as u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (2i32 * 16) as u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 57] as *const u8,
                __size_: 57,
            },
        );
    }
    let range_1 = ValueHelper::GetVector_i8();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
                x as i32,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call(x)");
        let expected_value = x as i16;
        for i in 0..(64 / size_of::<i16>()) as i32 {
            let _cmp = CmpEQImpl_i16_i16(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, V8_Fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn RunIntExtensionRevecTest_u8_u16(opcode_low: WasmOpcode, opcode_high: WasmOpcode, splat_op: WasmOpcode) {
    rt::local!(scope_wasm_revectorize18, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize18,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize18 = rt::guard(scope_wasm_revectorize18);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (64 / size_of::<u16>()) as u32,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let temp = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(splat_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (3i32 * 16) as u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (2i32 * 16) as u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 57] as *const u8,
                __size_: 57,
            },
        );
    }
    let range_1 = ValueHelper::GetVector_u8();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
                x as i32,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call(x)");
        let expected_value = x as u16;
        for i in 0..(64 / size_of::<u16>()) as i32 {
            let _cmp = base_CmpEQImpl_T_T_424_eb435(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, V8_Fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn RunIntExtensionRevecTest_u32_usize(
    opcode_low: WasmOpcode,
    opcode_high: WasmOpcode,
    splat_op: WasmOpcode,
) {
    rt::local!(scope_wasm_revectorize18, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize18,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize18 = rt::guard(scope_wasm_revectorize18);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (64 / size_of::<usize>()) as u32,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let temp = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(splat_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (3i32 * 16) as u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (2i32 * 16) as u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 57] as *const u8,
                __size_: 57,
            },
        );
    }
    let range_1 = ValueHelper::GetVector_u32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
                x as i32,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call(x)");
        let expected_value = x as usize;
        for i in 0..(64 / size_of::<usize>()) as i32 {
            let _cmp = CmpEQImpl_usize_usize(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, V8_Fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn RunIntExtensionRevecTest_u16_u32(opcode_low: WasmOpcode, opcode_high: WasmOpcode, splat_op: WasmOpcode) {
    rt::local!(scope_wasm_revectorize18, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize18,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize18 = rt::guard(scope_wasm_revectorize18);
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (64 / size_of::<u32>()) as u32,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let temp = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_54),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(splat_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (3i32 * 16) as u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    temp,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (2i32 * 16) as u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 57] as *const u8,
                __size_: 57,
            },
        );
    }
    let range_1 = ValueHelper::GetVector_u16();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
                x as i32,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call(x)");
        let expected_value = x as u32;
        for i in 0..(64 / size_of::<u32>()) as i32 {
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, V8_Fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn RunIntToIntNarrowingRevecTest_i32_i16(opcode: WasmOpcode) {
    rt::local!(scope_wasm_revectorize19, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize19,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize19 = rt::guard(scope_wasm_revectorize19);
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let count = ((6 * kSimd128Size) as usize / size_of::<i32>()) as u32;
    let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        count,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let lanes = (kSimd128Size as usize / size_of::<i32>()) as u32;
    let range_1 = ValueHelper::GetVector_i32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i32();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..lanes {
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(lanes) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i32>()) as u32 * 2) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i32>()) as u32 * 3) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let expected_x = saturated_cast_i16_SaturationDefaultLimits_i32(x);
            let expected_y = saturated_cast_i16_SaturationDefaultLimits_i32(y);
            let output = memory.offset(((kSimd128Size as usize / size_of::<i32>()) as u32 * 4) as isize) as *mut i16;
            for i in 0..lanes {
                let _cmp = CmpEQImpl_i16_i16(expected_x, *output.offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"expected_x == output[i]");
                let _cmp = CmpEQImpl_i16_i16(expected_y, *output.offset(i.wrapping_add(lanes) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected_y == output[i + lanes]");
                let _cmp = CmpEQImpl_i16_i16(
                    expected_x,
                    *output.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i32>()) as u32 * 2) as isize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_x == output[i + lanes * 2]");
                let _cmp = CmpEQImpl_i16_i16(
                    expected_y,
                    *output.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i32>()) as u32 * 3) as isize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_y == output[i + lanes * 3]");
            }
        }
    }
}

pub unsafe fn RunIntToIntNarrowingRevecTest_i32_u16(opcode: WasmOpcode) {
    rt::local!(scope_wasm_revectorize19, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize19,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize19 = rt::guard(scope_wasm_revectorize19);
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let count = ((6 * kSimd128Size) as usize / size_of::<i32>()) as u32;
    let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        count,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let lanes = (kSimd128Size as usize / size_of::<i32>()) as u32;
    let range_1 = ValueHelper::GetVector_i32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i32();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..lanes {
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(lanes) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i32>()) as u32 * 2) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i32>()) as u32 * 3) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let expected_x = saturated_cast_u16_SaturationDefaultLimits_i32(x);
            let expected_y = saturated_cast_u16_SaturationDefaultLimits_i32(y);
            let output = memory.offset(((kSimd128Size as usize / size_of::<i32>()) as u32 * 4) as isize) as *mut u16;
            for i in 0..lanes {
                let _cmp = base_CmpEQImpl_T_T_424_eb435(expected_x, *output.offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"expected_x == output[i]");
                let _cmp = base_CmpEQImpl_T_T_424_eb435(expected_y, *output.offset(i.wrapping_add(lanes) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected_y == output[i + lanes]");
                let _cmp = base_CmpEQImpl_T_T_424_eb435(
                    expected_x,
                    *output.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i32>()) as u32 * 2) as isize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_x == output[i + lanes * 2]");
                let _cmp = base_CmpEQImpl_T_T_424_eb435(
                    expected_y,
                    *output.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i32>()) as u32 * 3) as isize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_y == output[i + lanes * 3]");
            }
        }
    }
}

pub unsafe fn RunIntToIntNarrowingRevecTest_i16_i8(opcode: WasmOpcode) {
    rt::local!(scope_wasm_revectorize19, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize19,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize19 = rt::guard(scope_wasm_revectorize19);
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let count = ((6 * kSimd128Size) as usize / size_of::<i16>()) as u32;
    let memory = TestingModuleBuilder::AddMemoryElems::<i16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        count,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let lanes = (kSimd128Size as usize / size_of::<i16>()) as u32;
    let range_1 = ValueHelper::GetVector_i16();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..lanes {
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(lanes) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i16>()) as u32 * 2) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i16>()) as u32 * 3) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let expected_x = saturated_cast_i8_SaturationDefaultLimits_i16(x);
            let expected_y = saturated_cast_i8_SaturationDefaultLimits_i16(y);
            let output = memory.offset(((kSimd128Size as usize / size_of::<i16>()) as u32 * 4) as isize) as *mut i8;
            for i in 0..lanes {
                let _cmp = base_CmpEQImpl_T_T_424_d0d1d(expected_x, *output.offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"expected_x == output[i]");
                let _cmp = base_CmpEQImpl_T_T_424_d0d1d(expected_y, *output.offset(i.wrapping_add(lanes) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected_y == output[i + lanes]");
                let _cmp = base_CmpEQImpl_T_T_424_d0d1d(
                    expected_x,
                    *output.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i16>()) as u32 * 2) as isize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_x == output[i + lanes * 2]");
                let _cmp = base_CmpEQImpl_T_T_424_d0d1d(
                    expected_y,
                    *output.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i16>()) as u32 * 3) as isize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_y == output[i + lanes * 3]");
            }
        }
    }
}

pub unsafe fn RunIntToIntNarrowingRevecTest_i16_u8(opcode: WasmOpcode) {
    rt::local!(scope_wasm_revectorize19, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize19,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize19 = rt::guard(scope_wasm_revectorize19);
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(r, WasmRunner_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_751d8(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let count = ((6 * kSimd128Size) as usize / size_of::<i16>()) as u32;
    let memory = TestingModuleBuilder::AddMemoryElems::<i16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        count,
        address_type::kI32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*const Graph, bool>);
            TSSimd256VerifyScope::ctor(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    __Cr_function_8eaa9::<*const Graph, bool>::__Cr_ctor_fn_void_fn_647_99f9e(
                        t_1.p(),
                        Some(TSSimd256VerifyScope::VerifyHaveOpcode_55),
                    );
                    t_1.live()
                },
                expected_result::kPass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp1,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    temp2,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    kExprLocalGet as u8,
                    param3,
                    kExprLocalGet as u8,
                    temp2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 58] as *const u8,
                __size_: 58,
            },
        );
    }
    let lanes = (kSimd128Size as usize / size_of::<i16>()) as u32;
    let range_1 = ValueHelper::GetVector_i16();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..lanes {
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add(lanes) as isize),
                    x,
                );
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i16>()) as u32 * 2) as isize),
                    y,
                );
                TestingModuleBuilder::WriteMemory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i16>()) as u32 * 3) as isize),
                    y,
                );
            }
            CommonWasmRunner_i32_i32_i32_i32::wasm_Call_i32_i32_i32_112ec(
                r as *mut CommonWasmRunner_i32_i32_i32_i32,
                0,
                32,
                64,
            );
            let expected_x = saturated_cast_u8_SaturationDefaultLimits_i16(x);
            let expected_y = saturated_cast_u8_SaturationDefaultLimits_i16(y);
            let output = memory.offset(((kSimd128Size as usize / size_of::<i16>()) as u32 * 4) as isize) as *mut u8;
            for i in 0..lanes {
                let _cmp = base_CmpEQImpl_T_T_424_16181(expected_x, *output.offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"expected_x == output[i]");
                let _cmp = base_CmpEQImpl_T_T_424_16181(expected_y, *output.offset(i.wrapping_add(lanes) as isize));
                rt::check!(_cmp, V8_Fatal, c"expected_y == output[i + lanes]");
                let _cmp = base_CmpEQImpl_T_T_424_16181(
                    expected_x,
                    *output.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i16>()) as u32 * 2) as isize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_x == output[i + lanes * 2]");
                let _cmp = base_CmpEQImpl_T_T_424_16181(
                    expected_y,
                    *output.offset(i.wrapping_add((kSimd128Size as usize / size_of::<i16>()) as u32 * 3) as isize),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_y == output[i + lanes * 3]");
            }
        }
    }
}

pub type ExpectedResult = i32;
pub mod expected_result {
    pub const kFail: i32 = 0;
    pub const kPass: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TSSimd256VerifyScope {
    pub check_pass_: bool,
    pub expected_: ExpectedResult,
    pub isolate_: *mut Isolate,
    pub verifier_: unique_ptr_WasmRevecVerifier,
}

impl rt::Destroy for TSSimd256VerifyScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TSSimd256VerifyScope) { TSSimd256VerifyScope::dtor(this) }
}

impl TSSimd256VerifyScope {
    #[inline]
    pub unsafe fn VerifyHaveAnySimd256Op(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            match (*op).opcode {
                opcode::kSimd256Constant => return true,
                opcode::kSimd256Extract128Lane => return true,
                opcode::kSimd256LoadTransform => return true,
                opcode::kSimd256Unary => return true,
                opcode::kSimd256Binop => return true,
                opcode::kSimd256Shift => return true,
                opcode::kSimd256Ternary => return true,
                opcode::kSimd256Splat => return true,
                opcode::kSimdPack128To256 => return true,
                opcode::kSimd256Shufd => return true,
                opcode::kSimd256Shufps => return true,
                opcode::kSimd256Unpack => return true,
                _ => {}
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpcode_55(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if (*op).opcode == 55 {
                return true;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpcode_51(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if (*op).opcode == 51 {
                return true;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpcode_52(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if (*op).opcode == 52 {
                return true;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpcode_56(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if (*op).opcode == 56 {
                return true;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpcode_60(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if (*op).opcode == 60 {
                return true;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpcode_61(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if (*op).opcode == 61 {
                return true;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpcode_54(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if (*op).opcode == 54 {
                return true;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpcode_62(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if (*op).opcode == 62 {
                return true;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpcode_59(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if (*op).opcode == 59 {
                return true;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpWithKind_Simd256BinopOp_72(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let t_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256BinopOp,
                { OperationT::<Simd256BinopOp>::turboshaft_opcode_a526e },
            >(op);
            if !t_op.is_null() {
                if (*t_op).kind == 72 {
                    return true;
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpWithKind_Simd256BinopOp_57(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let t_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256BinopOp,
                { OperationT::<Simd256BinopOp>::turboshaft_opcode_a526e },
            >(op);
            if !t_op.is_null() {
                if (*t_op).kind == 57 {
                    return true;
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpWithKind_Simd256SplatOp_4(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let t_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256SplatOp,
                { OperationT::<Simd256SplatOp>::turboshaft_opcode_54a17 },
            >(op);
            if !t_op.is_null() {
                if (*t_op).kind == 4 {
                    return true;
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpWithKind_Simd256SplatOp_5(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let t_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256SplatOp,
                { OperationT::<Simd256SplatOp>::turboshaft_opcode_54a17 },
            >(op);
            if !t_op.is_null() {
                if (*t_op).kind == 5 {
                    return true;
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpWithKind_Simd256SplatOp_6(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let t_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256SplatOp,
                { OperationT::<Simd256SplatOp>::turboshaft_opcode_54a17 },
            >(op);
            if !t_op.is_null() {
                if (*t_op).kind == 6 {
                    return true;
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpWithKind_Simd256SplatOp_1(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let t_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256SplatOp,
                { OperationT::<Simd256SplatOp>::turboshaft_opcode_54a17 },
            >(op);
            if !t_op.is_null() {
                if (*t_op).kind == 1 {
                    return true;
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpWithKind_Simd256SplatOp_2(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let t_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256SplatOp,
                { OperationT::<Simd256SplatOp>::turboshaft_opcode_54a17 },
            >(op);
            if !t_op.is_null() {
                if (*t_op).kind == 2 {
                    return true;
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpWithKind_Simd256SplatOp_3(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let t_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256SplatOp,
                { OperationT::<Simd256SplatOp>::turboshaft_opcode_54a17 },
            >(op);
            if !t_op.is_null() {
                if (*t_op).kind == 3 {
                    return true;
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpWithKind_Simd256SplatOp_0(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let t_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256SplatOp,
                { OperationT::<Simd256SplatOp>::turboshaft_opcode_54a17 },
            >(op);
            if !t_op.is_null() {
                if (*t_op).kind == 0 {
                    return true;
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpWithKind_Simd256TernaryOp_0(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let t_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256TernaryOp,
                { OperationT::<Simd256TernaryOp>::turboshaft_opcode_03dbf },
            >(op);
            if !t_op.is_null() {
                if (*t_op).kind == 0 {
                    return true;
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpWithKind_Simd256UnaryOp_20(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let t_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256UnaryOp,
                { OperationT::<Simd256UnaryOp>::turboshaft_opcode_06202 },
            >(op);
            if !t_op.is_null() {
                if (*t_op).kind == 20 {
                    return true;
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn VerifyHaveOpWithKind_Simd256UnaryOp_19(graph: *const Graph) -> bool {
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let t_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256UnaryOp,
                { OperationT::<Simd256UnaryOp>::turboshaft_opcode_06202 },
            >(op);
            if !t_op.is_null() {
                if (*t_op).kind == 19 {
                    return true;
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        raw_handler: *mut __Cr_function_8eaa9<*const Graph, bool>,
        expected: ExpectedResult,
    ) {
        (*this).check_pass_ = false;
        (*this).expected_ = expected;
        (*this).isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).verifier_ = unique_ptr_WasmRevecVerifier::new_157();
        rt::local!(handler, __Cr_function_703b7<*const __policy_storage, *const Graph>);
        __Cr_function_703b7::<*const __policy_storage, *const Graph>::__Cr_ctor_Lambda_void_Lambda_647_c2df1(
            handler,
            &mut rt::scoped(TSSimd256VerifyScope_ctor_Lambda {
                raw_handler: __Cr_function_8eaa9::<*const Graph, bool>::__Cr_new_function_fn_ref_68fef(raw_handler),
                this_: this,
            })
            .0,
        );
        let _handler = rt::guard(handler);
        unique_ptr_WasmRevecVerifier::op_assign_unique_ptr_WasmRevecVerifier_ref(
            &raw mut (*this).verifier_,
            &mut rt::scoped(make_unique_b91c(handler)).0,
        );
        (*this).isolate_ = WasmExecutionTestBase::InitIsolateOnce();
        Isolate::set_wasm_revec_verifier_for_test((*this).isolate_, (*this).verifier_.get());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TSSimd256VerifyScope_ctor_Lambda {
    pub raw_handler: __Cr_function_8eaa9<*const Graph, bool>,
    pub this_: *mut TSSimd256VerifyScope,
}

impl rt::Destroy for TSSimd256VerifyScope_ctor_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut TSSimd256VerifyScope_ctor_Lambda) { TSSimd256VerifyScope_ctor_Lambda::dtor(this) }
}

impl TSSimd256VerifyScope_ctor_Lambda {
    #[inline]
    pub unsafe fn internal_new_Lambda_ref_d65f9(p1: *const Self) -> Self {
        Self {
            raw_handler: __Cr_function_8eaa9::<*const Graph, bool>::__Cr_new_function_fn_ref_68fef(
                &raw const (*p1).raw_handler,
            ),
            this_: (*p1).this_,
        }
    }

    #[inline]
    pub unsafe fn internal_new_Lambda_ref_fd4cc(p1: *mut Self) -> Self {
        Self {
            raw_handler: __Cr_function_8eaa9::<*const Graph, bool>::__Cr_new_function_fn_ref_ac44e(
                &raw mut (*p1).raw_handler,
            ),
            this_: (*p1).this_,
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, graph: *const Graph) {
        (*(*this).this_).check_pass_ =
            __Cr_function_8eaa9::<*const Graph, bool>::__Cr_call_T_const_a7ced(&raw const (*this).raw_handler, graph);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_8eaa9::<*const Graph, bool>::__Cr_dtor_18783(&raw mut (*this).raw_handler);
    }
}

impl TSSimd256VerifyScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Isolate::set_wasm_revec_verifier_for_test((*this).isolate_, std::ptr::null_mut::<WasmRevecVerifier>());
        let _cmp = CmpEQImpl_bool_bool((*this).expected_ == expected_result::kPass, (*this).check_pass_);
        rt::check!(_cmp, V8_Fatal, c"expected_ == ExpectedResult::kPass == check_pass_");
        unique_ptr_WasmRevecVerifier::__Cr_dtor_38bd5(&raw mut (*this).verifier_);
    }
}

/// Generic expected value functions.
pub unsafe fn Negate_f64_void(a: f64) -> f64 { -a }

pub unsafe fn Negate_f32_void(a: f32) -> f32 { -a }

pub unsafe fn Minimum_f64(a: f64, b: f64) -> f64 { rt::min(a, b) }

pub unsafe fn Minimum_f32(a: f32, b: f32) -> f32 { rt::min(a, b) }

pub unsafe fn Minimum_i32(a: i32, b: i32) -> i32 { a.min(b) }

pub unsafe fn Minimum_i16(a: i16, b: i16) -> i16 { a.min(b) }

pub unsafe fn Minimum_i8(a: i8, b: i8) -> i8 { a.min(b) }

pub unsafe fn Maximum_f64(a: f64, b: f64) -> f64 { rt::max(a, b) }

pub unsafe fn Maximum_f32(a: f32, b: f32) -> f32 { rt::max(a, b) }

pub unsafe fn Maximum_i32(a: i32, b: i32) -> i32 { a.max(b) }

pub unsafe fn Maximum_i16(a: i16, b: i16) -> i16 { a.max(b) }

pub unsafe fn Maximum_i8(a: i8, b: i8) -> i8 { a.max(b) }

/// Test some values not included in the float inputs from value_helper. These
/// tests are useful for opcodes that are synthesized during code gen, like Min
/// and Max on ia32 and x64.
pub static nan_test_array: rt::Const<[u32; 11]> = rt::Const::new([
    0x7FC00000, 0xFFC00000, 0x7FFFFFFF, 0xFFFFFFFF, 0x7F876543, 0xFF876543, 0x7FA00000, 0x7F800000, 0xFF800000,
    0x3F800000, 0xBF800000,
]);

/// Test some values not included in the double inputs from value_helper. These
/// tests are useful for opcodes that are synthesized during code gen, like Min
/// and Max on ia32 and x64.
pub static double_nan_test_array: rt::Const<[usize; 12]> = rt::Const::new([
    0x7FF8000000000001,
    0xFFF8000000000001,
    0x7FF8000000000011,
    0xFFF8000000000011,
    0x7FF0000000000001,
    0xFFF0000000000001,
    0x7FF0000000000011,
    0xFFF0000000000011,
    0x7FF0000000000000,
    0xFFF0000000000000,
    0x3FF0000000000000,
    0xBFF0000000000000,
]);

/// Returns true if the platform can represent the result.
pub unsafe fn PlatformCanRepresent<T: Copy>(x: T) -> bool { true }
