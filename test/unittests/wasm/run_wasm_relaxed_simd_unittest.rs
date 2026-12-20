// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc

use crate::lib::array::array;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::math::Isnan;
use crate::lib::memory::{
    UniquePtrRunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest,
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEqImpl, check_eq, cmp_eq_impl_2, cmp_eq_impl_i8, v8_fatal};
use crate::src::base::memory::write_little_endian_value_ptr;
use crate::src::base::numerics::safe_conversions::{
    CheckedCast, IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type,
};
use crate::src::base::numerics::safe_conversions_impl::{
    Check, DstRangeRelationToSrcRangeImpl, DstRangeRelationToSrcRangeImplUnsigned,
};
use crate::src::base::overflowing_math::{add_with_wraparound, mul_with_wraparound_i32};
use crate::src::base::vector::{ConstVector, array_vector_const};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::common::globals::SIMD128_SIZE;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::value_type::WASM_S128;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{
    EXPR_F32X4_QFMA, EXPR_F32X4_QFMS, EXPR_F32X4_RELAXED_MAX, EXPR_F32X4_RELAXED_MIN, EXPR_F32X4_SPLAT,
    EXPR_F64X2_QFMA, EXPR_F64X2_QFMS, EXPR_F64X2_RELAXED_MAX, EXPR_F64X2_RELAXED_MIN, EXPR_F64X2_SPLAT,
    EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_I16X8_DOT_I8X16_I7X16_S, EXPR_I16X8_RELAXED_LANE_SELECT,
    EXPR_I16X8_RELAXED_Q15_MUL_RS, EXPR_I16X8_SPLAT, EXPR_I32X4_DOT_I8X16_I7X16_ADD_S, EXPR_I32X4_RELAXED_LANE_SELECT,
    EXPR_I32X4_RELAXED_TRUNC_F32X4_S, EXPR_I32X4_RELAXED_TRUNC_F32X4_U, EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO,
    EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO, EXPR_I32X4_SPLAT, EXPR_I32_CONST, EXPR_I64X2_RELAXED_LANE_SELECT,
    EXPR_I8X16_RELAXED_LANE_SELECT, EXPR_I8X16_RELAXED_SWIZZLE, EXPR_I8X16_SPLAT, EXPR_LOCAL_GET, EXPR_LOCAL_SET,
    EXPR_S128_CONST, EXPR_S128_LOAD_MEM, EXPR_S128_STORE_MEM, SIMD_PREFIX, WasmOpcode,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::value_helper::{GetVector_2, ValueHelper};
use crate::test_::common::wasm::wasm_macro_gen::{extract_prefixed_opcode_bytes, lane, lane_2, lane_3};
use crate::test_::common::wasm::wasm_run_utils::{
    AddMemoryElems, CommonWasmRunner, CommonWasmRunnerF32F32I32, CommonWasmRunnerF64F64I32, CommonWasmRunnerI16I16,
    CommonWasmRunnerI32I32I32, CommonWasmRunnerI8I8, CommonWasmRunnerI8I8I32, CommonWasmRunner_3, CreateSig, MakeParam,
    TestExecutionTier, TestingModuleBuilder, WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_i16;
use crate::test_::unittests::copies::src::utils::utils::saturate_rounding_q_mul;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner, WasmRunnerF32F32I32, WasmRunnerF64F64I32, WasmRunnerI16I16, WasmRunnerI32I32I32,
    WasmRunnerI8I8, WasmRunnerI8I8I32, WasmRunner_2,
};
use crate::test_::unittests::wasm::wasm_simd_utils::{
    ExpectedResult, TSSimd256VerifyScope, check_double_result, check_float_result, maximum_f32, maximum_f64,
    minimum_f32, minimum_f64, platform_can_represent, run_f32x4_bin_op_test, run_f32x8_bin_op_revec_test,
    run_f64x2_bin_op_test, run_f64x4_bin_op_revec_test,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

// Only used for qfma and qfms tests below.

/// FMOperation holds the params (a, b, c) for a Multiply-Add or
/// Multiply-Subtract operation, and the expected result if the operation was
/// fused, rounded only once for the entire operation, or unfused, rounded after
/// multiply and again after add/subtract.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FMOperation<T> {
    pub a: T,
    pub b: T,
    pub c: T,
    pub fused_result: T,
    pub unfused_result: T,
}

pub const LARGE_N: f64 = 1e200;

pub const LARGE_N_2: f32 = 1e20;

/// Fused Multiply-Add performs a * b + c.
pub static QFMA_ARRAY_F64: rt::Const<[FMOperation<f64>; 5]> = rt::Const::new([
    FMOperation::<f64> { a: 2.0, b: 3.0, c: 1.0, fused_result: 7.0, unfused_result: 7.0 },
    FMOperation::<f64> {
        a: LARGE_N,
        b: LARGE_N,
        c: f64::NEG_INFINITY,
        fused_result: f64::NEG_INFINITY,
        unfused_result: f64::NAN,
    },
    FMOperation::<f64> {
        a: -1e200,
        b: LARGE_N,
        c: f64::INFINITY,
        fused_result: f64::INFINITY,
        unfused_result: f64::NAN,
    },
    FMOperation::<f64> { a: 2.0, b: 3.0, c: f64::NAN, fused_result: f64::NAN, unfused_result: f64::NAN },
    FMOperation::<f64> {
        a: 2.0,
        b: 3.0,
        c: f64::from_bits(0xFFF8000000000000),
        fused_result: f64::NAN,
        unfused_result: f64::NAN,
    },
]);

pub static QFMA_ARRAY_F32: rt::Const<[FMOperation<f32>; 5]> = rt::Const::new([
    FMOperation::<f32> { a: 2.0, b: 3.0, c: 1.0, fused_result: 7.0, unfused_result: 7.0 },
    FMOperation::<f32> {
        a: LARGE_N_2,
        b: LARGE_N_2,
        c: f32::NEG_INFINITY,
        fused_result: f32::NEG_INFINITY,
        unfused_result: f32::NAN,
    },
    FMOperation::<f32> {
        a: -1e20,
        b: LARGE_N_2,
        c: f32::INFINITY,
        fused_result: f32::INFINITY,
        unfused_result: f32::NAN,
    },
    FMOperation::<f32> { a: 2.0, b: 3.0, c: f32::NAN, fused_result: f32::NAN, unfused_result: f32::NAN },
    FMOperation::<f32> {
        a: 2.0,
        b: 3.0,
        c: f32::from_bits(0xFFC00000),
        fused_result: f32::NAN,
        unfused_result: f32::NAN,
    },
]);

#[inline]
pub unsafe fn qfma_vector_f64() -> ConstVector<FMOperation<f64>> {
    array_vector_const::<FMOperation<f64>, 5>(QFMA_ARRAY_F64.p())
}

#[inline]
pub unsafe fn qfma_vector_f32() -> ConstVector<FMOperation<f32>> {
    array_vector_const::<FMOperation<f32>, 5>(QFMA_ARRAY_F32.p())
}

/// Fused Multiply-Subtract performs -(a * b) + c.
pub static QFMS_ARRAY_F64: rt::Const<[FMOperation<f64>; 5]> = rt::Const::new([
    FMOperation::<f64> { a: 2.0, b: 3.0, c: 1.0, fused_result: -5.0, unfused_result: -5.0 },
    FMOperation::<f64> {
        a: LARGE_N,
        b: LARGE_N,
        c: f64::INFINITY,
        fused_result: f64::INFINITY,
        unfused_result: f64::NAN,
    },
    FMOperation::<f64> {
        a: -1e200,
        b: LARGE_N,
        c: f64::NEG_INFINITY,
        fused_result: f64::NEG_INFINITY,
        unfused_result: f64::NAN,
    },
    FMOperation::<f64> { a: 2.0, b: 3.0, c: f64::NAN, fused_result: f64::NAN, unfused_result: f64::NAN },
    FMOperation::<f64> {
        a: 2.0,
        b: 3.0,
        c: f64::from_bits(0xFFF8000000000000),
        fused_result: f64::NAN,
        unfused_result: f64::NAN,
    },
]);

pub static QFMS_ARRAY_F32: rt::Const<[FMOperation<f32>; 5]> = rt::Const::new([
    FMOperation::<f32> { a: 2.0, b: 3.0, c: 1.0, fused_result: -5.0, unfused_result: -5.0 },
    FMOperation::<f32> {
        a: LARGE_N_2,
        b: LARGE_N_2,
        c: f32::INFINITY,
        fused_result: f32::INFINITY,
        unfused_result: f32::NAN,
    },
    FMOperation::<f32> {
        a: -1e20,
        b: LARGE_N_2,
        c: f32::NEG_INFINITY,
        fused_result: f32::NEG_INFINITY,
        unfused_result: f32::NAN,
    },
    FMOperation::<f32> { a: 2.0, b: 3.0, c: f32::NAN, fused_result: f32::NAN, unfused_result: f32::NAN },
    FMOperation::<f32> {
        a: 2.0,
        b: 3.0,
        c: f32::from_bits(0xFFC00000),
        fused_result: f32::NAN,
        unfused_result: f32::NAN,
    },
]);

#[inline]
pub unsafe fn qfms_vector_f64() -> ConstVector<FMOperation<f64>> {
    array_vector_const::<FMOperation<f64>, 5>(QFMS_ARRAY_F64.p())
}

#[inline]
pub unsafe fn qfms_vector_f32() -> ConstVector<FMOperation<f32>> {
    array_vector_const::<FMOperation<f32>, 5>(QFMS_ARRAY_F32.p())
}

pub unsafe fn expect_fused(tier: TestExecutionTier) -> bool {
    // Fused results only when fma3 feature is enabled, and running on TurboFan or
    // Liftoff (which can fall back to TurboFan if FMA is not implemented).
    CpuFeatures::is_supported(CpuFeature::FMA3)
        && (tier == test_execution_tier::TURBOFAN || tier == test_execution_tier::LIFTOFF)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32x4_qfma(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F32x4Qfma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    116,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                116,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_qfma_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32x4_qfma(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_qfma_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F32x4Qfma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    116,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                116,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_qfma_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f32x4_qfma(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerF32F32I32::construct(execution_tier));
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                value3,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_QFMA) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_QFMA) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 22] as *const u8,
            __size: 22,
        },
    );
    let range = qfma_vector_f32();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunnerF32F32I32::call(r as *mut CommonWasmRunnerF32F32I32, x.a, x.b, x.c);
        let expected: f32 = if expect_fused(execution_tier) { x.fused_result } else { x.unfused_result };
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..4i32 {
            let actual_lane = *array::<f32, 4>::index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
            // exact
            check_float_result(x.a, x.b, expected, actual_lane, true);
        }
    }
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_QFMA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMA_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest),
    pub setup: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_QFMA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest),
    pub setup: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32x4_qfms(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_QFMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_qfms_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_QFMS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F32x4Qfms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                141,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_qfms_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32x4_qfms(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_qfms_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F32x4Qfms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                141,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_qfms_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f32x4_qfms(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerF32F32I32::construct(execution_tier));
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                value3,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_QFMS) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_QFMS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 22] as *const u8,
            __size: 22,
        },
    );
    let range = qfms_vector_f32();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunnerF32F32I32::call(r as *mut CommonWasmRunnerF32F32I32, x.a, x.b, x.c);
        let expected: f32 = if expect_fused(execution_tier) { x.fused_result } else { x.unfused_result };
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..4i32 {
            let actual_lane = *array::<f32, 4>::index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
            // exact
            check_float_result(x.a, x.b, expected, actual_lane, true);
        }
    }
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_QFMS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest),
    pub setup: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_QFMS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest),
    pub setup: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64x2_qfma(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_qfma_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F64x2Qfma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    166,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                166,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_qfma_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64x2_qfma(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_qfma_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F64x2Qfma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    166,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                166,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_qfma_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f64x2_qfma(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerF64F64I32::construct(execution_tier));
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                value3,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_QFMA) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_QFMA) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 22] as *const u8,
            __size: 22,
        },
    );
    let range = qfma_vector_f64();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunnerF64F64I32::call(r as *mut CommonWasmRunnerF64F64I32, x.a, x.b, x.c);
        let expected: f64 = if expect_fused(execution_tier) { x.fused_result } else { x.unfused_result };
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..2i32 {
            let actual_lane = *array::<f64, 2>::index(&mut Simd128::to_f64x2(&raw const actual), i as usize);
            // exact
            check_double_result(x.a, x.b, expected, actual_lane, true);
        }
    }
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMA_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest),
    pub setup: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest),
    pub setup: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64x2_qfms(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_qfms_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F64x2Qfms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    191,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                191,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_qfms_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64x2_qfms(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_qfms_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F64x2Qfms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    191,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                191,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_qfms_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f64x2_qfms(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerF64F64I32::construct(execution_tier));
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                value3,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_QFMS) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_QFMS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 22] as *const u8,
            __size: 22,
        },
    );
    let range = qfms_vector_f64();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunnerF64F64I32::call(r as *mut CommonWasmRunnerF64F64I32, x.a, x.b, x.c);
        let expected: f64 = if expect_fused(execution_tier) { x.fused_result } else { x.unfused_result };
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..2i32 {
            let actual_lane = *array::<f64, 2>::index(&mut Simd128::to_f64x2(&raw const actual), i as usize);
            // exact
            check_double_result(x.a, x.b, expected, actual_lane, true);
        }
    }
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest),
    pub setup: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest),
    pub setup: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(scope_liftoff_only = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).liftoff_only, true));
        let execution_tier = test_execution_tier::LIFTOFF;
        rt::object!(r = WasmRunnerF32F32I32::construct(execution_tier));
        let local = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
        let g = TestingModuleBuilder::add_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_S128.to_value_type(),
        );
        let value1: u8 = 0;
        let value2: u8 = 1;
        let value3: u8 = 2;
        // Get the first arg from a local so that the register is blocked even
        // after the arguments have been popped off the stack. This ensures that
        // the first source register is not also the destination.
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    value1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    local,
                    EXPR_LOCAL_GET as u8,
                    local,
                    EXPR_LOCAL_GET as u8,
                    value2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    value3,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_QFMA) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_QFMA) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_GLOBAL_SET as u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 26] as *const u8,
                __size: 26,
            },
        );
        let range = qfma_vector_f32();
        for x in rt::values(range.begin(), range.end()) {
            CommonWasmRunnerF32F32I32::call(r as *mut CommonWasmRunnerF32F32I32, x.a, x.b, x.c);
            let expected: f32 = if expect_fused(execution_tier) { x.fused_result } else { x.unfused_result };
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..4i32 {
                let actual_lane = *array::<f32, 4>::index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
                // exact
                check_float_result(x.a, x.b, expected, actual_lane, true);
            }
        }
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_REGRESS_FMA_REG_LIFTOFF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_regress_fma_reg_liftoff_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_REGRESS_FMA_REG_LIFTOFF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasm_RegressFmaReg_liftoff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    216,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                216,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest>::new_run_wasm_relaxed_simd_test_run_wasm_regress_fma_reg_liftoff_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_REGRESS_FMA_REG_LIFTOFF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_REGRESS_FMA_REG_LIFTOFF_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Helper to convert an array of T into an array of uint8_t to be used a v128
/// constants.
pub unsafe fn as_uint8_u8(src: *const u8) -> array<u8, 16> {
    rt::local!(arr, array<u8, 16>);
    for i in 0..16usize {
        write_little_endian_value_ptr::<u8>(array::<u8, 16>::index(arr, 0).add(i), *src.add(i));
    }
    *arr
}

