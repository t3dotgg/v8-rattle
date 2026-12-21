// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc

use crate::src::common::globals::SIMD128_SIZE;
use rt::{Place as _, Text as _};
#[cfg(feature = "testing")]
use crate::test_::common::wasm::wasm_macro_gen::extract_prefixed_opcode_bytes;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CreateSig, MakeParam, TestExecutionTier, WasmRunnerBase, test_execution_tier,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
#[cfg(feature = "tests")]
use crate::test_::common::value_helper::ValueHelper;
#[cfg(feature = "unittests")]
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
    UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::utils::utils::saturate_rounding_q_mul;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::wasm::run_wasm_relaxed_simd_unittest::{
    i32x8_relaxed_trunc_f32x8_revec_test_i32, i32x8_relaxed_trunc_f32x8_revec_test_u32, qfma_vector_f32,
    qfma_vector_f64, qfms_vector_f32, qfms_vector_f64, relaxed_lane_select_revec_test_u16,
    relaxed_lane_select_revec_test_u32, relaxed_lane_select_revec_test_u8, relaxed_lane_select_revec_test_usize,
    relaxed_lane_select_test_u16, relaxed_lane_select_test_u32, relaxed_lane_select_test_u8,
    relaxed_lane_select_test_usize,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner, WasmRunner0, WasmRunner2, WasmRunner3};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_simd_utils::{
    check_double_result, check_float_result, maximum_f32, maximum_f64, minimum_f32, minimum_f64,
    platform_can_represent, run_f32x4_bin_op_test, run_f32x8_bin_op_revec_test, run_f64x2_bin_op_test,
    run_f64x4_bin_op_revec_test,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::array;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, make_unique};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{check_eq, v8_fatal};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;