pub unsafe fn as_uint8<T: Copy, const N: usize>(src: *const T) -> array<u8, 16> {
    rt::local!(arr, array<u8, 16>);
    for i in 0..N {
        write_little_endian_value_ptr::<T>((array::<u8, 16>::index(arr, 0) as *mut T).add(i), *src.add(i));
    }
    *arr
}

pub unsafe fn relaxed_lane_select_test_u8(
    execution_tier: TestExecutionTier,
    v1: *const u8,
    v2: *const u8,
    s: *const u8,
    expected: *const u8,
    laneselect: WasmOpcode,
) {
    let mut lhs = as_uint8_u8(v1);
    let mut rhs = as_uint8_u8(v2);
    let mut mask = as_uint8_u8(s);
    rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
    let dst =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *array::<u8, 16>::index(&raw mut lhs, 0),
                *array::<u8, 16>::index(&raw mut lhs, 1),
                *array::<u8, 16>::index(&raw mut lhs, 2),
                *array::<u8, 16>::index(&raw mut lhs, 3),
                *array::<u8, 16>::index(&raw mut lhs, 4),
                *array::<u8, 16>::index(&raw mut lhs, 5),
                *array::<u8, 16>::index(&raw mut lhs, 6),
                *array::<u8, 16>::index(&raw mut lhs, 7),
                *array::<u8, 16>::index(&raw mut lhs, 8),
                *array::<u8, 16>::index(&raw mut lhs, 9),
                *array::<u8, 16>::index(&raw mut lhs, 10),
                *array::<u8, 16>::index(&raw mut lhs, 11),
                *array::<u8, 16>::index(&raw mut lhs, 12),
                *array::<u8, 16>::index(&raw mut lhs, 13),
                *array::<u8, 16>::index(&raw mut lhs, 14),
                *array::<u8, 16>::index(&raw mut lhs, 15),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *array::<u8, 16>::index(&raw mut rhs, 0),
                *array::<u8, 16>::index(&raw mut rhs, 1),
                *array::<u8, 16>::index(&raw mut rhs, 2),
                *array::<u8, 16>::index(&raw mut rhs, 3),
                *array::<u8, 16>::index(&raw mut rhs, 4),
                *array::<u8, 16>::index(&raw mut rhs, 5),
                *array::<u8, 16>::index(&raw mut rhs, 6),
                *array::<u8, 16>::index(&raw mut rhs, 7),
                *array::<u8, 16>::index(&raw mut rhs, 8),
                *array::<u8, 16>::index(&raw mut rhs, 9),
                *array::<u8, 16>::index(&raw mut rhs, 10),
                *array::<u8, 16>::index(&raw mut rhs, 11),
                *array::<u8, 16>::index(&raw mut rhs, 12),
                *array::<u8, 16>::index(&raw mut rhs, 13),
                *array::<u8, 16>::index(&raw mut rhs, 14),
                *array::<u8, 16>::index(&raw mut rhs, 15),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *array::<u8, 16>::index(&raw mut mask, 0),
                *array::<u8, 16>::index(&raw mut mask, 1),
                *array::<u8, 16>::index(&raw mut mask, 2),
                *array::<u8, 16>::index(&raw mut mask, 3),
                *array::<u8, 16>::index(&raw mut mask, 4),
                *array::<u8, 16>::index(&raw mut mask, 5),
                *array::<u8, 16>::index(&raw mut mask, 6),
                *array::<u8, 16>::index(&raw mut mask, 7),
                *array::<u8, 16>::index(&raw mut mask, 8),
                *array::<u8, 16>::index(&raw mut mask, 9),
                *array::<u8, 16>::index(&raw mut mask, 10),
                *array::<u8, 16>::index(&raw mut mask, 11),
                *array::<u8, 16>::index(&raw mut mask, 12),
                *array::<u8, 16>::index(&raw mut mask, 13),
                *array::<u8, 16>::index(&raw mut mask, 14),
                *array::<u8, 16>::index(&raw mut mask, 15),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 64] as *const u8,
            __size: 64,
        },
    );
    check_eq!(1, CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>), c"1 == r.Call()");
    let actual =
        WasmValue::to_s128(&TestingModuleBuilder::read_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), dst));
    for i in 0..16i32 {
        let actual_lane = *Simd128::bytes(&raw const actual).offset(i as isize);
        let _cmp = cmp_eq_impl_2(*expected.offset(i as isize), actual_lane);
        rt::check!(_cmp, v8_fatal, c"expected[i] == actual_lane");
    }
}

pub unsafe fn relaxed_lane_select_test<T: Copy, const N: usize, const ELEMS: i32>(
    execution_tier: TestExecutionTier,
    v1: *const T,
    v2: *const T,
    s: *const T,
    expected: *const T,
    laneselect: WasmOpcode,
) where
    T: CmpEqImpl<T>,
{
    let mut lhs = as_uint8::<T, N>(v1);
    let mut rhs = as_uint8::<T, N>(v2);
    let mut mask = as_uint8::<T, N>(s);
    rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
    let dst =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *array::<u8, 16>::index(&raw mut lhs, 0),
                *array::<u8, 16>::index(&raw mut lhs, 1),
                *array::<u8, 16>::index(&raw mut lhs, 2),
                *array::<u8, 16>::index(&raw mut lhs, 3),
                *array::<u8, 16>::index(&raw mut lhs, 4),
                *array::<u8, 16>::index(&raw mut lhs, 5),
                *array::<u8, 16>::index(&raw mut lhs, 6),
                *array::<u8, 16>::index(&raw mut lhs, 7),
                *array::<u8, 16>::index(&raw mut lhs, 8),
                *array::<u8, 16>::index(&raw mut lhs, 9),
                *array::<u8, 16>::index(&raw mut lhs, 10),
                *array::<u8, 16>::index(&raw mut lhs, 11),
                *array::<u8, 16>::index(&raw mut lhs, 12),
                *array::<u8, 16>::index(&raw mut lhs, 13),
                *array::<u8, 16>::index(&raw mut lhs, 14),
                *array::<u8, 16>::index(&raw mut lhs, 15),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *array::<u8, 16>::index(&raw mut rhs, 0),
                *array::<u8, 16>::index(&raw mut rhs, 1),
                *array::<u8, 16>::index(&raw mut rhs, 2),
                *array::<u8, 16>::index(&raw mut rhs, 3),
                *array::<u8, 16>::index(&raw mut rhs, 4),
                *array::<u8, 16>::index(&raw mut rhs, 5),
                *array::<u8, 16>::index(&raw mut rhs, 6),
                *array::<u8, 16>::index(&raw mut rhs, 7),
                *array::<u8, 16>::index(&raw mut rhs, 8),
                *array::<u8, 16>::index(&raw mut rhs, 9),
                *array::<u8, 16>::index(&raw mut rhs, 10),
                *array::<u8, 16>::index(&raw mut rhs, 11),
                *array::<u8, 16>::index(&raw mut rhs, 12),
                *array::<u8, 16>::index(&raw mut rhs, 13),
                *array::<u8, 16>::index(&raw mut rhs, 14),
                *array::<u8, 16>::index(&raw mut rhs, 15),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *array::<u8, 16>::index(&raw mut mask, 0),
                *array::<u8, 16>::index(&raw mut mask, 1),
                *array::<u8, 16>::index(&raw mut mask, 2),
                *array::<u8, 16>::index(&raw mut mask, 3),
                *array::<u8, 16>::index(&raw mut mask, 4),
                *array::<u8, 16>::index(&raw mut mask, 5),
                *array::<u8, 16>::index(&raw mut mask, 6),
                *array::<u8, 16>::index(&raw mut mask, 7),
                *array::<u8, 16>::index(&raw mut mask, 8),
                *array::<u8, 16>::index(&raw mut mask, 9),
                *array::<u8, 16>::index(&raw mut mask, 10),
                *array::<u8, 16>::index(&raw mut mask, 11),
                *array::<u8, 16>::index(&raw mut mask, 12),
                *array::<u8, 16>::index(&raw mut mask, 13),
                *array::<u8, 16>::index(&raw mut mask, 14),
                *array::<u8, 16>::index(&raw mut mask, 15),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 64] as *const u8,
            __size: 64,
        },
    );
    check_eq!(1, CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>), c"1 == r.Call()");
    let actual =
        WasmValue::to_s128(&TestingModuleBuilder::read_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), dst));
    for i in 0..ELEMS {
        let actual_lane = *(Simd128::bytes(&raw const actual) as *const T).offset(i as isize);
        let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(*expected.offset(i as isize), actual_lane);
        rt::check!(_cmp, v8_fatal, c"expected[i] == actual_lane");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i8x16_relaxed_lane_select(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i8x16_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_LANE_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I8x16RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    283,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                283,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i8x16_relaxed_lane_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i8x16_relaxed_lane_select(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i8x16_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_LANE_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I8x16RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    283,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                283,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i8x16_relaxed_lane_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i8x16_relaxed_lane_select(execution_tier: TestExecutionTier) {
    relaxed_lane_select_test_u8(
        execution_tier,
        RUN_WASM_I8X16_RELAXED_LANE_SELECT_V1.p() as *const u8,
        RUN_WASM_I8X16_RELAXED_LANE_SELECT_V2.p() as *const u8,
        RUN_WASM_I8X16_RELAXED_LANE_SELECT_S.p() as *const u8,
        RUN_WASM_I8X16_RELAXED_LANE_SELECT_EXPECTED.p() as *const u8,
        EXPR_I8X16_RELAXED_LANE_SELECT,
    );
}

pub static RUN_WASM_I8X16_RELAXED_LANE_SELECT_V1: rt::Const<[u8; 16]> =
    rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);

pub static RUN_WASM_I8X16_RELAXED_LANE_SELECT_V2: rt::Const<[u8; 16]> =
    rt::Const::new([16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31]);

pub static RUN_WASM_I8X16_RELAXED_LANE_SELECT_S: rt::Const<[u8; 16]> =
    rt::Const::new([0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF]);

pub static RUN_WASM_I8X16_RELAXED_LANE_SELECT_EXPECTED: rt::Const<[u8; 16]> =
    rt::Const::new([16, 1, 18, 3, 20, 5, 22, 7, 24, 9, 26, 11, 28, 13, 30, 15]);

impl RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_LANE_SELECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_LANE_SELECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i16x8_relaxed_lane_select(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i16x8_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_LANE_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I16x8RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    297,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                297,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i16x8_relaxed_lane_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i16x8_relaxed_lane_select(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i16x8_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_LANE_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I16x8RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    297,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                297,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i16x8_relaxed_lane_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i16x8_relaxed_lane_select(execution_tier: TestExecutionTier) {
    let mut v1: [u16; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut v2: [u16; 8] = [8, 9, 10, 11, 12, 13, 14, 15];
    let mut s: [u16; 8] = [0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF];
    relaxed_lane_select_test::<u16, 8, 8>(
        execution_tier,
        &raw mut v1 as *const u16,
        &raw mut v2 as *const u16,
        &raw mut s as *const u16,
        RUN_WASM_I16X8_RELAXED_LANE_SELECT_EXPECTED.p() as *const u16,
        EXPR_I16X8_RELAXED_LANE_SELECT,
    );
}

pub static RUN_WASM_I16X8_RELAXED_LANE_SELECT_EXPECTED: rt::Const<[u16; 8]> =
    rt::Const::new([8, 1, 10, 3, 12, 5, 14, 7]);

impl RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_LANE_SELECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_LANE_SELECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32x4_relaxed_lane_select(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_LANE_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32x4RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    307,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                307,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_lane_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32x4_relaxed_lane_select(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_LANE_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32x4RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    307,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                307,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_lane_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32x4_relaxed_lane_select(execution_tier: TestExecutionTier) {
    let mut v1: [u32; 4] = [0, 1, 2, 3];
    let mut v2: [u32; 4] = [4, 5, 6, 7];
    let mut s: [u32; 4] = [0, 0xFFFF_FFFF, 0, 0xFFFF_FFFF];
    relaxed_lane_select_test::<u32, 4, 4>(
        execution_tier,
        &raw mut v1 as *const u32,
        &raw mut v2 as *const u32,
        &raw mut s as *const u32,
        RUN_WASM_I32X4_RELAXED_LANE_SELECT_EXPECTED.p() as *const u32,
        EXPR_I32X4_RELAXED_LANE_SELECT,
    );
}

pub static RUN_WASM_I32X4_RELAXED_LANE_SELECT_EXPECTED: rt::Const<[u32; 4]> = rt::Const::new([4, 1, 6, 3]);

impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_LANE_SELECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_LANE_SELECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64x2_relaxed_lane_select(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I64X2_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i64x2_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I64X2_RELAXED_LANE_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64x2RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    317,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                317,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i64x2_relaxed_lane_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64x2_relaxed_lane_select(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I64X2_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i64x2_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I64X2_RELAXED_LANE_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64x2RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    317,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                317,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i64x2_relaxed_lane_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64x2_relaxed_lane_select(execution_tier: TestExecutionTier) {
    let mut v1: [usize; 2] = [0, 1];
    let mut v2: [usize; 2] = [2, 3];
    let mut s: [usize; 2] = [0, 0xFFFF_FFFF_FFFF_FFFF];
    relaxed_lane_select_test::<usize, 2, 2>(
        execution_tier,
        &raw mut v1 as *const usize,
        &raw mut v2 as *const usize,
        &raw mut s as *const usize,
        RUN_WASM_I64X2_RELAXED_LANE_SELECT_EXPECTED.p() as *const usize,
        EXPR_I64X2_RELAXED_LANE_SELECT,
    );
}

pub static RUN_WASM_I64X2_RELAXED_LANE_SELECT_EXPECTED: rt::Const<[usize; 2]> = rt::Const::new([2, 1]);

impl RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I64X2_RELAXED_LANE_SELECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I64X2_RELAXED_LANE_SELECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I64X2_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I64X2_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32x4_relaxed_min(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_relaxed_min_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F32x4RelaxedMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    327,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                327,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_relaxed_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32x4_relaxed_min(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_relaxed_min_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F32x4RelaxedMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    327,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                327,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_relaxed_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f32x4_relaxed_min(execution_tier: TestExecutionTier) {
    run_f32x4_bin_op_test(execution_tier, EXPR_F32X4_RELAXED_MIN, Some(minimum_f32));
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MIN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MIN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32x4_relaxed_max(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_relaxed_max_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F32x4RelaxedMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    331,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                331,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_relaxed_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32x4_relaxed_max(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_relaxed_max_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F32x4RelaxedMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    331,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                331,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_relaxed_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f32x4_relaxed_max(execution_tier: TestExecutionTier) {
    run_f32x4_bin_op_test(execution_tier, EXPR_F32X4_RELAXED_MAX, Some(maximum_f32));
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MAX_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MAX_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64x2_relaxed_min(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_relaxed_min_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F64x2RelaxedMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    335,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                335,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                335,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_relaxed_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64x2_relaxed_min(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_relaxed_min_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F64x2RelaxedMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    335,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                335,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                335,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_relaxed_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f64x2_relaxed_min(execution_tier: TestExecutionTier) {
    run_f64x2_bin_op_test(execution_tier, EXPR_F64X2_RELAXED_MIN, Some(minimum_f64));
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MIN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MIN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64x2_relaxed_max(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_relaxed_max_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F64x2RelaxedMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    339,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                339,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                339,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_relaxed_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64x2_relaxed_max(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_relaxed_max_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F64x2RelaxedMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    339,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                339,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                339,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_relaxed_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f64x2_relaxed_max(execution_tier: TestExecutionTier) {
    run_f64x2_bin_op_test(execution_tier, EXPR_F64X2_RELAXED_MAX, Some(maximum_f64));
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MAX_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MAX_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// For relaxed trunc instructions, don't test out of range values.
/// FloatType comes later so caller can rely on template argument deduction and
/// just pass IntType.
pub unsafe fn should_skip_testing_constant<FloatType: Copy, IntType: Copy, T: Copy>(x: FloatType) -> bool
where
    FloatType: Isnan,
    T: Check<FloatType>,
{
    <FloatType as Isnan>::isnan(x)
        || !is_value_in_range_for_numeric_type::<
            FloatType,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<IntType, FloatType>,
            0,
            T,
        >(x)
        || !platform_can_represent::<FloatType>(x)
}

pub unsafe fn int_relaxed_trunc_float_test<FloatType: Copy, IntType: Copy, T: Copy>(
    execution_tier: TestExecutionTier,
    trunc_op: WasmOpcode,
    splat_op: WasmOpcode,
) where
    WasmRunnerBase: CreateSig<i32, FloatType>,
    ValueHelper: GetVector_2<FloatType>,
    FloatType: Isnan + CheckedCast<IntType>,
    T: Check<FloatType>,
    CommonWasmRunner<i32, FloatType>: MakeParam<FloatType>,
    IntType: CmpEqImpl<IntType>,
{
    rt::object!(r = WasmRunner::<i32, FloatType>::construct(execution_tier));
    let g0 =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    let lanes = (SIMD128_SIZE as usize / size_of::<FloatType>()) as i32;
    // global[0] = trunc(splat(local[0])).
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(splat_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(trunc_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    let range = <ValueHelper as GetVector_2<FloatType>>::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        if should_skip_testing_constant::<FloatType, IntType, T>(x) {
            continue;
        }
        check_eq!(
            1,
            CommonWasmRunner::<i32, FloatType>::call(r as *mut CommonWasmRunner<i32, FloatType>, x),
            c"1 == r.Call(x)"
        );
        let expected = <FloatType as CheckedCast<IntType>>::checked_cast(x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g0,
        ));
        for i in 0..lanes {
            let actual_lane = *(Simd128::bytes(&raw const actual) as *const IntType).offset(i as isize);
            let _cmp = <IntType as CmpEqImpl<IntType>>::cmp_eq_impl(expected, actual_lane);
            rt::check!(_cmp, v8_fatal, c"expected == actual_lane");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i32x4_relaxed_trunc_f64x2_s_zero(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f64x2_s_zero_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                381,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f64x2_s_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i32x4_relaxed_trunc_f64x2_s_zero(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f64x2_s_zero_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                381,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f64x2_s_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32x4_relaxed_trunc_f64x2_s_zero(execution_tier: TestExecutionTier) {
    int_relaxed_trunc_float_test::<f64, i32, DstRangeRelationToSrcRangeImpl<i32, f64>>(
        execution_tier,
        EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO,
        EXPR_F64X2_SPLAT,
    );
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i32x4_relaxed_trunc_f64x2_u_zero(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f64x2_u_zero_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    386,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                386,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f64x2_u_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i32x4_relaxed_trunc_f64x2_u_zero(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f64x2_u_zero_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    386,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                386,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f64x2_u_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32x4_relaxed_trunc_f64x2_u_zero(execution_tier: TestExecutionTier) {
    int_relaxed_trunc_float_test::<f64, u32, DstRangeRelationToSrcRangeImplUnsigned<u32, f64>>(
        execution_tier,
        EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO,
        EXPR_F64X2_SPLAT,
    );
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32x4_relaxed_trunc_f32x4_s(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_S_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f32x4_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32x4RelaxedTruncF32x4S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    391,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                391,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f32x4_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32x4_relaxed_trunc_f32x4_s(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_S_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f32x4_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32x4RelaxedTruncF32x4S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    391,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                391,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f32x4_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32x4_relaxed_trunc_f32x4_s(execution_tier: TestExecutionTier) {
    int_relaxed_trunc_float_test::<f32, i32, DstRangeRelationToSrcRangeImpl<i32, f32>>(
        execution_tier,
        EXPR_I32X4_RELAXED_TRUNC_F32X4_S,
        EXPR_F32X4_SPLAT,
    );
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_S_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_S_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32x4_relaxed_trunc_f32x4_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f32x4_u_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32x4RelaxedTruncF32x4U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    396,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                396,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                396,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f32x4_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32x4_relaxed_trunc_f32x4_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f32x4_u_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32x4RelaxedTruncF32x4U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    396,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                396,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                396,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f32x4_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32x4_relaxed_trunc_f32x4_u(execution_tier: TestExecutionTier) {
    int_relaxed_trunc_float_test::<f32, u32, DstRangeRelationToSrcRangeImplUnsigned<u32, f32>>(
        execution_tier,
        EXPR_I32X4_RELAXED_TRUNC_F32X4_U,
        EXPR_F32X4_SPLAT,
    );
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i8x16_relaxed_swizzle(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_SWIZZLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i8x16_relaxed_swizzle_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_SWIZZLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I8x16RelaxedSwizzle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    401,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                401,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i8x16_relaxed_swizzle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i8x16_relaxed_swizzle(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_SWIZZLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i8x16_relaxed_swizzle_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_SWIZZLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I8x16RelaxedSwizzle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    401,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                401,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i8x16_relaxed_swizzle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i8x16_relaxed_swizzle(execution_tier: TestExecutionTier) {
    // Output is only defined for indices in the range [0,15].
    rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
    let dst =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    let src =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    let indices =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_GLOBAL_GET as u8,
                1,
                EXPR_GLOBAL_GET as u8,
                2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_RELAXED_SWIZZLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_RELAXED_SWIZZLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 11] as *const u8,
            __size: 11,
        },
    );
    rt::local!(src_val, array<i8, 16>);
    rt::local!(indices_val, array<i8, 16>);
    for i in 0..RUN_WASM_I8X16_RELAXED_SWIZZLE_ELEMS {
        lane!(src_val, i as usize) = (RUN_WASM_I8X16_RELAXED_SWIZZLE_ELEMS - i - 1) as i8;
        lane!(indices_val, i as usize) = (RUN_WASM_I8X16_RELAXED_SWIZZLE_ELEMS - i - 1) as i8;
    }
    TestingModuleBuilder::write_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), src, {
        rt::local!(v = WasmValue::construct_from_simd128(Simd128::with_val_i8(*src_val)));
        *v
    });
    TestingModuleBuilder::write_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), indices, {
        rt::local!(v = WasmValue::construct_from_simd128(Simd128::with_val_i8(*indices_val)));
        *v
    });
    check_eq!(1, CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>), c"1 == r.Call()");
    let actual =
        WasmValue::to_s128(&TestingModuleBuilder::read_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), dst));
    for i in 0..RUN_WASM_I8X16_RELAXED_SWIZZLE_ELEMS {
        let _cmp = cmp_eq_impl_i8(lane!(&mut Simd128::to_i8x16(&raw const actual), i as usize), i);
        rt::check!(_cmp, v8_fatal, c"actual.to_i8x16()[i] == i");
    }
}

pub const RUN_WASM_I8X16_RELAXED_SWIZZLE_ELEMS: i32 = (SIMD128_SIZE as usize / size_of::<u8>()) as i32;

impl RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_SWIZZLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_SWIZZLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_SWIZZLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_SWIZZLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i16x8_relaxed_q15_mul_rs(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_Q15_MUL_RS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i16x8_relaxed_q15_mul_rs_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_Q15_MUL_RS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I16x8RelaxedQ15MulRS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    427,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                427,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i16x8_relaxed_q15_mul_rs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i16x8_relaxed_q15_mul_rs(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_Q15_MUL_RS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i16x8_relaxed_q15_mul_rs_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_Q15_MUL_RS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I16x8RelaxedQ15MulRS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    427,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                427,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i16x8_relaxed_q15_mul_rs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i16x8_relaxed_q15_mul_rs(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerI16I16::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_RELAXED_Q15_MUL_RS) as u8 & (1u8 << 7).wrapping_sub(1))
                    | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_RELAXED_Q15_MUL_RS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::get_vector_i16();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector_i16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            // Results are dependent on the underlying hardware when both inputs are
            // INT16_MIN, we could do something specific to test for x64/ARM behavior
            // but predictably other supported V8 platforms will have to test specific
            // behavior in that case, given that the lowering is fairly
            // straighforward, and occurence of this in higher level programs is rare,
            // this is okay to skip.
            if x as i32 == -32767 - 1 && y as i32 == -32767 - 1 {
                break;
            }
            CommonWasmRunnerI16I16::call(r as *mut CommonWasmRunnerI16I16, x, y);
            let expected = saturate_rounding_q_mul(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..8i32 {
                let _cmp = cmp_eq_impl_i16(expected, lane_3!(&mut Simd128::to_i16x8(&raw const actual), i as usize));
                rt::check!(_cmp, v8_fatal, c"expected == actual.to_i16x8()[i]");
            }
        }
    }
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_Q15_MUL_RS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_Q15_MUL_RS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_Q15_MUL_RS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_Q15_MUL_RS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i16x8_dot_i8x16_i7x16_s(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_DOT_I8X16_I7X16_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i16x8_dot_i8x16_i7x16_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_DOT_I8X16_I7X16_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I16x8DotI8x16I7x16S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    461,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                461,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                461,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i16x8_dot_i8x16_i7x16_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i16x8_dot_i8x16_i7x16_s(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_DOT_I8X16_I7X16_S_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i16x8_dot_i8x16_i7x16_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_DOT_I8X16_I7X16_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I16x8DotI8x16I7x16S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    461,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                461,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                461,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i16x8_dot_i8x16_i7x16_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i16x8_dot_i8x16_i7x16_s(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerI8I8::construct(execution_tier));
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_DOT_I8X16_I7X16_S) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_DOT_I8X16_I7X16_S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunnerI8I8::call(r as *mut CommonWasmRunnerI8I8, x, y & 0x7F);
            // * 2 because we of (x*y) + (x*y) = 2*x*y
            let expected = mul_with_wraparound_i32(x as i32 * (y & 0x7F) as i32, 2) as i16;
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..8i32 {
                let _cmp = cmp_eq_impl_i16(expected, lane_3!(&mut Simd128::to_i16x8(&raw const actual), i as usize));
                rt::check!(_cmp, v8_fatal, c"expected == actual.to_i16x8()[i]");
            }
        }
    }
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_DOT_I8X16_I7X16_S_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_DOT_I8X16_I7X16_S_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_DOT_I8X16_I7X16_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_DOT_I8X16_I7X16_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32x4_dot_i8x16_i7x16_add_s(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_dot_i8x16_i7x16_add_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32x4DotI8x16I7x16AddS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    487,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                487,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_dot_i8x16_i7x16_add_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32x4_dot_i8x16_i7x16_add_s(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_dot_i8x16_i7x16_add_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32x4DotI8x16I7x16AddS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    487,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                487,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_dot_i8x16_i7x16_add_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32x4_dot_i8x16_i7x16_add_s(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerI8I8I32::construct(execution_tier));
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp3 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                value3,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp3,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp3,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_DOT_I8X16_I7X16_ADD_S) as u8 & (1u8 << 7).wrapping_sub(1))
                    | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_DOT_I8X16_I7X16_ADD_S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 34] as *const u8,
            __size: 34,
        },
    );
    let range = ValueHelper::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            let range_3 = ValueHelper::get_vector_i32();
            for z in rt::values(range_3.begin(), range_3.end()) {
                let expected = add_with_wraparound(mul_with_wraparound_i32(x as i32 * (y & 0x7F) as i32, 4), z);
                CommonWasmRunnerI8I8I32::call(r as *mut CommonWasmRunnerI8I8I32, x, y & 0x7F, z);
                let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g,
                ));
                for i in 0..4i32 {
                    check_eq!(
                        expected,
                        lane_2!(&mut Simd128::to_i32x4(&raw const actual), i as usize),
                        c"expected == actual.to_i32x4()[i]"
                    );
                }
            }
        }
    }
}

impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::object!(
            scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true)
        );
        rt::object!(r = WasmRunnerF32F32I32::construct(test_execution_tier::TURBOFAN));
        let memory = TestingModuleBuilder::add_memory_elems::<f32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            8,
            AddressType::I32,
        );
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_QFMA) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_QFMA) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_QFMA) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_QFMA) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    16u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 52] as *const u8,
                __size: 52,
            },
        );
        let range = qfma_vector_f32();
        for x in rt::values(range.begin(), range.end()) {
            CommonWasmRunnerF32F32I32::call(r as *mut CommonWasmRunnerF32F32I32, x.a, x.b, x.c);
            let expected: f32 =
                if expect_fused(test_execution_tier::TURBOFAN) { x.fused_result } else { x.unfused_result };
            for i in 0..4i32 {
                let actual0 = TestingModuleBuilder::read_memory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                );
                let actual1 = TestingModuleBuilder::read_memory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(4).offset(i as isize),
                );
                // exact
                check_float_result(x.a, x.b, expected, actual0, true);
                // exact
                check_float_result(x.a, x.b, expected, actual1, true);
            }
        }
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMA_TURBOFAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_f32x8_qfma_turbofan_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMA_TURBOFAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasm_F32x8Qfma_turbofan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    519,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                519,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                519,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest>::new_run_wasm_relaxed_simd_test_run_wasm_f32x8_qfma_turbofan_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMA_TURBOFAN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest),
    pub setup: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMA_TURBOFAN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::object!(
            scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true)
        );
        rt::object!(r = WasmRunnerF32F32I32::construct(test_execution_tier::TURBOFAN));
        let memory = TestingModuleBuilder::add_memory_elems::<f32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            8,
            AddressType::I32,
        );
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_QFMS) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_QFMS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_QFMS) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_QFMS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    16u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 52] as *const u8,
                __size: 52,
            },
        );
        let range = qfms_vector_f32();
        for x in rt::values(range.begin(), range.end()) {
            CommonWasmRunnerF32F32I32::call(r as *mut CommonWasmRunnerF32F32I32, x.a, x.b, x.c);
            let expected: f32 =
                if expect_fused(test_execution_tier::TURBOFAN) { x.fused_result } else { x.unfused_result };
            for i in 0..4i32 {
                let actual0 = TestingModuleBuilder::read_memory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                );
                let actual1 = TestingModuleBuilder::read_memory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(4).offset(i as isize),
                );
                // exact
                check_float_result(x.a, x.b, expected, actual0, true);
                // exact
                check_float_result(x.a, x.b, expected, actual1, true);
            }
        }
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMS_TURBOFAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_f32x8_qfms_turbofan_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMS_TURBOFAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasm_F32x8Qfms_turbofan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest>::new_run_wasm_relaxed_simd_test_run_wasm_f32x8_qfms_turbofan_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMS_TURBOFAN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest),
    pub setup: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMS_TURBOFAN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::object!(
            scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true)
        );
        rt::object!(r = WasmRunnerF64F64I32::construct(test_execution_tier::TURBOFAN));
        let memory = TestingModuleBuilder::add_memory_elems::<f64>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            4,
            AddressType::I32,
        );
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_QFMA) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_QFMA) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_QFMA) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_QFMA) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    16u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 52] as *const u8,
                __size: 52,
            },
        );
        let range = qfma_vector_f64();
        for x in rt::values(range.begin(), range.end()) {
            CommonWasmRunnerF64F64I32::call(r as *mut CommonWasmRunnerF64F64I32, x.a, x.b, x.c);
            let expected: f64 =
                if expect_fused(test_execution_tier::TURBOFAN) { x.fused_result } else { x.unfused_result };
            for i in 0..2i32 {
                let actual0 = TestingModuleBuilder::read_memory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                );
                let actual1 = TestingModuleBuilder::read_memory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(2).offset(i as isize),
                );
                // exact
                check_float_result(x.a as f32, x.b as f32, expected as f32, actual0 as f32, true);
                // exact
                check_float_result(x.a as f32, x.b as f32, expected as f32, actual1 as f32, true);
            }
        }
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMA_TURBOFAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_f64x4_qfma_turbofan_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMA_TURBOFAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasm_F64x4Qfma_turbofan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    593,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                593,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                593,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest>::new_run_wasm_relaxed_simd_test_run_wasm_f64x4_qfma_turbofan_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMA_TURBOFAN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest),
    pub setup: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMA_TURBOFAN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::object!(
            scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true)
        );
        rt::object!(r = WasmRunnerF64F64I32::construct(test_execution_tier::TURBOFAN));
        let memory = TestingModuleBuilder::add_memory_elems::<f64>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            4,
            AddressType::I32,
        );
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_QFMS) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_QFMS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F64X2_QFMS) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F64X2_QFMS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    16u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 52] as *const u8,
                __size: 52,
            },
        );
        let range = qfms_vector_f64();
        for x in rt::values(range.begin(), range.end()) {
            CommonWasmRunnerF64F64I32::call(r as *mut CommonWasmRunnerF64F64I32, x.a, x.b, x.c);
            let expected: f64 =
                if expect_fused(test_execution_tier::TURBOFAN) { x.fused_result } else { x.unfused_result };
            for i in 0..2i32 {
                let actual0 = TestingModuleBuilder::read_memory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                );
                let actual1 = TestingModuleBuilder::read_memory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(2).offset(i as isize),
                );
                // exact
                check_float_result(x.a as f32, x.b as f32, expected as f32, actual0 as f32, true);
                // exact
                check_float_result(x.a as f32, x.b as f32, expected as f32, actual1 as f32, true);
            }
        }
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMS_TURBOFAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_f64x4_qfms_turbofan_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMS_TURBOFAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasm_F64x4Qfms_turbofan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    630,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                630,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                630,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest>::new_run_wasm_relaxed_simd_test_run_wasm_f64x4_qfms_turbofan_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMS_TURBOFAN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest),
    pub setup: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMS_TURBOFAN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn relaxed_lane_select_revec_test<T: Copy, const ELEMS: i32>(
    l1: *const T,
    l2: *const T,
    r1: *const T,
    r2: *const T,
    s1: *const T,
    s2: *const T,
    expected: *const T,
    laneselect: WasmOpcode,
) where
    TestingModuleBuilder: AddMemoryElems<T>,
    T: CmpEqImpl<T>,
{
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    let vector_gap = (16 / size_of::<T>()) as i32;
    rt::object!(r = WasmRunnerI32I32I32::construct(test_execution_tier::TURBOFAN));
    let memory = <TestingModuleBuilder as AddMemoryElems<T>>::add_memory_elems(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (8 * vector_gap) as u32,
        AddressType::I32,
    );
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let param4: u8 = 3;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                param1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                param2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                param3,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                param1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                offset,
                EXPR_LOCAL_GET as u8,
                param2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                offset,
                EXPR_LOCAL_GET as u8,
                param3,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                offset,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                param4,
                EXPR_LOCAL_GET as u8,
                temp1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                param4,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                offset,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 72] as *const u8,
            __size: 72,
        },
    );
    for i in 0..(16 / size_of::<T>()) as i32 {
        TestingModuleBuilder::write_memory::<T>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset((0 * vector_gap + i) as isize),
            *l1.offset(i as isize),
        );
        TestingModuleBuilder::write_memory::<T>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset((1 * vector_gap + i) as isize),
            *l2.offset(i as isize),
        );
        TestingModuleBuilder::write_memory::<T>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset((2 * vector_gap + i) as isize),
            *r1.offset(i as isize),
        );
        TestingModuleBuilder::write_memory::<T>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset((3 * vector_gap + i) as isize),
            *r2.offset(i as isize),
        );
        TestingModuleBuilder::write_memory::<T>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset((4 * vector_gap + i) as isize),
            *s1.offset(i as isize),
        );
        TestingModuleBuilder::write_memory::<T>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset((5 * vector_gap + i) as isize),
            *s2.offset(i as isize),
        );
    }
    check_eq!(
        1,
        CommonWasmRunnerI32I32I32::call(r as *mut CommonWasmRunnerI32I32I32, 0, 32, 64, 96),
        c"1 == r.Call(0, 32, 64, 96)"
    );
    for i in 0..2i32 * ELEMS {
        let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(
            *expected.offset(i as isize),
            *memory.offset((6 * vector_gap + i) as isize),
        );
        rt::check!(_cmp, v8_fatal, c"expected[i] == memory[6 * vector_gap + i]");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut l1: [usize; 2] = [0, 1];
        let mut l2: [usize; 2] = [2, 3];
        let mut r1: [usize; 2] = [4, 5];
        let mut r2: [usize; 2] = [6, 7];
        let mut s1: [usize; 2] = [0, 0xFFFF_FFFF_FFFF_FFFF];
        let mut s2: [usize; 2] = [0xFFFF_FFFF_FFFF_FFFF, 0];
        relaxed_lane_select_revec_test::<usize, 2>(
            &raw mut l1 as *const usize,
            &raw mut l2 as *const usize,
            &raw mut r1 as *const usize,
            &raw mut r2 as *const usize,
            &raw mut s1 as *const usize,
            &raw mut s2 as *const usize,
            TEST_BODY_EXPECTED.p() as *const usize,
            EXPR_I64X2_RELAXED_LANE_SELECT,
        );
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I64X4_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_i64x4_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I64X4_RELAXED_LANE_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasm_I64x4RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    720,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                720,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                720,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_i64x4_relaxed_lane_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_EXPECTED: rt::Const<[usize; 4]> = rt::Const::new([4, 1, 2, 7]);

impl RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I64X4_RELAXED_LANE_SELECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I64X4_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut l1: [u32; 4] = [0, 1, 2, 3];
        let mut l2: [u32; 4] = [8, 9, 10, 11];
        let mut r1: [u32; 4] = [4, 5, 6, 7];
        let mut r2: [u32; 4] = [12, 13, 14, 15];
        let mut s1: [u32; 4] = [0, 0xFFFF_FFFF, 0, 0xFFFF_FFFF];
        let mut s2: [u32; 4] = [0, 0xFFFF_FFFF, 0, 0xFFFF_FFFF];
        relaxed_lane_select_revec_test::<u32, 4>(
            &raw mut l1 as *const u32,
            &raw mut l2 as *const u32,
            &raw mut r1 as *const u32,
            &raw mut r2 as *const u32,
            &raw mut s1 as *const u32,
            &raw mut s2 as *const u32,
            RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_RELAXED_LANE_SELECT_TEST_TEST_BODY_EXPECTED.p() as *const u32,
            EXPR_I32X4_RELAXED_LANE_SELECT,
        );
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_i32x8_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_RELAXED_LANE_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasm_I32x8RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    733,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                733,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                733,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_i32x8_relaxed_lane_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_RELAXED_LANE_SELECT_TEST_TEST_BODY_EXPECTED: rt::Const<[u32; 8]> =
    rt::Const::new([4, 1, 6, 3, 12, 9, 14, 11]);

impl RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_RELAXED_LANE_SELECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut l1: [u16; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
        let mut r1: [u16; 8] = [8, 9, 10, 11, 12, 13, 14, 15];
        let mut l2: [u16; 8] = [16, 17, 18, 19, 20, 21, 22, 23];
        let mut r2: [u16; 8] = [24, 25, 26, 27, 28, 29, 30, 31];
        let mut s1: [u16; 8] = [0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF];
        let mut s2: [u16; 8] = [0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0];
        relaxed_lane_select_revec_test::<u16, 8>(
            &raw mut l1 as *const u16,
            &raw mut l2 as *const u16,
            &raw mut r1 as *const u16,
            &raw mut r2 as *const u16,
            &raw mut s1 as *const u16,
            &raw mut s2 as *const u16,
            RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_RELAXED_LANE_SELECT_TEST_TEST_BODY_EXPECTED.p() as *const u16,
            EXPR_I16X8_RELAXED_LANE_SELECT,
        );
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_i16x16_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_RELAXED_LANE_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasm_I16x16RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    746,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                746,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                746,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_i16x16_relaxed_lane_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_RELAXED_LANE_SELECT_TEST_TEST_BODY_EXPECTED: rt::Const<
    [u16; 16],
> = rt::Const::new([8, 1, 10, 3, 12, 5, 14, 7, 16, 25, 18, 27, 20, 29, 22, 31]);

impl RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_RELAXED_LANE_SELECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut l1: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let mut r1: [u8; 16] = [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31];
        let mut l2: [u8; 16] = [32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47];
        let mut r2: [u8; 16] = [48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63];
        let mut s1: [u8; 16] = [0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF];
        let mut s2: [u8; 16] = [0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0];
        relaxed_lane_select_revec_test::<u8, 16>(
            &raw mut l1 as *const u8,
            &raw mut l2 as *const u8,
            &raw mut r1 as *const u8,
            &raw mut r2 as *const u8,
            &raw mut s1 as *const u8,
            &raw mut s2 as *const u8,
            RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I8X32_RELAXED_LANE_SELECT_TEST_TEST_BODY_EXPECTED.p() as *const u8,
            EXPR_I8X16_RELAXED_LANE_SELECT,
        );
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I8X32_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_i8x32_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I8X32_RELAXED_LANE_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasm_I8x32RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    760,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                760,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                760,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_i8x32_relaxed_lane_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I8X32_RELAXED_LANE_SELECT_TEST_TEST_BODY_EXPECTED: rt::Const<[u8; 32]> =
    rt::Const::new([
        16, 1, 18, 3, 20, 5, 22, 7, 24, 9, 26, 11, 28, 13, 30, 15, 32, 49, 34, 51, 36, 53, 38, 55, 40, 57, 42, 59, 44,
        61, 46, 63,
    ]);

impl RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I8X32_RELAXED_LANE_SELECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I8X32_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::object!(
            scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true)
        );
        rt::object!(r = WasmRunnerI8I8I32::construct(test_execution_tier::TURBOFAN));
        let memory = TestingModuleBuilder::add_memory_elems::<i32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            8,
            AddressType::I32,
        );
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_DOT_I8X16_I7X16_ADD_S) as u8
                        & (1u8 << 7).wrapping_sub(1))
                        | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_DOT_I8X16_I7X16_ADD_S) as i32 >> 7) & ((1 << 7) - 1))
                        as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_DOT_I8X16_I7X16_ADD_S) as u8
                        & (1u8 << 7).wrapping_sub(1))
                        | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_DOT_I8X16_I7X16_ADD_S) as i32 >> 7) & ((1 << 7) - 1))
                        as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    16u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 52] as *const u8,
                __size: 52,
            },
        );
        let range = ValueHelper::get_vector();
        for x in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::get_vector();
            for y in rt::values(range_2.begin(), range_2.end()) {
                let range_3 = ValueHelper::get_vector_i32();
                for z in rt::values(range_3.begin(), range_3.end()) {
                    let expected = add_with_wraparound(mul_with_wraparound_i32(x as i32 * (y & 0x7F) as i32, 4), z);
                    CommonWasmRunnerI8I8I32::call(r as *mut CommonWasmRunnerI8I8I32, x, y & 0x7F, z);
                    for i in 0..4i32 {
                        check_eq!(expected, *memory.offset(i as isize), c"expected == memory[i]");
                        check_eq!(expected, *memory.offset((4 + i) as isize), c"expected == memory[4 + i]");
                    }
                }
            }
        }
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_DOT_I8X32_I7X32_ADD_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_i32x8_dot_i8x32_i7x32_add_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_DOT_I8X32_I7X32_ADD_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasm_I32x8DotI8x32I7x32AddS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    781,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                781,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                781,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest>::new_run_wasm_relaxed_simd_test_run_wasm_i32x8_dot_i8x32_i7x32_add_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_DOT_I8X32_I7X32_ADD_S_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_DOT_I8X32_I7X32_ADD_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::object!(
            scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true)
        );
        rt::object!(r = WasmRunnerI8I8::construct(test_execution_tier::TURBOFAN));
        let memory = TestingModuleBuilder::add_memory_elems::<i16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            16,
            AddressType::I32,
        );
        let param1: u8 = 0;
        let param2: u8 = 1;
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I16X8_DOT_I8X16_I7X16_S) as u8 & (1u8 << 7).wrapping_sub(1))
                        | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I16X8_DOT_I8X16_I7X16_S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I16X8_DOT_I8X16_I7X16_S) as u8 & (1u8 << 7).wrapping_sub(1))
                        | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I16X8_DOT_I8X16_I7X16_S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    16u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 42] as *const u8,
                __size: 42,
            },
        );
        let range = ValueHelper::get_vector();
        for x in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::get_vector();
            for y in rt::values(range_2.begin(), range_2.end()) {
                CommonWasmRunnerI8I8::call(r as *mut CommonWasmRunnerI8I8, x, y & 0x7F);
                // * 2 because we of (x*y) + (x*y) = 2*x*y
                let expected = mul_with_wraparound_i32(x as i32 * (y & 0x7F) as i32, 2) as i16;
                let _cmp = cmp_eq_impl_i16(expected, *memory.add(0));
                rt::check!(_cmp, v8_fatal, c"expected == memory[0]");
                let _cmp = cmp_eq_impl_i16(expected, *memory.add(8));
                rt::check!(_cmp, v8_fatal, c"expected == memory[8]");
            }
        }
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_DOT_I8X32_I7X32_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_i16x16_dot_i8x32_i7x32_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_DOT_I8X32_I7X32_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasm_I16x16DotI8x32I7x32S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    817,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                817,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest>::new_run_wasm_relaxed_simd_test_run_wasm_i16x16_dot_i8x32_i7x32_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_DOT_I8X32_I7X32_S_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_DOT_I8X32_I7X32_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest {
    pub unsafe fn test_body(this: *mut Self) { run_f32x8_bin_op_revec_test(EXPR_F32X4_RELAXED_MIN, Some(minimum_f32)); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x8_relaxed_min_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F32x8RelaxedMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    847,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                847,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                847,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x8_relaxed_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MIN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest {
    pub unsafe fn test_body(this: *mut Self) { run_f32x8_bin_op_revec_test(EXPR_F32X4_RELAXED_MAX, Some(maximum_f32)); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x8_relaxed_max_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F32x8RelaxedMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    851,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                851,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                851,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x8_relaxed_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MAX_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest {
    pub unsafe fn test_body(this: *mut Self) { run_f64x4_bin_op_revec_test(EXPR_F64X2_RELAXED_MIN, Some(minimum_f64)); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x4_relaxed_min_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F64x4RelaxedMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    855,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                855,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                855,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x4_relaxed_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MIN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest {
    pub unsafe fn test_body(this: *mut Self) { run_f64x4_bin_op_revec_test(EXPR_F64X2_RELAXED_MAX, Some(maximum_f64)); }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x4_relaxed_max_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F64x4RelaxedMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    859,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                859,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                859,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x4_relaxed_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MAX_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest),
    pub setup:
        unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn i32x8_relaxed_trunc_f32x8_revec_test<IntType: Copy, T: Copy>(trunc_op: WasmOpcode)
where
    T: Check<f32>,
    f32: CheckedCast<IntType>,
    IntType: CmpEqImpl<IntType>,
{
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    rt::object!(r = WasmRunner::<i32, f32>::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<IntType>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8,
        AddressType::I32,
    );
    let param1: u8 = 0;
    rt::local!(ts_scope, TSSimd256VerifyScope);
    {
        rt::temp!(t, function_3<*const Graph>);
        TSSimd256VerifyScope::construct(
            ts_scope,
            WasmRunnerBase::zone(r as *mut WasmRunnerBase),
            {
                <function_3<*const Graph>>::construct(
                    t.p(),
                    Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                );
                t.live()
            },
            ExpectedResult::Pass,
        );
    }
    let _ts_scope = rt::guard(ts_scope);
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_GET as u8,
                param1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(trunc_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_GET as u8,
                param1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(trunc_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                16u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 32] as *const u8,
            __size: 32,
        },
    );
    let range = ValueHelper::get_vector_f32();
    for x in rt::values(range.begin(), range.end()) {
        if should_skip_testing_constant::<f32, IntType, T>(x) {
            continue;
        }
        check_eq!(1, CommonWasmRunner::<i32, f32>::call(r as *mut CommonWasmRunner<i32, f32>, x), c"1 == r.Call(x)");
        let expected = <f32 as CheckedCast<IntType>>::checked_cast(x);
        for i in 0..8i32 {
            let _cmp = <IntType as CmpEqImpl<IntType>>::cmp_eq_impl(expected, *memory.offset(i as isize));
            rt::check!(_cmp, v8_fatal, c"expected == memory[i]");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest {
    pub unsafe fn test_body(this: *mut Self) {
        i32x8_relaxed_trunc_f32x8_revec_test::<u32, DstRangeRelationToSrcRangeImplUnsigned<u32, f32>>(
            EXPR_I32X4_RELAXED_TRUNC_F32X4_U,
        );
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x8_relaxed_trunc_f32x8_u_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32x8RelaxedTruncF32x8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    896,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                896,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                896,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x8_relaxed_trunc_f32x8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest {
    pub unsafe fn test_body(this: *mut Self) {
        i32x8_relaxed_trunc_f32x8_revec_test::<i32, DstRangeRelationToSrcRangeImpl<i32, f32>>(
            EXPR_I32X4_RELAXED_TRUNC_F32X4_S,
        );
    }
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_S_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x8_relaxed_trunc_f32x8_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32x8RelaxedTruncF32x8S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    900,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                900,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                900,
            ),
            UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest>>(TestFactoryImplVtable::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x8_relaxed_trunc_f32x8_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_S_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STestVtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest),
    pub set_up: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest),
    pub tear_down: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest),
    pub test_body: unsafe fn(*mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest),
    pub setup: unsafe fn(
        *mut RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STestVtable {
        destroy: RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest::destroy,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