#[cfg(not(feature = "libv8.so"))]
use std::ptr;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::memory::write_little_endian_value_ptr;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::numerics::safe_conversions_impl::{
    Check, DstRangeRelationToSrcRangeImpl, DstRangeRelationToSrcRangeImplUnsigned,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::overflowing_math::{add_with_wraparound, mul_with_wraparound_i32};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::V8_FLAGS;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::WASM_S128;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_module::AddressType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::{
    EXPR_F32X4_QFMA, EXPR_F32X4_QFMS, EXPR_F32X4_RELAXED_MAX, EXPR_F32X4_RELAXED_MIN, EXPR_F32X4_SPLAT,
    EXPR_F64X2_QFMA, EXPR_F64X2_QFMS, EXPR_F64X2_RELAXED_MAX, EXPR_F64X2_RELAXED_MIN, EXPR_F64X2_SPLAT,
    EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_I16X8_DOT_I8X16_I7X16_S, EXPR_I16X8_RELAXED_LANE_SELECT,
    EXPR_I16X8_RELAXED_Q15_MUL_RS, EXPR_I16X8_SPLAT, EXPR_I32X4_DOT_I8X16_I7X16_ADD_S, EXPR_I32X4_RELAXED_LANE_SELECT,
    EXPR_I32X4_RELAXED_TRUNC_F32X4_S, EXPR_I32X4_RELAXED_TRUNC_F32X4_U, EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO,
    EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO, EXPR_I32X4_SPLAT, EXPR_I32_CONST, EXPR_I64X2_RELAXED_LANE_SELECT,
    EXPR_I8X16_RELAXED_LANE_SELECT, EXPR_I8X16_RELAXED_SWIZZLE, EXPR_I8X16_SPLAT, EXPR_LOCAL_GET, EXPR_LOCAL_SET,
    EXPR_S128_STORE_MEM, SIMD_PREFIX, WasmOpcode,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::common::flag_utils::FlagScope;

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

#[cfg(feature = "unittests")]
pub unsafe fn expect_fused(tier: TestExecutionTier) -> bool {
    // Fused results only when fma3 feature is enabled, and running on TurboFan or
    // Liftoff (which can fall back to TurboFan if FMA is not implemented).
    CpuFeatures::is_supported(CpuFeature::FMA3)
        && (tier == test_execution_tier::TURBOFAN || tier == test_execution_tier::LIFTOFF)
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest {
    pub unsafe fn test_body(&self) { run_wasm_f32x4_qfma(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_F32x4Qfma".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 116)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 116), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 116), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_qfma_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest {
    pub unsafe fn test_body(&self) { run_wasm_f32x4_qfma(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_qfma_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_F32x4Qfma".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 116)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 116), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 116), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_qfma_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_f32x4_qfma(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<i32, f32, f32>::construct(execution_tier));
    // Set up global to hold mask output.
    let g = r.builder().add_global(WASM_S128.to_value_type());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    r.build(initializer_list::of(&[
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
        0,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    let range = qfma_vector_f32();
    for x in rt::values(range.begin(), range.end()) {
        r.call(x.a, x.b, x.c);
        let expected: f32 = if expect_fused(execution_tier) { x.fused_result } else { x.unfused_result };
        let actual = r.builder().read_global(g).to_s128();
        for i in 0..4i32 {
            let actual_lane = *Ptr::to(&mut actual.to_f32x4()).index_mut(i as usize);
            // exact
            check_float_result(x.a, x.b, expected, actual_lane, true);
        }
    }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_QFMA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_QFMA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmaTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmaTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest {
    pub unsafe fn test_body(&self) { run_wasm_f32x4_qfms(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_QFMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_qfms_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_QFMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_F32x4Qfms".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 141)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 141), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_qfms_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest {
    pub unsafe fn test_body(&self) { run_wasm_f32x4_qfms(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_qfms_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_F32x4Qfms".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 141)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 141), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_qfms_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_f32x4_qfms(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<i32, f32, f32>::construct(execution_tier));
    // Set up global to hold mask output.
    let g = r.builder().add_global(WASM_S128.to_value_type());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    r.build(initializer_list::of(&[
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
        0,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    let range = qfms_vector_f32();
    for x in rt::values(range.begin(), range.end()) {
        r.call(x.a, x.b, x.c);
        let expected: f32 = if expect_fused(execution_tier) { x.fused_result } else { x.unfused_result };
        let actual = r.builder().read_global(g).to_s128();
        for i in 0..4i32 {
            let actual_lane = *Ptr::to(&mut actual.to_f32x4()).index_mut(i as usize);
            // exact
            check_float_result(x.a, x.b, expected, actual_lane, true);
        }
    }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_QFMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_QFMS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4QfmsTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_QFMS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4QfmsTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest {
    pub unsafe fn test_body(&self) { run_wasm_f64x2_qfma(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_qfma_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_F64x2Qfma".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 166)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 166), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 166), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_qfma_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest {
    pub unsafe fn test_body(&self) { run_wasm_f64x2_qfma(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_qfma_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_F64x2Qfma".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 166)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 166), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 166), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_qfma_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_f64x2_qfma(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<i32, f64, f64>::construct(execution_tier));
    // Set up global to hold mask output.
    let g = r.builder().add_global(WASM_S128.to_value_type());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    r.build(initializer_list::of(&[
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
        0,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    let range = qfma_vector_f64();
    for x in rt::values(range.begin(), range.end()) {
        r.call(x.a, x.b, x.c);
        let expected: f64 = if expect_fused(execution_tier) { x.fused_result } else { x.unfused_result };
        let actual = r.builder().read_global(g).to_s128();
        for i in 0..2i32 {
            let actual_lane = *Ptr::to(&mut actual.to_f64x2()).index_mut(i as usize);
            // exact
            check_double_result(x.a, x.b, expected, actual_lane, true);
        }
    }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmaTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmaTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest {
    pub unsafe fn test_body(&self) { run_wasm_f64x2_qfms(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_qfms_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_F64x2Qfms".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 191)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 191), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 191), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_qfms_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest {
    pub unsafe fn test_body(&self) { run_wasm_f64x2_qfms(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_qfms_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_F64x2Qfms".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 191)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 191), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 191), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_qfms_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_f64x2_qfms(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<i32, f64, f64>::construct(execution_tier));
    // Set up global to hold mask output.
    let g = r.builder().add_global(WASM_S128.to_value_type());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    r.build(initializer_list::of(&[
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
        0,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    let range = qfms_vector_f64();
    for x in rt::values(range.begin(), range.end()) {
        r.call(x.a, x.b, x.c);
        let expected: f64 = if expect_fused(execution_tier) { x.fused_result } else { x.unfused_result };
        let actual = r.builder().read_global(g).to_s128();
        for i in 0..2i32 {
            let actual_lane = *Ptr::to(&mut actual.to_f64x2()).index_mut(i as usize);
            // exact
            check_double_result(x.a, x.b, expected, actual_lane, true);
        }
    }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_QFMS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2QfmsTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_QFMS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2QfmsTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest {
    pub unsafe fn test_body(&self) {
        rt::object!(scope_liftoff_only = FlagScope::<bool>::construct(V8_FLAGS.p().liftoff_only.p(), true));
        let execution_tier = test_execution_tier::LIFTOFF;
        rt::object!(r = WasmRunner3::<i32, f32, f32>::construct(execution_tier));
        let local = r.allocate_local(WASM_S128.to_value_type());
        let g = r.builder().add_global(WASM_S128.to_value_type());
        let value1: u8 = 0;
        let value2: u8 = 1;
        let value3: u8 = 2;
        // Get the first arg from a local so that the register is blocked even
        // after the arguments have been popped off the stack. This ensures that
        // the first source register is not also the destination.
        r.build(initializer_list::of(&[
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
            0,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
        ]));
        let range = qfma_vector_f32();
        for x in rt::values(range.begin(), range.end()) {
            r.call(x.a, x.b, x.c);
            let expected: f32 = if expect_fused(execution_tier) { x.fused_result } else { x.unfused_result };
            let actual = r.builder().read_global(g).to_s128();
            for i in 0..4i32 {
                let actual_lane = *Ptr::to(&mut actual.to_f32x4()).index_mut(i as usize);
                // exact
                check_float_result(x.a, x.b, expected, actual_lane, true);
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_REGRESS_FMA_REG_LIFTOFF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_regress_fma_reg_liftoff_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_REGRESS_FMA_REG_LIFTOFF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasm_RegressFmaReg_liftoff".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 216)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 216), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 216), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest>::new_run_wasm_relaxed_simd_test_run_wasm_regress_fma_reg_liftoff_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_REGRESS_FMA_REG_LIFTOFF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_REGRESS_FMA_REG_LIFTOFF_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmRegressFmaRegLiftoffTestVtable {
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

/// Helper to convert an array of T into an array of uint8_t to be used a v128
/// constants.
#[cfg(feature = "unittests")]
pub unsafe fn as_uint8<T: Copy, const N: usize>(src: Ptr<T>) -> array<u8, 16> {
    rt::local!(arr, array<u8, 16>);
    for i in 0..N {
        write_little_endian_value_ptr(arr.index_mut(0).cast::<T>().add(i), *src.add(i));
    }
    *arr
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest {
    pub unsafe fn test_body(&self) { run_wasm_i8x16_relaxed_lane_select(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i8x16_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_LANE_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I8x16RelaxedLaneSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 283)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 283), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 283), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i8x16_relaxed_lane_select_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest {
    pub unsafe fn test_body(&self) { run_wasm_i8x16_relaxed_lane_select(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i8x16_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_LANE_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I8x16RelaxedLaneSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 283)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 283), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 283), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i8x16_relaxed_lane_select_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_i8x16_relaxed_lane_select(execution_tier: TestExecutionTier) {
    relaxed_lane_select_test_u8(
        execution_tier,
        RUN_WASM_I8X16_RELAXED_LANE_SELECT_V1.p().cast(),
        RUN_WASM_I8X16_RELAXED_LANE_SELECT_V2.p().cast(),
        RUN_WASM_I8X16_RELAXED_LANE_SELECT_S.p().cast(),
        RUN_WASM_I8X16_RELAXED_LANE_SELECT_EXPECTED.p().cast(),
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

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_LANE_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_LANE_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedLaneSelectTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedLaneSelectTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest {
    pub unsafe fn test_body(&self) { run_wasm_i16x8_relaxed_lane_select(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i16x8_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_LANE_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I16x8RelaxedLaneSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 297)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 297), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 297), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i16x8_relaxed_lane_select_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest {
    pub unsafe fn test_body(&self) { run_wasm_i16x8_relaxed_lane_select(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i16x8_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_LANE_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I16x8RelaxedLaneSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 297)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 297), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 297), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i16x8_relaxed_lane_select_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_i16x8_relaxed_lane_select(execution_tier: TestExecutionTier) {
    let mut v1: [u16; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut v2: [u16; 8] = [8, 9, 10, 11, 12, 13, 14, 15];
    let mut s: [u16; 8] = [0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF];
    relaxed_lane_select_test_u16(
        execution_tier,
        v1.p().cast(),
        v2.p().cast(),
        s.p().cast(),
        RUN_WASM_I16X8_RELAXED_LANE_SELECT_EXPECTED.p().cast(),
        EXPR_I16X8_RELAXED_LANE_SELECT,
    );
}

pub static RUN_WASM_I16X8_RELAXED_LANE_SELECT_EXPECTED: rt::Const<[u16; 8]> =
    rt::Const::new([8, 1, 10, 3, 12, 5, 14, 7]);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_LANE_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_LANE_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedLaneSelectTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedLaneSelectTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest {
    pub unsafe fn test_body(&self) { run_wasm_i32x4_relaxed_lane_select(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_LANE_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32x4RelaxedLaneSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 307)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 307), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 307), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_lane_select_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest {
    pub unsafe fn test_body(&self) { run_wasm_i32x4_relaxed_lane_select(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_LANE_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32x4RelaxedLaneSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 307)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 307), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 307), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_lane_select_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_i32x4_relaxed_lane_select(execution_tier: TestExecutionTier) {
    let mut v1: [u32; 4] = [0, 1, 2, 3];
    let mut v2: [u32; 4] = [4, 5, 6, 7];
    let mut s: [u32; 4] = [0, 0xFFFF_FFFF, 0, 0xFFFF_FFFF];
    relaxed_lane_select_test_u32(
        execution_tier,
        v1.p().cast(),
        v2.p().cast(),
        s.p().cast(),
        RUN_WASM_I32X4_RELAXED_LANE_SELECT_EXPECTED.p().cast(),
        EXPR_I32X4_RELAXED_LANE_SELECT,
    );
}

pub static RUN_WASM_I32X4_RELAXED_LANE_SELECT_EXPECTED: rt::Const<[u32; 4]> = rt::Const::new([4, 1, 6, 3]);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_LANE_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_LANE_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedLaneSelectTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedLaneSelectTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest {
    pub unsafe fn test_body(&self) { run_wasm_i64x2_relaxed_lane_select(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I64X2_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i64x2_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I64X2_RELAXED_LANE_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I64x2RelaxedLaneSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 317)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 317), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 317), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i64x2_relaxed_lane_select_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest {
    pub unsafe fn test_body(&self) { run_wasm_i64x2_relaxed_lane_select(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I64X2_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i64x2_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I64X2_RELAXED_LANE_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I64x2RelaxedLaneSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 317)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 317), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 317), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i64x2_relaxed_lane_select_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_i64x2_relaxed_lane_select(execution_tier: TestExecutionTier) {
    let mut v1: [usize; 2] = [0, 1];
    let mut v2: [usize; 2] = [2, 3];
    let mut s: [usize; 2] = [0, 0xFFFF_FFFF_FFFF_FFFF];
    relaxed_lane_select_test_usize(
        execution_tier,
        v1.p().cast(),
        v2.p().cast(),
        s.p().cast(),
        RUN_WASM_I64X2_RELAXED_LANE_SELECT_EXPECTED.p().cast(),
        EXPR_I64X2_RELAXED_LANE_SELECT,
    );
}

pub static RUN_WASM_I64X2_RELAXED_LANE_SELECT_EXPECTED: rt::Const<[usize; 2]> = rt::Const::new([2, 1]);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I64X2_RELAXED_LANE_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I64X2_RELAXED_LANE_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I64X2_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI64x2RelaxedLaneSelectTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I64X2_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI64x2RelaxedLaneSelectTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest {
    pub unsafe fn test_body(&self) { run_wasm_f32x4_relaxed_min(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_relaxed_min_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_F32x4RelaxedMin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 327)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 327), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 327), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_relaxed_min_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest {
    pub unsafe fn test_body(&self) { run_wasm_f32x4_relaxed_min(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_relaxed_min_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_F32x4RelaxedMin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 327)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 327), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 327), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_relaxed_min_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_f32x4_relaxed_min(execution_tier: TestExecutionTier) {
    run_f32x4_bin_op_test(execution_tier, EXPR_F32X4_RELAXED_MIN, Some(minimum_f32));
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMinTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMinTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest {
    pub unsafe fn test_body(&self) { run_wasm_f32x4_relaxed_max(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_relaxed_max_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_F32x4RelaxedMax".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 331)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 331), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 331), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f32x4_relaxed_max_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest {
    pub unsafe fn test_body(&self) { run_wasm_f32x4_relaxed_max(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_relaxed_max_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_F32x4RelaxedMax".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 331)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 331), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 331), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x4_relaxed_max_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_f32x4_relaxed_max(execution_tier: TestExecutionTier) {
    run_f32x4_bin_op_test(execution_tier, EXPR_F32X4_RELAXED_MAX, Some(maximum_f32));
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F32X4_RELAXED_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF32x4RelaxedMaxTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X4_RELAXED_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF32x4RelaxedMaxTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest {
    pub unsafe fn test_body(&self) { run_wasm_f64x2_relaxed_min(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_relaxed_min_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_F64x2RelaxedMin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 335)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 335), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 335), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_relaxed_min_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest {
    pub unsafe fn test_body(&self) { run_wasm_f64x2_relaxed_min(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_relaxed_min_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_F64x2RelaxedMin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 335)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 335), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 335), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_relaxed_min_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_f64x2_relaxed_min(execution_tier: TestExecutionTier) {
    run_f64x2_bin_op_test(execution_tier, EXPR_F64X2_RELAXED_MIN, Some(minimum_f64));
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMinTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMinTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest {
    pub unsafe fn test_body(&self) { run_wasm_f64x2_relaxed_max(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_relaxed_max_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_F64x2RelaxedMax".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 339)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 339), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 339), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_f64x2_relaxed_max_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest {
    pub unsafe fn test_body(&self) { run_wasm_f64x2_relaxed_max(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_relaxed_max_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_F64x2RelaxedMax".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 339)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 339), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 339), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x2_relaxed_max_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_f64x2_relaxed_max(execution_tier: TestExecutionTier) {
    run_f64x2_bin_op_test(execution_tier, EXPR_F64X2_RELAXED_MAX, Some(maximum_f64));
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_F64X2_RELAXED_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffF64x2RelaxedMaxTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X2_RELAXED_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF64x2RelaxedMaxTestVtable {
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

/// For relaxed trunc instructions, don't test out of range values.
/// FloatType comes later so caller can rely on template argument deduction and
/// just pass IntType.
#[cfg(feature = "unittests")]
pub unsafe fn should_skip_testing_constant<IntType: Copy, FloatType: Copy, T: Copy>(x: FloatType) -> bool
where
    FloatType: Isnan,
    T: Check<FloatType>,
{
    <FloatType as Isnan>::isnan(x)
        || !is_value_in_range_for_numeric_type::<_, { IS_SUPPORTED }, IsValueInRangeFastOp<IntType, FloatType>, _, T>(x)
        || !platform_can_represent(x)
}

pub trait Isnan: Sized {
    unsafe fn isnan(__x: Self) -> bool;
}

pub trait CheckedCast: Sized {
    unsafe fn checked_cast(value: Self) -> i32;
}

pub trait CheckedCast_2: Sized {
    unsafe fn checked_cast(value: Self) -> u32;
}

#[cfg(feature = "unittests")]
pub trait GetVector<T>: Sized {
    unsafe fn get_vector() -> Vector<T>;
}

#[cfg(feature = "unittests")]
pub unsafe fn int_relaxed_trunc_float_test<FloatType: Copy>(
    execution_tier: TestExecutionTier,
    trunc_op: WasmOpcode,
    splat_op: WasmOpcode,
) where
    WasmRunnerBase: CreateSig<i32, FloatType>,
    ValueHelper: GetVector<FloatType>,
    FloatType: Isnan + CheckedCast,
    DstRangeRelationToSrcRangeImpl<i32, FloatType>: Check<FloatType>,
    CommonWasmRunner<i32, FloatType>: MakeParam<FloatType>,
{
    rt::object!(r = WasmRunner::<i32, FloatType>::construct(execution_tier));
    let g0 = r.builder().add_global(WASM_S128.to_value_type());
    let lanes = (SIMD128_SIZE as usize / size_of::<FloatType>()) as i32;
    // global[0] = trunc(splat(local[0])).
    r.build(initializer_list::of(&[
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
    ]));
    let range = <ValueHelper as GetVector<FloatType>>::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        if should_skip_testing_constant::<i32, _, DstRangeRelationToSrcRangeImpl<i32, FloatType>>(x) {
            continue;
        }
        check_eq!(1, r.call(x), c"1 == r.Call(x)");
        let expected = <FloatType as CheckedCast>::checked_cast(x);
        let actual = r.builder().read_global(g0).to_s128();
        for i in 0..lanes {
            let actual_lane = *actual.bytes().cast::<i32>().offset(i as isize);
            check_eq!(expected, actual_lane, c"expected == actual_lane");
        }
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn int_relaxed_trunc_float_test_u32<FloatType: Copy>(
    execution_tier: TestExecutionTier,
    trunc_op: WasmOpcode,
    splat_op: WasmOpcode,
) where
    WasmRunnerBase: CreateSig<i32, FloatType>,
    ValueHelper: GetVector<FloatType>,
    FloatType: Isnan + CheckedCast_2,
    DstRangeRelationToSrcRangeImplUnsigned<u32, FloatType>: Check<FloatType>,
    CommonWasmRunner<i32, FloatType>: MakeParam<FloatType>,
{
    rt::object!(r = WasmRunner::<i32, FloatType>::construct(execution_tier));
    let g0 = r.builder().add_global(WASM_S128.to_value_type());
    let lanes = (SIMD128_SIZE as usize / size_of::<FloatType>()) as i32;
    // global[0] = trunc(splat(local[0])).
    r.build(initializer_list::of(&[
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
    ]));
    let range = <ValueHelper as GetVector<FloatType>>::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        if should_skip_testing_constant::<u32, _, DstRangeRelationToSrcRangeImplUnsigned<u32, FloatType>>(x) {
            continue;
        }
        check_eq!(1, r.call(x), c"1 == r.Call(x)");
        let expected = <FloatType as CheckedCast_2>::checked_cast(x);
        let actual = r.builder().read_global(g0).to_s128();
        for i in 0..lanes {
            let actual_lane = *actual.bytes().cast::<u32>().offset(i as isize);
            check_eq!(expected, actual_lane, c"expected == actual_lane");
        }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest {
    pub unsafe fn test_body(&self) { run_wasm_i32x4_relaxed_trunc_f64x2_s_zero(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f64x2_s_zero_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 381)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 381), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 381), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f64x2_s_zero_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest {
    pub unsafe fn test_body(&self) { run_wasm_i32x4_relaxed_trunc_f64x2_s_zero(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f64x2_s_zero_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 381)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 381), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 381), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f64x2_s_zero_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_i32x4_relaxed_trunc_f64x2_s_zero(execution_tier: TestExecutionTier) {
    int_relaxed_trunc_float_test::<f64>(execution_tier, EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO, EXPR_F64X2_SPLAT);
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2SZeroTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_S_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2SZeroTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest {
    pub unsafe fn test_body(&self) { run_wasm_i32x4_relaxed_trunc_f64x2_u_zero(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f64x2_u_zero_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 386)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 386), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 386), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f64x2_u_zero_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest {
    pub unsafe fn test_body(&self) { run_wasm_i32x4_relaxed_trunc_f64x2_u_zero(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f64x2_u_zero_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 386)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 386), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 386), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f64x2_u_zero_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_i32x4_relaxed_trunc_f64x2_u_zero(execution_tier: TestExecutionTier) {
    int_relaxed_trunc_float_test_u32::<f64>(execution_tier, EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO, EXPR_F64X2_SPLAT);
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF64x2UZeroTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F64X2_U_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF64x2UZeroTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest {
    pub unsafe fn test_body(&self) { run_wasm_i32x4_relaxed_trunc_f32x4_s(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_S_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f32x4_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32x4RelaxedTruncF32x4S".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 391)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 391), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f32x4_s_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest {
    pub unsafe fn test_body(&self) { run_wasm_i32x4_relaxed_trunc_f32x4_s(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_S_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f32x4_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32x4RelaxedTruncF32x4S".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 391)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 391), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f32x4_s_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_i32x4_relaxed_trunc_f32x4_s(execution_tier: TestExecutionTier) {
    int_relaxed_trunc_float_test::<f32>(execution_tier, EXPR_I32X4_RELAXED_TRUNC_F32X4_S, EXPR_F32X4_SPLAT);
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4STestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4STestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32x4_relaxed_trunc_f32x4_u(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_U_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f32x4_u_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32x4RelaxedTruncF32x4U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 396)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 396), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 396), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_relaxed_trunc_f32x4_u_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32x4_relaxed_trunc_f32x4_u(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_U_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f32x4_u_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32x4RelaxedTruncF32x4U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 396)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 396), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 396), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_relaxed_trunc_f32x4_u_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_i32x4_relaxed_trunc_f32x4_u(execution_tier: TestExecutionTier) {
    int_relaxed_trunc_float_test_u32::<f32>(execution_tier, EXPR_I32X4_RELAXED_TRUNC_F32X4_U, EXPR_F32X4_SPLAT);
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_RELAXED_TRUNC_F32X4_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4RelaxedTruncF32x4UTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_RELAXED_TRUNC_F32X4_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4RelaxedTruncF32x4UTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest {
    pub unsafe fn test_body(&self) { run_wasm_i8x16_relaxed_swizzle(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_SWIZZLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i8x16_relaxed_swizzle_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_SWIZZLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I8x16RelaxedSwizzle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 401)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 401), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 401), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i8x16_relaxed_swizzle_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest {
    pub unsafe fn test_body(&self) { run_wasm_i8x16_relaxed_swizzle(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_SWIZZLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i8x16_relaxed_swizzle_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_SWIZZLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I8x16RelaxedSwizzle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 401)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 401), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 401), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i8x16_relaxed_swizzle_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_i8x16_relaxed_swizzle(execution_tier: TestExecutionTier) {
    // Output is only defined for indices in the range [0,15].
    rt::object!(r = WasmRunner0::<i32>::construct(execution_tier));
    let dst = r.builder().add_global(WASM_S128.to_value_type());
    let src = r.builder().add_global(WASM_S128.to_value_type());
    let indices = r.builder().add_global(WASM_S128.to_value_type());
    r.build(initializer_list::of(&[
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
    ]));
    rt::local!(src_val, array<i8, 16>);
    rt::local!(indices_val, array<i8, 16>);
    for i in 0..RUN_WASM_I8X16_RELAXED_SWIZZLE_ELEMS {
        *src_val.index_mut(i as usize).m() = (RUN_WASM_I8X16_RELAXED_SWIZZLE_ELEMS - i - 1) as i8;
        *indices_val.index_mut(i as usize).m() = (RUN_WASM_I8X16_RELAXED_SWIZZLE_ELEMS - i - 1) as i8;
    }
    r.builder().write_global(src, {
        rt::local!(v = WasmValue::construct_from_simd128(Simd128::with_val_i8(*src_val)));
        *v
    });
    r.builder().write_global(indices, {
        rt::local!(v = WasmValue::construct_from_simd128(Simd128::with_val_i8(*indices_val)));
        *v
    });
    check_eq!(1, r.call(), c"1 == r.Call()");
    let actual = r.builder().read_global(dst).to_s128();
    for i in 0..RUN_WASM_I8X16_RELAXED_SWIZZLE_ELEMS {
        let _cmp = *Ptr::to(&mut actual.to_i8x16()).index_mut(i as usize) as i32 == i;
        rt::check!(_cmp, v8_fatal, c"actual.to_i8x16()[i] == i");
    }
}

pub const RUN_WASM_I8X16_RELAXED_SWIZZLE_ELEMS: i32 = (SIMD128_SIZE as usize / size_of::<u8>()) as i32;

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_SWIZZLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_SWIZZLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I8X16_RELAXED_SWIZZLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI8x16RelaxedSwizzleTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I8X16_RELAXED_SWIZZLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI8x16RelaxedSwizzleTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest {
    pub unsafe fn test_body(&self) { run_wasm_i16x8_relaxed_q15_mul_rs(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_Q15_MUL_RS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i16x8_relaxed_q15_mul_rs_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_Q15_MUL_RS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I16x8RelaxedQ15MulRS".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 427)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 427), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 427), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i16x8_relaxed_q15_mul_rs_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest {
    pub unsafe fn test_body(&self) { run_wasm_i16x8_relaxed_q15_mul_rs(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_Q15_MUL_RS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i16x8_relaxed_q15_mul_rs_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_Q15_MUL_RS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I16x8RelaxedQ15MulRS".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 427)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 427), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 427), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i16x8_relaxed_q15_mul_rs_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_i16x8_relaxed_q15_mul_rs(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<i32, i16, i16>::construct(execution_tier));
    // Global to hold output.
    let g = r.builder().add_global(WASM_S128.to_value_type());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = r.allocate_local(WASM_S128.to_value_type());
    let temp2 = r.allocate_local(WASM_S128.to_value_type());
    r.build(initializer_list::of(&[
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
        (extract_prefixed_opcode_bytes(EXPR_I16X8_RELAXED_Q15_MUL_RS) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_I16X8_RELAXED_Q15_MUL_RS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_GLOBAL_SET as u8,
        0,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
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
            r.call(x, y);
            let expected = saturate_rounding_q_mul(x, y);
            let actual = r.builder().read_global(g).to_s128();
            for i in 0..8i32 {
                check_eq!(
                    expected,
                    *Ptr::to(&mut actual.to_i16x8()).index_mut(i as usize),
                    c"expected == actual.to_i16x8()[i]"
                );
            }
        }
    }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_Q15_MUL_RS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_Q15_MUL_RS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_RELAXED_Q15_MUL_RS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI16x8RelaxedQ15MulRSTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_RELAXED_Q15_MUL_RS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI16x8RelaxedQ15MulRSTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest {
    pub unsafe fn test_body(&self) { run_wasm_i16x8_dot_i8x16_i7x16_s(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_DOT_I8X16_I7X16_S_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i16x8_dot_i8x16_i7x16_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_DOT_I8X16_I7X16_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I16x8DotI8x16I7x16S".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 461)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 461), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 461), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i16x8_dot_i8x16_i7x16_s_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest {
    pub unsafe fn test_body(&self) { run_wasm_i16x8_dot_i8x16_i7x16_s(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_DOT_I8X16_I7X16_S_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i16x8_dot_i8x16_i7x16_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_DOT_I8X16_I7X16_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I16x8DotI8x16I7x16S".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 461)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 461), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 461), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i16x8_dot_i8x16_i7x16_s_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_i16x8_dot_i8x16_i7x16_s(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<i32, i8, i8>::construct(execution_tier));
    let g = r.builder().add_global(WASM_S128.to_value_type());
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = r.allocate_local(WASM_S128.to_value_type());
    let temp2 = r.allocate_local(WASM_S128.to_value_type());
    r.build(initializer_list::of(&[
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
        0,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    let range = ValueHelper::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            r.call(x, y & 0x7F);
            // * 2 because we of (x*y) + (x*y) = 2*x*y
            let expected = mul_with_wraparound_i32(x as i32 * (y & 0x7F) as i32, 2) as i16;
            let actual = r.builder().read_global(g).to_s128();
            for i in 0..8i32 {
                check_eq!(
                    expected,
                    *Ptr::to(&mut actual.to_i16x8()).index_mut(i as usize),
                    c"expected == actual.to_i16x8()[i]"
                );
            }
        }
    }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_DOT_I8X16_I7X16_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_DOT_I8X16_I7X16_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I16X8_DOT_I8X16_I7X16_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI16x8DotI8x16I7x16STestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I16X8_DOT_I8X16_I7X16_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI16x8DotI8x16I7x16STestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest {
    pub unsafe fn test_body(&self) { run_wasm_i32x4_dot_i8x16_i7x16_add_s(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_dot_i8x16_i7x16_add_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32x4DotI8x16I7x16AddS".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 487)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 487), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 487), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest>::new_run_wasm_relaxed_simd_test_run_wasm_liftoff_i32x4_dot_i8x16_i7x16_add_s_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest {
    pub unsafe fn test_body(&self) { run_wasm_i32x4_dot_i8x16_i7x16_add_s(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_dot_i8x16_i7x16_add_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32x4DotI8x16I7x16AddS".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 487)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 487), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 487), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x4_dot_i8x16_i7x16_add_s_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_i32x4_dot_i8x16_i7x16_add_s(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<i32, i8, i32>::construct(execution_tier));
    let g = r.builder().add_global(WASM_S128.to_value_type());
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    let temp1 = r.allocate_local(WASM_S128.to_value_type());
    let temp2 = r.allocate_local(WASM_S128.to_value_type());
    let temp3 = r.allocate_local(WASM_S128.to_value_type());
    r.build(initializer_list::of(&[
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
        (extract_prefixed_opcode_bytes(EXPR_I32X4_DOT_I8X16_I7X16_ADD_S) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_I32X4_DOT_I8X16_I7X16_ADD_S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_GLOBAL_SET as u8,
        0,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    let range = ValueHelper::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            let range_3 = ValueHelper::get_vector_i32();
            for z in rt::values(range_3.begin(), range_3.end()) {
                let expected = add_with_wraparound(mul_with_wraparound_i32(x as i32 * (y & 0x7F) as i32, 4), z);
                r.call(x, y & 0x7F, z);
                let actual = r.builder().read_global(g).to_s128();
                for i in 0..4i32 {
                    check_eq!(
                        expected,
                        *Ptr::to(&mut actual.to_i32x4()).index_mut(i as usize),
                        c"expected == actual.to_i32x4()[i]"
                    );
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_LIFTOFF_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmLiftoffI32x4DotI8x16I7x16AddSTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X4_DOT_I8X16_I7X16_ADD_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x4DotI8x16I7x16AddSTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_revectorize.p(), true));
        rt::object!(r = WasmRunner3::<i32, f32, f32>::construct(test_execution_tier::TURBOFAN));
        let memory = r.builder().add_memory_elems::<f32>(8, AddressType::I32);
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        r.build(initializer_list::of(&[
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
            0,
            0,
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
            0,
            16,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
        ]));
        let range = qfma_vector_f32();
        for x in rt::values(range.begin(), range.end()) {
            r.call(x.a, x.b, x.c);
            let expected: f32 =
                if expect_fused(test_execution_tier::TURBOFAN) { x.fused_result } else { x.unfused_result };
            for i in 0..4i32 {
                let actual0 = r.builder().read_memory(memory.offset(i as isize));
                let actual1 = r.builder().read_memory(memory.add(4).offset(i as isize));
                // exact
                check_float_result(x.a, x.b, expected, actual0, true);
                // exact
                check_float_result(x.a, x.b, expected, actual1, true);
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMA_TURBOFAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_f32x8_qfma_turbofan_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMA_TURBOFAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasm_F32x8Qfma_turbofan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 519)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 519), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 519), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest>::new_run_wasm_relaxed_simd_test_run_wasm_f32x8_qfma_turbofan_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMA_TURBOFAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMA_TURBOFAN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmF32x8QfmaTurbofanTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_revectorize.p(), true));
        rt::object!(r = WasmRunner3::<i32, f32, f32>::construct(test_execution_tier::TURBOFAN));
        let memory = r.builder().add_memory_elems::<f32>(8, AddressType::I32);
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        r.build(initializer_list::of(&[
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
            0,
            0,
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
            0,
            16,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
        ]));
        let range = qfms_vector_f32();
        for x in rt::values(range.begin(), range.end()) {
            r.call(x.a, x.b, x.c);
            let expected: f32 =
                if expect_fused(test_execution_tier::TURBOFAN) { x.fused_result } else { x.unfused_result };
            for i in 0..4i32 {
                let actual0 = r.builder().read_memory(memory.offset(i as isize));
                let actual1 = r.builder().read_memory(memory.add(4).offset(i as isize));
                // exact
                check_float_result(x.a, x.b, expected, actual0, true);
                // exact
                check_float_result(x.a, x.b, expected, actual1, true);
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMS_TURBOFAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_f32x8_qfms_turbofan_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMS_TURBOFAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasm_F32x8Qfms_turbofan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 556), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest>::new_run_wasm_relaxed_simd_test_run_wasm_f32x8_qfms_turbofan_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMS_TURBOFAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F32X8_QFMS_TURBOFAN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmF32x8QfmsTurbofanTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_revectorize.p(), true));
        rt::object!(r = WasmRunner3::<i32, f64, f64>::construct(test_execution_tier::TURBOFAN));
        let memory = r.builder().add_memory_elems::<f64>(4, AddressType::I32);
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        r.build(initializer_list::of(&[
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
            0,
            0,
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
            0,
            16,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
        ]));
        let range = qfma_vector_f64();
        for x in rt::values(range.begin(), range.end()) {
            r.call(x.a, x.b, x.c);
            let expected: f64 =
                if expect_fused(test_execution_tier::TURBOFAN) { x.fused_result } else { x.unfused_result };
            for i in 0..2i32 {
                let actual0 = r.builder().read_memory(memory.offset(i as isize));
                let actual1 = r.builder().read_memory(memory.add(2).offset(i as isize));
                // exact
                check_float_result(x.a as f32, x.b as f32, expected as f32, actual0 as f32, true);
                // exact
                check_float_result(x.a as f32, x.b as f32, expected as f32, actual1 as f32, true);
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMA_TURBOFAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_f64x4_qfma_turbofan_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMA_TURBOFAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasm_F64x4Qfma_turbofan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 593)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 593), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 593), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest>::new_run_wasm_relaxed_simd_test_run_wasm_f64x4_qfma_turbofan_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMA_TURBOFAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMA_TURBOFAN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmF64x4QfmaTurbofanTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_revectorize.p(), true));
        rt::object!(r = WasmRunner3::<i32, f64, f64>::construct(test_execution_tier::TURBOFAN));
        let memory = r.builder().add_memory_elems::<f64>(4, AddressType::I32);
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        r.build(initializer_list::of(&[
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
            0,
            0,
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
            0,
            16,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
        ]));
        let range = qfms_vector_f64();
        for x in rt::values(range.begin(), range.end()) {
            r.call(x.a, x.b, x.c);
            let expected: f64 =
                if expect_fused(test_execution_tier::TURBOFAN) { x.fused_result } else { x.unfused_result };
            for i in 0..2i32 {
                let actual0 = r.builder().read_memory(memory.offset(i as isize));
                let actual1 = r.builder().read_memory(memory.add(2).offset(i as isize));
                // exact
                check_float_result(x.a as f32, x.b as f32, expected as f32, actual0 as f32, true);
                // exact
                check_float_result(x.a as f32, x.b as f32, expected as f32, actual1 as f32, true);
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMS_TURBOFAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_f64x4_qfms_turbofan_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMS_TURBOFAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasm_F64x4Qfms_turbofan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 630)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 630), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 630), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest>::new_run_wasm_relaxed_simd_test_run_wasm_f64x4_qfms_turbofan_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMS_TURBOFAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_F64X4_QFMS_TURBOFAN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmF64x4QfmsTurbofanTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest {
    pub unsafe fn test_body(&self) {
        let mut l1: [usize; 2] = [0, 1];
        let mut l2: [usize; 2] = [2, 3];
        let mut r1: [usize; 2] = [4, 5];
        let mut r2: [usize; 2] = [6, 7];
        let mut s1: [usize; 2] = [0, 0xFFFF_FFFF_FFFF_FFFF];
        let mut s2: [usize; 2] = [0xFFFF_FFFF_FFFF_FFFF, 0];
        relaxed_lane_select_revec_test_usize(
            l1.p().cast(),
            l2.p().cast(),
            r1.p().cast(),
            r2.p().cast(),
            s1.p().cast(),
            s2.p().cast(),
            TEST_BODY_EXPECTED.p().cast(),
            EXPR_I64X2_RELAXED_LANE_SELECT,
        );
    }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I64X4_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_i64x4_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I64X4_RELAXED_LANE_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasm_I64x4RelaxedLaneSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 720)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 720), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 720), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_i64x4_relaxed_lane_select_test())).0).release().cast())
    };
}

pub static TEST_BODY_EXPECTED: rt::Const<[usize; 4]> = rt::Const::new([4, 1, 2, 7]);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I64X4_RELAXED_LANE_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I64X4_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmI64x4RelaxedLaneSelectTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest {
    pub unsafe fn test_body(&self) {
        let mut l1: [u32; 4] = [0, 1, 2, 3];
        let mut l2: [u32; 4] = [8, 9, 10, 11];
        let mut r1: [u32; 4] = [4, 5, 6, 7];
        let mut r2: [u32; 4] = [12, 13, 14, 15];
        let mut s1: [u32; 4] = [0, 0xFFFF_FFFF, 0, 0xFFFF_FFFF];
        let mut s2: [u32; 4] = [0, 0xFFFF_FFFF, 0, 0xFFFF_FFFF];
        relaxed_lane_select_revec_test_u32(
            l1.p().cast(),
            l2.p().cast(),
            r1.p().cast(),
            r2.p().cast(),
            s1.p().cast(),
            s2.p().cast(),
            RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_RELAXED_LANE_SELECT_TEST_TEST_BODY_EXPECTED.p().cast(),
            EXPR_I32X4_RELAXED_LANE_SELECT,
        );
    }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_i32x8_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_RELAXED_LANE_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasm_I32x8RelaxedLaneSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 733)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 733), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 733), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_i32x8_relaxed_lane_select_test())).0).release().cast())
    };
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_RELAXED_LANE_SELECT_TEST_TEST_BODY_EXPECTED: rt::Const<[u32; 8]> =
    rt::Const::new([4, 1, 6, 3, 12, 9, 14, 11]);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_RELAXED_LANE_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmI32x8RelaxedLaneSelectTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest {
    pub unsafe fn test_body(&self) {
        let mut l1: [u16; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
        let mut r1: [u16; 8] = [8, 9, 10, 11, 12, 13, 14, 15];
        let mut l2: [u16; 8] = [16, 17, 18, 19, 20, 21, 22, 23];
        let mut r2: [u16; 8] = [24, 25, 26, 27, 28, 29, 30, 31];
        let mut s1: [u16; 8] = [0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF];
        let mut s2: [u16; 8] = [0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0];
        relaxed_lane_select_revec_test_u16(
            l1.p().cast(),
            l2.p().cast(),
            r1.p().cast(),
            r2.p().cast(),
            s1.p().cast(),
            s2.p().cast(),
            RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_RELAXED_LANE_SELECT_TEST_TEST_BODY_EXPECTED.p().cast(),
            EXPR_I16X8_RELAXED_LANE_SELECT,
        );
    }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_i16x16_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_RELAXED_LANE_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasm_I16x16RelaxedLaneSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 746)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 746), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 746), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_i16x16_relaxed_lane_select_test())).0).release().cast())
    };
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_RELAXED_LANE_SELECT_TEST_TEST_BODY_EXPECTED: rt::Const<
    [u16; 16],
> = rt::Const::new([8, 1, 10, 3, 12, 5, 14, 7, 16, 25, 18, 27, 20, 29, 22, 31]);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_RELAXED_LANE_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmI16x16RelaxedLaneSelectTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest {
    pub unsafe fn test_body(&self) {
        let mut l1: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let mut r1: [u8; 16] = [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31];
        let mut l2: [u8; 16] = [32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47];
        let mut r2: [u8; 16] = [48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63];
        let mut s1: [u8; 16] = [0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF];
        let mut s2: [u8; 16] = [0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0];
        relaxed_lane_select_revec_test_u8(
            l1.p().cast(),
            l2.p().cast(),
            r1.p().cast(),
            r2.p().cast(),
            s1.p().cast(),
            s2.p().cast(),
            RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I8X32_RELAXED_LANE_SELECT_TEST_TEST_BODY_EXPECTED.p().cast(),
            EXPR_I8X16_RELAXED_LANE_SELECT,
        );
    }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I8X32_RELAXED_LANE_SELECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_i8x32_relaxed_lane_select_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I8X32_RELAXED_LANE_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasm_I8x32RelaxedLaneSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 760)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 760), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 760), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest>::new_run_wasm_relaxed_simd_test_run_wasm_i8x32_relaxed_lane_select_test())).0).release().cast())
    };
}

pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I8X32_RELAXED_LANE_SELECT_TEST_TEST_BODY_EXPECTED: rt::Const<[u8; 32]> =
    rt::Const::new([
        16, 1, 18, 3, 20, 5, 22, 7, 24, 9, 26, 11, 28, 13, 30, 15, 32, 49, 34, 51, 36, 53, 38, 55, 40, 57, 42, 59, 44,
        61, 46, 63,
    ]);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I8X32_RELAXED_LANE_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I8X32_RELAXED_LANE_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmI8x32RelaxedLaneSelectTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_revectorize.p(), true));
        rt::object!(r = WasmRunner3::<i32, i8, i32>::construct(test_execution_tier::TURBOFAN));
        let memory = r.builder().add_memory_elems::<i32>(8, AddressType::I32);
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        r.build(initializer_list::of(&[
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
            (extract_prefixed_opcode_bytes(EXPR_I32X4_DOT_I8X16_I7X16_ADD_S) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_I32X4_DOT_I8X16_I7X16_ADD_S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            SIMD_PREFIX as u8,
            (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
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
            (extract_prefixed_opcode_bytes(EXPR_I32X4_DOT_I8X16_I7X16_ADD_S) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_I32X4_DOT_I8X16_I7X16_ADD_S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            SIMD_PREFIX as u8,
            (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            16,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
        ]));
        let range = ValueHelper::get_vector();
        for x in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::get_vector();
            for y in rt::values(range_2.begin(), range_2.end()) {
                let range_3 = ValueHelper::get_vector_i32();
                for z in rt::values(range_3.begin(), range_3.end()) {
                    let expected = add_with_wraparound(mul_with_wraparound_i32(x as i32 * (y & 0x7F) as i32, 4), z);
                    r.call(x, y & 0x7F, z);
                    for i in 0..4i32 {
                        check_eq!(expected, *memory.offset(i as isize), c"expected == memory[i]");
                        check_eq!(expected, *memory.offset((4 + i) as isize), c"expected == memory[4 + i]");
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_DOT_I8X32_I7X32_ADD_S_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_i32x8_dot_i8x32_i7x32_add_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_DOT_I8X32_I7X32_ADD_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasm_I32x8DotI8x32I7x32AddS".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 781)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 781), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 781), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest>::new_run_wasm_relaxed_simd_test_run_wasm_i32x8_dot_i8x32_i7x32_add_s_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_DOT_I8X32_I7X32_ADD_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I32X8_DOT_I8X32_I7X32_ADD_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmI32x8DotI8x32I7x32AddSTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_revectorize.p(), true));
        rt::object!(r = WasmRunner2::<i32, i8, i8>::construct(test_execution_tier::TURBOFAN));
        let memory = r.builder().add_memory_elems::<i16>(16, AddressType::I32);
        let param1: u8 = 0;
        let param2: u8 = 1;
        r.build(initializer_list::of(&[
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
            (extract_prefixed_opcode_bytes(EXPR_I16X8_DOT_I8X16_I7X16_S) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_I16X8_DOT_I8X16_I7X16_S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            SIMD_PREFIX as u8,
            (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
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
            (extract_prefixed_opcode_bytes(EXPR_I16X8_DOT_I8X16_I7X16_S) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_I16X8_DOT_I8X16_I7X16_S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            SIMD_PREFIX as u8,
            (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            16,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
        ]));
        let range = ValueHelper::get_vector();
        for x in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::get_vector();
            for y in rt::values(range_2.begin(), range_2.end()) {
                r.call(x, y & 0x7F);
                // * 2 because we of (x*y) + (x*y) = 2*x*y
                let expected = mul_with_wraparound_i32(x as i32 * (y & 0x7F) as i32, 2) as i16;
                check_eq!(expected, *memory.add(0), c"expected == memory[0]");
                check_eq!(expected, *memory.add(8), c"expected == memory[8]");
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_DOT_I8X32_I7X32_S_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_i16x16_dot_i8x32_i7x32_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_DOT_I8X32_I7X32_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasm_I16x16DotI8x32I7x32S".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 817)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 817), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 817), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest>::new_run_wasm_relaxed_simd_test_run_wasm_i16x16_dot_i8x32_i7x32_s_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_DOT_I8X32_I7X32_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_I16X16_DOT_I8X32_I7X32_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmI16x16DotI8x32I7x32STestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest {
    pub unsafe fn test_body(&self) { run_f32x8_bin_op_revec_test(EXPR_F32X4_RELAXED_MIN, Some(minimum_f32)); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x8_relaxed_min_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_F32x8RelaxedMin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 847)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 847), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 847), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x8_relaxed_min_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMinTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest {
    pub unsafe fn test_body(&self) { run_f32x8_bin_op_revec_test(EXPR_F32X4_RELAXED_MAX, Some(maximum_f32)); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x8_relaxed_max_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_F32x8RelaxedMax".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 851)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 851), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 851), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f32x8_relaxed_max_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F32X8_RELAXED_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF32x8RelaxedMaxTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest {
    pub unsafe fn test_body(&self) { run_f64x4_bin_op_revec_test(EXPR_F64X2_RELAXED_MIN, Some(minimum_f64)); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x4_relaxed_min_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_F64x4RelaxedMin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 855)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 855), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 855), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x4_relaxed_min_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMinTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest {
    pub unsafe fn test_body(&self) { run_f64x4_bin_op_revec_test(EXPR_F64X2_RELAXED_MAX, Some(maximum_f64)); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x4_relaxed_max_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_F64x4RelaxedMax".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 859)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 859), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 859), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_f64x4_relaxed_max_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_F64X4_RELAXED_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanF64x4RelaxedMaxTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest {
    pub unsafe fn test_body(&self) { i32x8_relaxed_trunc_f32x8_revec_test_u32(EXPR_I32X4_RELAXED_TRUNC_F32X4_U); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_U_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x8_relaxed_trunc_f32x8_u_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32x8RelaxedTruncF32x8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 896)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 896), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 896), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x8_relaxed_trunc_f32x8_u_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8UTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest {
    pub unsafe fn test_body(&self) { i32x8_relaxed_trunc_f32x8_revec_test_i32(EXPR_I32X4_RELAXED_TRUNC_F32X4_S); }
}

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_S_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x8_relaxed_trunc_f32x8_s_test_test_info() {
    *RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmRelaxedSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32x8RelaxedTruncF32x8S".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 900)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 900), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".p(), 900), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest>(TestFactoryImpl::<RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest>::new_run_wasm_relaxed_simd_test_run_wasm_turbofan_i32x8_relaxed_trunc_f32x8_s_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static RUN_WASM_RELAXED_SIMD_TEST_RUN_WASM_TURBOFAN_I32X8_RELAXED_TRUNC_F32X8_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmRelaxedSimdTestRunWasmTurbofanI32x8RelaxedTruncF32x8STestVtable {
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
