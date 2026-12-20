// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc

use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1754_a1754, __Cr_unique_ptr_37eb_d37eb, __Cr_unique_ptr_6f74_66f74, __Cr_unique_ptr_852d_2852d,
    __Cr_unique_ptr_a4ca_4a4ca, __Cr_unique_ptr_ca8d_6ca8d, __Cr_unique_ptr_d361_0d361, __Cr_unique_ptr_d8f6_2d8f6,
    __Cr_unique_ptr_ebf3_0ebf3, __Cr_unique_ptr_f841_8f841, make_unique_T_712, unique_ptr_0239, unique_ptr_0833,
    unique_ptr_08a2, unique_ptr_0a73, unique_ptr_11a2, unique_ptr_1656, unique_ptr_1db3, unique_ptr_3981,
    unique_ptr_4057, unique_ptr_452e, unique_ptr_4f17, unique_ptr_51fa, unique_ptr_57a7, unique_ptr_65d3,
    unique_ptr_663c, unique_ptr_6853, unique_ptr_6b7d, unique_ptr_6c5d, unique_ptr_6ed2, unique_ptr_7836,
    unique_ptr_78e3, unique_ptr_7e3e, unique_ptr_8326, unique_ptr_8495, unique_ptr_86ab, unique_ptr_8b3b,
    unique_ptr_9138, unique_ptr_913a, unique_ptr_939c, unique_ptr_93c4, unique_ptr_9c6f, unique_ptr_a22d,
    unique_ptr_a676, unique_ptr_a6a0, unique_ptr_a876, unique_ptr_abff, unique_ptr_d53d, unique_ptr_d89e,
    unique_ptr_da4a, unique_ptr_df08, unique_ptr_df27, unique_ptr_e25b, unique_ptr_e594, unique_ptr_e7f0,
    unique_ptr_e816, unique_ptr_ecd5, unique_ptr_f945,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::logging::{
    CmpEQImpl_i8_i32_424, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_eb435,
};
use crate::src::base::memory::WriteLittleEndianValue;
use crate::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType_i32_f64, IsValueInRangeForNumericType_u32_f64,
};
use crate::src::base::vector::{base_ArrayVector_T_243_66e3b, base_Vector_d161b};
use crate::src::codegen::cpu_features::{AVX2, CpuFeatures, FMA3};
use crate::src::common::globals::kSimd128Size;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::copies::base::overflowing_math::{AddWithWraparound_i32, MulWithWraparound_i32};
use crate::src::flags::flags::v8_flags;
use crate::src::wasm::value_type::kWasmS128;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, kExprF32x4Qfma, kExprF32x4Qfms, kExprF32x4RelaxedMax, kExprF32x4RelaxedMin, kExprF32x4Splat,
    kExprF64x2Qfma, kExprF64x2Qfms, kExprF64x2RelaxedMax, kExprF64x2RelaxedMin, kExprF64x2Splat, kExprGlobalGet,
    kExprGlobalSet, kExprI16x8DotI8x16I7x16S, kExprI16x8RelaxedLaneSelect, kExprI16x8RelaxedQ15MulRS, kExprI16x8Splat,
    kExprI32Const, kExprI32x4DotI8x16I7x16AddS, kExprI32x4RelaxedLaneSelect, kExprI32x4RelaxedTruncF32x4S,
    kExprI32x4RelaxedTruncF32x4U, kExprI32x4RelaxedTruncF64x2SZero, kExprI32x4RelaxedTruncF64x2UZero, kExprI32x4Splat,
    kExprI64x2RelaxedLaneSelect, kExprI8x16RelaxedLaneSelect, kExprI8x16RelaxedSwizzle, kExprI8x16Splat, kExprLocalGet,
    kExprLocalSet, kExprS128Const, kExprS128LoadMem, kExprS128StoreMem, kSimdPrefix,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::common::wasm::wasm_macro_gen::ExtractPrefixedOpcodeBytes;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_i32_f32_f32_f32, CommonWasmRunner_i32_f64_f64_f64, CommonWasmRunner_i32_i16_i16,
    CommonWasmRunner_i32_i32_i32_i32_i32, CommonWasmRunner_i32_i8_i8, CommonWasmRunner_i32_i8_i8_i32,
    TestExecutionTier, TestingModuleBuilder, WasmRunnerBase, test_execution_tier, wasm_CommonWasmRunner_43501,
    wasm_CommonWasmRunner_ed68f,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_i16_i16;
use crate::test_::unittests::copies::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType_i32_f32, IsValueInRangeForNumericType_u32_f32, checked_cast_i32_CheckOnFailure_f32,
    checked_cast_i32_CheckOnFailure_f64, checked_cast_u32_CheckOnFailure_f32, checked_cast_u32_CheckOnFailure_f64,
};
use crate::test_::unittests::copies::src::utils::utils::SaturateRoundingQMul_i16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner_i32_f32_f32_f32, WasmRunner_i32_f64_f64_f64, WasmRunner_i32_i16_i16,
    WasmRunner_i32_i32_i32_i32_i32, WasmRunner_i32_i8_i8, WasmRunner_i32_i8_i8_i32, wasm_WasmRunner_2f23b,
    wasm_WasmRunner_97b6d,
};
use crate::test_::unittests::wasm::wasm_simd_utils::{
    CheckDoubleResult, CheckFloatResult, Maximum_f32, Maximum_f64, Minimum_f32, Minimum_f64, PlatformCanRepresent,
    RunF32x4BinOpTest, RunF32x8BinOpRevecTest, RunF64x2BinOpTest, RunF64x4BinOpRevecTest, TSSimd256VerifyScope,
    expected_result,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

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

pub const large_n_f64: f64 = 1e200;

pub const large_n_f32: f32 = 1e20;

/// Fused Multiply-Add performs a * b + c.
pub static qfma_array_f64: rt::Const<[FMOperation<f64>; 5]> = rt::Const::new([
    FMOperation::<f64> { a: 2.0, b: 3.0, c: 1.0, fused_result: 7.0, unfused_result: 7.0 },
    FMOperation::<f64> {
        a: large_n_f64,
        b: large_n_f64,
        c: f64::NEG_INFINITY,
        fused_result: f64::NEG_INFINITY,
        unfused_result: f64::NAN,
    },
    FMOperation::<f64> {
        a: -1e200,
        b: large_n_f64,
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

pub static qfma_array_f32: rt::Const<[FMOperation<f32>; 5]> = rt::Const::new([
    FMOperation::<f32> { a: 2.0, b: 3.0, c: 1.0, fused_result: 7.0, unfused_result: 7.0 },
    FMOperation::<f32> {
        a: large_n_f32,
        b: large_n_f32,
        c: f32::NEG_INFINITY,
        fused_result: f32::NEG_INFINITY,
        unfused_result: f32::NAN,
    },
    FMOperation::<f32> {
        a: -1e20,
        b: large_n_f32,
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
pub unsafe fn qfma_vector_f64() -> base_Vector_d161b<FMOperation<f64>> {
    base_ArrayVector_T_243_66e3b::<FMOperation<f64>, 5>(qfma_array_f64.p())
}

#[inline]
pub unsafe fn qfma_vector_f32() -> base_Vector_d161b<FMOperation<f32>> {
    base_ArrayVector_T_243_66e3b::<FMOperation<f32>, 5>(qfma_array_f32.p())
}

/// Fused Multiply-Subtract performs -(a * b) + c.
pub static qfms_array_f64: rt::Const<[FMOperation<f64>; 5]> = rt::Const::new([
    FMOperation::<f64> { a: 2.0, b: 3.0, c: 1.0, fused_result: -5.0, unfused_result: -5.0 },
    FMOperation::<f64> {
        a: large_n_f64,
        b: large_n_f64,
        c: f64::INFINITY,
        fused_result: f64::INFINITY,
        unfused_result: f64::NAN,
    },
    FMOperation::<f64> {
        a: -1e200,
        b: large_n_f64,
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

pub static qfms_array_f32: rt::Const<[FMOperation<f32>; 5]> = rt::Const::new([
    FMOperation::<f32> { a: 2.0, b: 3.0, c: 1.0, fused_result: -5.0, unfused_result: -5.0 },
    FMOperation::<f32> {
        a: large_n_f32,
        b: large_n_f32,
        c: f32::INFINITY,
        fused_result: f32::INFINITY,
        unfused_result: f32::NAN,
    },
    FMOperation::<f32> {
        a: -1e20,
        b: large_n_f32,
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
pub unsafe fn qfms_vector_f64() -> base_Vector_d161b<FMOperation<f64>> {
    base_ArrayVector_T_243_66e3b::<FMOperation<f64>, 5>(qfms_array_f64.p())
}

#[inline]
pub unsafe fn qfms_vector_f32() -> base_Vector_d161b<FMOperation<f32>> {
    base_ArrayVector_T_243_66e3b::<FMOperation<f32>, 5>(qfms_array_f32.p())
}

pub unsafe fn ExpectFused(tier: TestExecutionTier) -> bool {
    // Fused results only when fma3 feature is enabled, and running on TurboFan or
    // Liftoff (which can fall back to TurboFan if FMA is not implemented).
    CpuFeatures::IsSupported(FMA3) && (tier == test_execution_tier::kTurbofan || tier == test_execution_tier::kLiftoff)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test),
    pub Setup:
        unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32x4Qfma(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6f74_66f74);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F32x4Qfma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                116,
            ),
            __Cr_unique_ptr_6f74_66f74::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test>::internal_new_50223(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfma_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32x4Qfma(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c5d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F32x4Qfma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                116,
            ),
            unique_ptr_6c5d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test>::internal_new_d41c3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfma_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F32x4Qfma(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_f32_f32_f32);
    WasmRunner_i32_f32_f32_f32::wasm_ctor_TestExecutionTier_91_da8d6(r, execution_tier);
    let _r = rt::guard(r);
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                value3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfma) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfma) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 22] as *const u8,
            __size_: 22,
        },
    );
    let range_1 = qfma_vector_f32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        CommonWasmRunner_i32_f32_f32_f32::Call_f32_f32_f32(r as *mut CommonWasmRunner_i32_f32_f32_f32, x.a, x.b, x.c);
        let expected: f32 = if ExpectFused(execution_tier) { x.fused_result } else { x.unfused_result };
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..4i32 {
            let actual_lane =
                *__Cr_array_b7f31::<f32, 4>::op_index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
            // exact
            CheckFloatResult(x.a, x.b, expected, actual_lane, true);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test),
    pub Setup:
        unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32x4Qfms(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ecd5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F32x4Qfms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                141,
            ),
            unique_ptr_ecd5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test>::internal_new_b22c2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4Qfms_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32x4Qfms(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ebf3_0ebf3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F32x4Qfms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                141,
            ),
            __Cr_unique_ptr_ebf3_0ebf3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test>::internal_new_695c3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4Qfms_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F32x4Qfms(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_f32_f32_f32);
    WasmRunner_i32_f32_f32_f32::wasm_ctor_TestExecutionTier_91_da8d6(r, execution_tier);
    let _r = rt::guard(r);
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                value3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfms) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfms) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 22] as *const u8,
            __size_: 22,
        },
    );
    let range_1 = qfms_vector_f32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        CommonWasmRunner_i32_f32_f32_f32::Call_f32_f32_f32(r as *mut CommonWasmRunner_i32_f32_f32_f32, x.a, x.b, x.c);
        let expected: f32 = if ExpectFused(execution_tier) { x.fused_result } else { x.unfused_result };
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..4i32 {
            let actual_lane =
                *__Cr_array_b7f31::<f32, 4>::op_index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
            // exact
            CheckFloatResult(x.a, x.b, expected, actual_lane, true);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test),
    pub Setup:
        unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64x2Qfma(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_452e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F64x2Qfma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                166,
            ),
            unique_ptr_452e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test>::internal_new_49835(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfma_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64x2Qfma(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8b3b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F64x2Qfma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                166,
            ),
            unique_ptr_8b3b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test>::internal_new_e9ce1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfma_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F64x2Qfma(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_f64_f64_f64);
    WasmRunner_i32_f64_f64_f64::wasm_ctor_TestExecutionTier_91_5a165(r, execution_tier);
    let _r = rt::guard(r);
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                value3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Qfma) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Qfma) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 22] as *const u8,
            __size_: 22,
        },
    );
    let range_1 = qfma_vector_f64();
    for x in rt::values(range_1.begin(), range_1.end()) {
        CommonWasmRunner_i32_f64_f64_f64::Call_f64_f64_f64(r as *mut CommonWasmRunner_i32_f64_f64_f64, x.a, x.b, x.c);
        let expected: f64 = if ExpectFused(execution_tier) { x.fused_result } else { x.unfused_result };
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..2i32 {
            let actual_lane =
                *__Cr_array_b7f31::<f64, 2>::op_index(&mut Simd128::to_f64x2(&raw const actual), i as usize);
            // exact
            CheckDoubleResult(x.a, x.b, expected, actual_lane, true);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test),
    pub Setup:
        unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64x2Qfms(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7836);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F64x2Qfms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                191,
            ),
            unique_ptr_7836::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test>::internal_new_c3214(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2Qfms_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64x2Qfms(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8326);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F64x2Qfms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                191,
            ),
            unique_ptr_8326::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test>::internal_new_89f70(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2Qfms_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F64x2Qfms(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_f64_f64_f64);
    WasmRunner_i32_f64_f64_f64::wasm_ctor_TestExecutionTier_91_5a165(r, execution_tier);
    let _r = rt::guard(r);
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                value1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                value3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Qfms) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Qfms) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 22] as *const u8,
            __size_: 22,
        },
    );
    let range_1 = qfms_vector_f64();
    for x in rt::values(range_1.begin(), range_1.end()) {
        CommonWasmRunner_i32_f64_f64_f64::Call_f64_f64_f64(r as *mut CommonWasmRunner_i32_f64_f64_f64, x.a, x.b, x.c);
        let expected: f64 = if ExpectFused(execution_tier) { x.fused_result } else { x.unfused_result };
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..2i32 {
            let actual_lane =
                *__Cr_array_b7f31::<f64, 2>::op_index(&mut Simd128::to_f64x2(&raw const actual), i as usize);
            // exact
            CheckDoubleResult(x.a, x.b, expected, actual_lane, true);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(scope_liftoff_only0, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope_liftoff_only0, &raw mut (*v8_flags.p()).liftoff_only, true);
        let _scope_liftoff_only0 = rt::guard(scope_liftoff_only0);
        let execution_tier = test_execution_tier::kLiftoff;
        rt::local!(r, WasmRunner_i32_f32_f32_f32);
        WasmRunner_i32_f32_f32_f32::wasm_ctor_TestExecutionTier_91_da8d6(r, execution_tier);
        let _r = rt::guard(r);
        let local = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        let g = TestingModuleBuilder::AddGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmS128.to_ValueType(),
        );
        let value1: u8 = 0;
        let value2: u8 = 1;
        let value3: u8 = 2;
        // Get the first arg from a local so that the register is blocked even
        // after the arguments have been popped off the stack. This ensures that
        // the first source register is not also the destination.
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
                    local,
                    kExprLocalGet as u8,
                    local,
                    kExprLocalGet as u8,
                    value2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    value3,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfma) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfma) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprGlobalSet as u8,
                    0u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 26] as *const u8,
                __size_: 26,
            },
        );
        let range_1 = qfma_vector_f32();
        for x in rt::values(range_1.begin(), range_1.end()) {
            CommonWasmRunner_i32_f32_f32_f32::Call_f32_f32_f32(
                r as *mut CommonWasmRunner_i32_f32_f32_f32,
                x.a,
                x.b,
                x.c,
            );
            let expected: f32 = if ExpectFused(execution_tier) { x.fused_result } else { x.unfused_result };
            let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..4i32 {
                let actual_lane =
                    *__Cr_array_b7f31::<f32, 4>::op_index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
                // exact
                CheckFloatResult(x.a, x.b, expected, actual_lane, true);
            }
        }
    }
}

pub static RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_939c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasm_RegressFmaReg_liftoff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                216,
            ),
            unique_ptr_939c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test,
                >::internal_new_44018());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasm_RegressFmaReg_liftoff_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

/// Helper to convert an array of T into an array of uint8_t to be used a v128
/// constants.
pub unsafe fn as_uint8_u8_16(src: *const u8) -> __Cr_array_b7f31<u8, 16> {
    rt::local!(arr, __Cr_array_b7f31<u8, 16>);
    for i in 0..16usize {
        WriteLittleEndianValue::<u8>(__Cr_array_b7f31::<u8, 16>::op_index(arr, 0).add(i), *src.add(i));
    }
    *arr
}

pub unsafe fn as_uint8<T: Copy, const N: usize>(src: *const T) -> __Cr_array_b7f31<u8, 16> {
    rt::local!(arr, __Cr_array_b7f31<u8, 16>);
    for i in 0..N {
        WriteLittleEndianValue::<T>((__Cr_array_b7f31::<u8, 16>::op_index(arr, 0) as *mut T).add(i), *src.add(i));
    }
    *arr
}

pub unsafe fn RelaxedLaneSelectTest_u8_16(
    execution_tier: TestExecutionTier,
    v1: *const u8,
    v2: *const u8,
    s: *const u8,
    expected: *const u8,
    laneselect: WasmOpcode,
) {
    let mut lhs = as_uint8_u8_16(v1);
    let mut rhs = as_uint8_u8_16(v2);
    let mut mask = as_uint8_u8_16(s);
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    let dst =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 0),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 1),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 2),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 3),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 4),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 5),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 6),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 7),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 8),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 9),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 10),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 11),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 12),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 13),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 14),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 15),
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 0),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 1),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 2),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 3),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 4),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 5),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 6),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 7),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 8),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 9),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 10),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 11),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 12),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 13),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 14),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 15),
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 0),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 1),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 2),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 3),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 4),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 5),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 6),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 7),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 8),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 9),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 10),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 11),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 12),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 13),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 14),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 15),
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 64] as *const u8,
            __size_: 64,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
    let actual =
        WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), dst));
    for i in 0..16i32 {
        let actual_lane = *Simd128::bytes(&raw const actual).offset(i as isize);
        let _cmp = base_CmpEQImpl_T_T_424_16181(*expected.offset(i as isize), actual_lane);
        rt::check!(_cmp, V8_Fatal, c"expected[i] == actual_lane");
    }
}

pub unsafe fn RelaxedLaneSelectTest_u32_4(
    execution_tier: TestExecutionTier,
    v1: *const u32,
    v2: *const u32,
    s: *const u32,
    expected: *const u32,
    laneselect: WasmOpcode,
) {
    let mut lhs = as_uint8::<u32, 4>(v1);
    let mut rhs = as_uint8::<u32, 4>(v2);
    let mut mask = as_uint8::<u32, 4>(s);
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    let dst =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 0),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 1),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 2),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 3),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 4),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 5),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 6),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 7),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 8),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 9),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 10),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 11),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 12),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 13),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 14),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 15),
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 0),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 1),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 2),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 3),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 4),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 5),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 6),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 7),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 8),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 9),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 10),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 11),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 12),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 13),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 14),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 15),
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 0),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 1),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 2),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 3),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 4),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 5),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 6),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 7),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 8),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 9),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 10),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 11),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 12),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 13),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 14),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 15),
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 64] as *const u8,
            __size_: 64,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
    let actual =
        WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), dst));
    for i in 0..4i32 {
        let actual_lane = *(Simd128::bytes(&raw const actual) as *const u32).offset(i as isize);
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(*expected.offset(i as isize), actual_lane);
        rt::check!(_cmp, V8_Fatal, c"expected[i] == actual_lane");
    }
}

pub unsafe fn RelaxedLaneSelectTest_usize_2(
    execution_tier: TestExecutionTier,
    v1: *const usize,
    v2: *const usize,
    s: *const usize,
    expected: *const usize,
    laneselect: WasmOpcode,
) {
    let mut lhs = as_uint8::<usize, 2>(v1);
    let mut rhs = as_uint8::<usize, 2>(v2);
    let mut mask = as_uint8::<usize, 2>(s);
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    let dst =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 0),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 1),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 2),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 3),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 4),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 5),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 6),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 7),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 8),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 9),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 10),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 11),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 12),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 13),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 14),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 15),
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 0),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 1),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 2),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 3),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 4),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 5),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 6),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 7),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 8),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 9),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 10),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 11),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 12),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 13),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 14),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 15),
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 0),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 1),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 2),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 3),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 4),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 5),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 6),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 7),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 8),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 9),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 10),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 11),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 12),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 13),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 14),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 15),
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 64] as *const u8,
            __size_: 64,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
    let actual =
        WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), dst));
    for i in 0..2i32 {
        let actual_lane = *(Simd128::bytes(&raw const actual) as *const usize).offset(i as isize);
        let _cmp = CmpEQImpl_usize_usize(*expected.offset(i as isize), actual_lane);
        rt::check!(_cmp, V8_Fatal, c"expected[i] == actual_lane");
    }
}

pub unsafe fn RelaxedLaneSelectTest_u16_8(
    execution_tier: TestExecutionTier,
    v1: *const u16,
    v2: *const u16,
    s: *const u16,
    expected: *const u16,
    laneselect: WasmOpcode,
) {
    let mut lhs = as_uint8::<u16, 8>(v1);
    let mut rhs = as_uint8::<u16, 8>(v2);
    let mut mask = as_uint8::<u16, 8>(s);
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    let dst =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 0),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 1),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 2),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 3),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 4),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 5),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 6),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 7),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 8),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 9),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 10),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 11),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 12),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 13),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 14),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut lhs, 15),
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 0),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 1),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 2),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 3),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 4),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 5),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 6),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 7),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 8),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 9),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 10),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 11),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 12),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 13),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 14),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut rhs, 15),
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 0),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 1),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 2),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 3),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 4),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 5),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 6),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 7),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 8),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 9),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 10),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 11),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 12),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 13),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 14),
                *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut mask, 15),
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 64] as *const u8,
            __size_: 64,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
    let actual =
        WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), dst));
    for i in 0..8i32 {
        let actual_lane = *(Simd128::bytes(&raw const actual) as *const u16).offset(i as isize);
        let _cmp = base_CmpEQImpl_T_T_424_eb435(*expected.offset(i as isize), actual_lane);
        rt::check!(_cmp, V8_Fatal, c"expected[i] == actual_lane");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I8x16RelaxedLaneSelect(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0239);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I8x16RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                283,
            ),
            unique_ptr_0239::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test,
                >::internal_new_a1856());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I8x16RelaxedLaneSelect(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a22d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I8x16RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                283,
            ),
            unique_ptr_a22d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test,
                >::internal_new_08d65());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I8x16RelaxedLaneSelect(execution_tier: TestExecutionTier) {
    RelaxedLaneSelectTest_u8_16(
        execution_tier,
        RunWasm_I8x16RelaxedLaneSelect_v1.p() as *const u8,
        RunWasm_I8x16RelaxedLaneSelect_v2.p() as *const u8,
        RunWasm_I8x16RelaxedLaneSelect_s.p() as *const u8,
        RunWasm_I8x16RelaxedLaneSelect_expected.p() as *const u8,
        kExprI8x16RelaxedLaneSelect,
    );
}

pub static RunWasm_I8x16RelaxedLaneSelect_v1: rt::Const<[u8; 16]> =
    rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);

pub static RunWasm_I8x16RelaxedLaneSelect_v2: rt::Const<[u8; 16]> =
    rt::Const::new([16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31]);

pub static RunWasm_I8x16RelaxedLaneSelect_s: rt::Const<[u8; 16]> =
    rt::Const::new([0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF]);

pub static RunWasm_I8x16RelaxedLaneSelect_expected: rt::Const<[u8; 16]> =
    rt::Const::new([16, 1, 18, 3, 20, 5, 22, 7, 24, 9, 26, 11, 28, 13, 30, 15]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I16x8RelaxedLaneSelect(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a4ca_4a4ca);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I16x8RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                297,
            ),
            __Cr_unique_ptr_a4ca_4a4ca::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test,
                >::internal_new_e3f5b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I16x8RelaxedLaneSelect(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_93c4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I16x8RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                297,
            ),
            unique_ptr_93c4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test,
                >::internal_new_7b405());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I16x8RelaxedLaneSelect(execution_tier: TestExecutionTier) {
    let mut v1: [u16; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut v2: [u16; 8] = [8, 9, 10, 11, 12, 13, 14, 15];
    let mut s: [u16; 8] = [0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF];
    RelaxedLaneSelectTest_u16_8(
        execution_tier,
        &raw mut v1 as *const u16,
        &raw mut v2 as *const u16,
        &raw mut s as *const u16,
        RunWasm_I16x8RelaxedLaneSelect_expected.p() as *const u16,
        kExprI16x8RelaxedLaneSelect,
    );
}

pub static RunWasm_I16x8RelaxedLaneSelect_expected: rt::Const<[u16; 8]> = rt::Const::new([8, 1, 10, 3, 12, 5, 14, 7]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32x4RelaxedLaneSelect(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8495);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32x4RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                307,
            ),
            unique_ptr_8495::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test,
                >::internal_new_aa1b3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32x4RelaxedLaneSelect(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_913a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32x4RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                307,
            ),
            unique_ptr_913a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test,
                >::internal_new_069c3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32x4RelaxedLaneSelect(execution_tier: TestExecutionTier) {
    let mut v1: [u32; 4] = [0, 1, 2, 3];
    let mut v2: [u32; 4] = [4, 5, 6, 7];
    let mut s: [u32; 4] = [0, 0xFFFF_FFFF, 0, 0xFFFF_FFFF];
    RelaxedLaneSelectTest_u32_4(
        execution_tier,
        &raw mut v1 as *const u32,
        &raw mut v2 as *const u32,
        &raw mut s as *const u32,
        RunWasm_I32x4RelaxedLaneSelect_expected.p() as *const u32,
        kExprI32x4RelaxedLaneSelect,
    );
}

pub static RunWasm_I32x4RelaxedLaneSelect_expected: rt::Const<[u32; 4]> = rt::Const::new([4, 1, 6, 3]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64x2RelaxedLaneSelect(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_df27);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64x2RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                317,
            ),
            unique_ptr_df27::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test,
                >::internal_new_0b804());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I64x2RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64x2RelaxedLaneSelect(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ca8d_6ca8d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64x2RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                317,
            ),
            __Cr_unique_ptr_ca8d_6ca8d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test,
                >::internal_new_969fb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I64x2RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64x2RelaxedLaneSelect(execution_tier: TestExecutionTier) {
    let mut v1: [usize; 2] = [0, 1];
    let mut v2: [usize; 2] = [2, 3];
    let mut s: [usize; 2] = [0, 0xFFFF_FFFF_FFFF_FFFF];
    RelaxedLaneSelectTest_usize_2(
        execution_tier,
        &raw mut v1 as *const usize,
        &raw mut v2 as *const usize,
        &raw mut s as *const usize,
        RunWasm_I64x2RelaxedLaneSelect_expected.p() as *const usize,
        kExprI64x2RelaxedLaneSelect,
    );
}

pub static RunWasm_I64x2RelaxedLaneSelect_expected: rt::Const<[usize; 2]> = rt::Const::new([2, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32x4RelaxedMin(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a73);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F32x4RelaxedMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                327,
            ),
            unique_ptr_0a73::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test,
                >::internal_new_ae226());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32x4RelaxedMin(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e25b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F32x4RelaxedMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                327,
            ),
            unique_ptr_e25b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test,
                >::internal_new_0879f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F32x4RelaxedMin(execution_tier: TestExecutionTier) {
    RunF32x4BinOpTest(execution_tier, kExprF32x4RelaxedMin, Some(Minimum_f32));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32x4RelaxedMax(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d53d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F32x4RelaxedMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                331,
            ),
            unique_ptr_d53d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test,
                >::internal_new_76d3c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F32x4RelaxedMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32x4RelaxedMax(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e594);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F32x4RelaxedMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                331,
            ),
            unique_ptr_e594::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test,
                >::internal_new_33882());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x4RelaxedMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F32x4RelaxedMax(execution_tier: TestExecutionTier) {
    RunF32x4BinOpTest(execution_tier, kExprF32x4RelaxedMax, Some(Maximum_f32));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64x2RelaxedMin(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_852d_2852d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F64x2RelaxedMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                335,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                335,
            ),
            __Cr_unique_ptr_852d_2852d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test,
                >::internal_new_0ba80());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64x2RelaxedMin(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7e3e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F64x2RelaxedMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                335,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                335,
            ),
            unique_ptr_7e3e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test,
                >::internal_new_66d5b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F64x2RelaxedMin(execution_tier: TestExecutionTier) {
    RunF64x2BinOpTest(execution_tier, kExprF64x2RelaxedMin, Some(Minimum_f64));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64x2RelaxedMax(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d361_0d361);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F64x2RelaxedMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                339,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                339,
            ),
            __Cr_unique_ptr_d361_0d361::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test,
                >::internal_new_3a69f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_F64x2RelaxedMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F64x2RelaxedMax(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_78e3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F64x2RelaxedMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                339,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                339,
            ),
            unique_ptr_78e3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test,
                >::internal_new_56f7c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x2RelaxedMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F64x2RelaxedMax(execution_tier: TestExecutionTier) {
    RunF64x2BinOpTest(execution_tier, kExprF64x2RelaxedMax, Some(Maximum_f64));
}

/// For relaxed trunc instructions, don't test out of range values.
/// FloatType comes later so caller can rely on template argument deduction and
/// just pass IntType.
pub unsafe fn ShouldSkipTestingConstant_i32_f64(x: f64) -> bool {
    isnan_f64(x) || !IsValueInRangeForNumericType_i32_f64(x) || !PlatformCanRepresent::<f64>(x)
}

pub unsafe fn ShouldSkipTestingConstant_i32_f32(x: f32) -> bool {
    isnan(x) || !IsValueInRangeForNumericType_i32_f32(x) || !PlatformCanRepresent::<f32>(x)
}

pub unsafe fn ShouldSkipTestingConstant_u32_f64(x: f64) -> bool {
    isnan_f64(x) || !IsValueInRangeForNumericType_u32_f64(x) || !PlatformCanRepresent::<f64>(x)
}

pub unsafe fn ShouldSkipTestingConstant_u32_f32(x: f32) -> bool {
    isnan(x) || !IsValueInRangeForNumericType_u32_f32(x) || !PlatformCanRepresent::<f32>(x)
}

pub unsafe fn IntRelaxedTruncFloatTest_i32_f64(
    execution_tier: TestExecutionTier,
    trunc_op: WasmOpcode,
    splat_op: WasmOpcode,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f64>);
    wasm_WasmRunner_97b6d::<i32, f64>::wasm_ctor_TestExecutionTier_91_e8812(r, execution_tier);
    let _r = rt::guard(r);
    let g0 =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    let lanes = (kSimd128Size as usize / size_of::<f64>()) as i32;
    // global[0] = trunc(splat(local[0])).
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(splat_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let range_1 = ValueHelper::GetVector_f64();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if ShouldSkipTestingConstant_i32_f64(x) {
            continue;
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_ed68f::<i32, f64>::wasm_Call_f64_a7b7b(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, f64>,
                x,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call(x)");
        let expected = checked_cast_i32_CheckOnFailure_f64(x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g0,
        ));
        for i in 0..lanes {
            let actual_lane = *(Simd128::bytes(&raw const actual) as *const i32).offset(i as isize);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, actual_lane);
            rt::check!(_cmp, V8_Fatal, c"expected == actual_lane");
        }
    }
}

pub unsafe fn IntRelaxedTruncFloatTest_i32_f32(
    execution_tier: TestExecutionTier,
    trunc_op: WasmOpcode,
    splat_op: WasmOpcode,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f32>);
    wasm_WasmRunner_97b6d::<i32, f32>::wasm_ctor_TestExecutionTier_91_e7d5e(r, execution_tier);
    let _r = rt::guard(r);
    let g0 =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    let lanes = (kSimd128Size as usize / size_of::<f32>()) as i32;
    // global[0] = trunc(splat(local[0])).
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(splat_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let range_1 = ValueHelper::GetVector_f32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if ShouldSkipTestingConstant_i32_f32(x) {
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
        let expected = checked_cast_i32_CheckOnFailure_f32(x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g0,
        ));
        for i in 0..lanes {
            let actual_lane = *(Simd128::bytes(&raw const actual) as *const i32).offset(i as isize);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, actual_lane);
            rt::check!(_cmp, V8_Fatal, c"expected == actual_lane");
        }
    }
}

pub unsafe fn IntRelaxedTruncFloatTest_u32_f64(
    execution_tier: TestExecutionTier,
    trunc_op: WasmOpcode,
    splat_op: WasmOpcode,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f64>);
    wasm_WasmRunner_97b6d::<i32, f64>::wasm_ctor_TestExecutionTier_91_e8812(r, execution_tier);
    let _r = rt::guard(r);
    let g0 =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    let lanes = (kSimd128Size as usize / size_of::<f64>()) as i32;
    // global[0] = trunc(splat(local[0])).
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(splat_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let range_1 = ValueHelper::GetVector_f64();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if ShouldSkipTestingConstant_u32_f64(x) {
            continue;
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_ed68f::<i32, f64>::wasm_Call_f64_a7b7b(
                r as *mut wasm_CommonWasmRunner_ed68f<i32, f64>,
                x,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call(x)");
        let expected = checked_cast_u32_CheckOnFailure_f64(x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g0,
        ));
        for i in 0..lanes {
            let actual_lane = *(Simd128::bytes(&raw const actual) as *const u32).offset(i as isize);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual_lane);
            rt::check!(_cmp, V8_Fatal, c"expected == actual_lane");
        }
    }
}

pub unsafe fn IntRelaxedTruncFloatTest_u32_f32(
    execution_tier: TestExecutionTier,
    trunc_op: WasmOpcode,
    splat_op: WasmOpcode,
) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f32>);
    wasm_WasmRunner_97b6d::<i32, f32>::wasm_ctor_TestExecutionTier_91_e7d5e(r, execution_tier);
    let _r = rt::guard(r);
    let g0 =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    let lanes = (kSimd128Size as usize / size_of::<f32>()) as i32;
    // global[0] = trunc(splat(local[0])).
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(splat_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let range_1 = ValueHelper::GetVector_f32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if ShouldSkipTestingConstant_u32_f32(x) {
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
        let expected = checked_cast_u32_CheckOnFailure_f32(x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g0,
        ));
        for i in 0..lanes {
            let actual_lane = *(Simd128::bytes(&raw const actual) as *const u32).offset(i as isize);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual_lane);
            rt::check!(_cmp, V8_Fatal, c"expected == actual_lane");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32x4RelaxedTruncF64x2SZero(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_65d3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                381,
            ),
            unique_ptr_65d3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test,
                >::internal_new_ad3de());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2SZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32x4RelaxedTruncF64x2SZero(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a676);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                381,
            ),
            unique_ptr_a676::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test,
                >::internal_new_c781d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2SZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32x4RelaxedTruncF64x2SZero(execution_tier: TestExecutionTier) {
    IntRelaxedTruncFloatTest_i32_f64(execution_tier, kExprI32x4RelaxedTruncF64x2SZero, kExprF64x2Splat);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32x4RelaxedTruncF64x2UZero(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1db3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                386,
            ),
            unique_ptr_1db3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test,
                >::internal_new_98110());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF64x2UZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32x4RelaxedTruncF64x2UZero(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e7f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                386,
            ),
            unique_ptr_e7f0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test,
                >::internal_new_bc8c4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF64x2UZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32x4RelaxedTruncF64x2UZero(execution_tier: TestExecutionTier) {
    IntRelaxedTruncFloatTest_u32_f64(execution_tier, kExprI32x4RelaxedTruncF64x2UZero, kExprF64x2Splat);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32x4RelaxedTruncF32x4S(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4057);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32x4RelaxedTruncF32x4S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_4057::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test,
                >::internal_new_70b39());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4S_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32x4RelaxedTruncF32x4S(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1754_a1754);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32x4RelaxedTruncF32x4S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                391,
            ),
            __Cr_unique_ptr_1754_a1754::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test,
                >::internal_new_d38b7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4S_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32x4RelaxedTruncF32x4S(execution_tier: TestExecutionTier) {
    IntRelaxedTruncFloatTest_i32_f32(execution_tier, kExprI32x4RelaxedTruncF32x4S, kExprF32x4Splat);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32x4RelaxedTruncF32x4U(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1656);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32x4RelaxedTruncF32x4U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                396,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                396,
            ),
            unique_ptr_1656::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test,
                >::internal_new_4fc38());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4RelaxedTruncF32x4U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32x4RelaxedTruncF32x4U(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9c6f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32x4RelaxedTruncF32x4U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                396,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                396,
            ),
            unique_ptr_9c6f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test,
                >::internal_new_e4a0e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4RelaxedTruncF32x4U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32x4RelaxedTruncF32x4U(execution_tier: TestExecutionTier) {
    IntRelaxedTruncFloatTest_u32_f32(execution_tier, kExprI32x4RelaxedTruncF32x4U, kExprF32x4Splat);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I8x16RelaxedSwizzle(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d8f6_2d8f6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I8x16RelaxedSwizzle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                401,
            ),
            __Cr_unique_ptr_d8f6_2d8f6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test,
                >::internal_new_f2c2b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I8x16RelaxedSwizzle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I8x16RelaxedSwizzle(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d89e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I8x16RelaxedSwizzle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                401,
            ),
            unique_ptr_d89e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test,
                >::internal_new_e8fd2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I8x16RelaxedSwizzle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I8x16RelaxedSwizzle(execution_tier: TestExecutionTier) {
    // Output is only defined for indices in the range [0,15].
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    let dst =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    let src =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    let indices =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprGlobalGet as u8,
                1,
                kExprGlobalGet as u8,
                2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16RelaxedSwizzle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16RelaxedSwizzle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    rt::local!(src_val, __Cr_array_b7f31<i8, 16>);
    rt::local!(indices_val, __Cr_array_b7f31<i8, 16>);
    for i in 0..RunWasm_I8x16RelaxedSwizzle_kElems {
        *__Cr_array_b7f31::<i8, 16>::op_index(src_val, i as usize) =
            RunWasm_I8x16RelaxedSwizzle_kElems.wrapping_sub(i).wrapping_sub(1) as i8;
        *__Cr_array_b7f31::<i8, 16>::op_index(indices_val, i as usize) =
            RunWasm_I8x16RelaxedSwizzle_kElems.wrapping_sub(i).wrapping_sub(1) as i8;
    }
    TestingModuleBuilder::WriteGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), src, {
        rt::local!(v_1, WasmValue);
        WasmValue::ctor_Simd128(v_1, Simd128::new_array_i8_16(*src_val));
        *v_1
    });
    TestingModuleBuilder::WriteGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), indices, {
        rt::local!(v_2, WasmValue);
        WasmValue::ctor_Simd128(v_2, Simd128::new_array_i8_16(*indices_val));
        *v_2
    });
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
    let actual =
        WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), dst));
    for i in 0..RunWasm_I8x16RelaxedSwizzle_kElems {
        let _cmp = CmpEQImpl_i8_i32_424(
            *__Cr_array_b7f31::<i8, 16>::op_index(&mut Simd128::to_i8x16(&raw const actual), i as usize),
            i,
        );
        rt::check!(_cmp, V8_Fatal, c"actual.to_i8x16()[i] == i");
    }
}

pub const RunWasm_I8x16RelaxedSwizzle_kElems: i32 = (kSimd128Size as usize / size_of::<u8>()) as i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I16x8RelaxedQ15MulRS(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_08a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I16x8RelaxedQ15MulRS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                427,
            ),
            unique_ptr_08a2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test,
                >::internal_new_d8b04());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8RelaxedQ15MulRS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I16x8RelaxedQ15MulRS(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0833);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I16x8RelaxedQ15MulRS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                427,
            ),
            unique_ptr_0833::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test,
                >::internal_new_5e7bf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8RelaxedQ15MulRS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I16x8RelaxedQ15MulRS(execution_tier: TestExecutionTier) {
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
                ((ExtractPrefixedOpcodeBytes(kExprI16x8RelaxedQ15MulRS) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8RelaxedQ15MulRS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
            // Results are dependent on the underlying hardware when both inputs are
            // INT16_MIN, we could do something specific to test for x64/ARM behavior
            // but predictably other supported V8 platforms will have to test specific
            // behavior in that case, given that the lowering is fairly
            // straighforward, and occurence of this in higher level programs is rare,
            // this is okay to skip.
            if x as i32 == -32767 - 1 && y as i32 == -32767 - 1 {
                break;
            }
            CommonWasmRunner_i32_i16_i16::Call_i16_i16(r as *mut CommonWasmRunner_i32_i16_i16, x, y);
            let expected = SaturateRoundingQMul_i16(x, y);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I16x8DotI8x16I7x16S(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3981);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I16x8DotI8x16I7x16S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                461,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                461,
            ),
            unique_ptr_3981::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test,
                >::internal_new_3cddf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I16x8DotI8x16I7x16S_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I16x8DotI8x16I7x16S(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6853);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I16x8DotI8x16I7x16S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                461,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                461,
            ),
            unique_ptr_6853::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test,
                >::internal_new_a792f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I16x8DotI8x16I7x16S_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I16x8DotI8x16I7x16S(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_i8_i8);
    WasmRunner_i32_i8_i8::wasm_ctor_TestExecutionTier_91_762a6(r, execution_tier);
    let _r = rt::guard(r);
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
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
                ((ExtractPrefixedOpcodeBytes(kExprI16x8DotI8x16I7x16S) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8DotI8x16I7x16S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
            CommonWasmRunner_i32_i8_i8::Call(r as *mut CommonWasmRunner_i32_i8_i8, x, y & 0x7F);
            // * 2 because we of (x*y) + (x*y) = 2*x*y
            let expected = MulWithWraparound_i32((x as i32).wrapping_mul((y & 0x7F) as i32), 2) as i16;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32x4DotI8x16I7x16AddS(test_execution_tier::kLiftoff); }
}

pub static RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_51fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32x4DotI8x16I7x16AddS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                487,
            ),
            unique_ptr_51fa::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test,
                >::internal_new_c98a7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmLiftoff_I32x4DotI8x16I7x16AddS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32x4DotI8x16I7x16AddS(test_execution_tier::kTurbofan); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_57a7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32x4DotI8x16I7x16AddS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                487,
            ),
            unique_ptr_57a7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test,
                >::internal_new_41538());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x4DotI8x16I7x16AddS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32x4DotI8x16I7x16AddS(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_i8_i8_i32);
    WasmRunner_i32_i8_i8_i32::wasm_ctor_TestExecutionTier_91_2aaa5(r, execution_tier);
    let _r = rt::guard(r);
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    let value1: u8 = 0;
    let value2: u8 = 1;
    let value3: u8 = 2;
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
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                value3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp3,
                kExprLocalGet as u8,
                temp1,
                kExprLocalGet as u8,
                temp2,
                kExprLocalGet as u8,
                temp3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4DotI8x16I7x16AddS) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4DotI8x16I7x16AddS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 34] as *const u8,
            __size_: 34,
        },
    );
    let range_1 = ValueHelper::GetVector_i8();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i8();
        for y in rt::values(range_2.begin(), range_2.end()) {
            let range_3 = ValueHelper::GetVector_i32();
            for z in rt::values(range_3.begin(), range_3.end()) {
                let expected =
                    AddWithWraparound_i32(MulWithWraparound_i32((x as i32).wrapping_mul((y & 0x7F) as i32), 4), z);
                CommonWasmRunner_i32_i8_i8_i32::Call(r as *mut CommonWasmRunner_i32_i8_i8_i32, x, y & 0x7F, z);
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        rt::local!(scope_wasm_revectorize1, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            scope_wasm_revectorize1,
            &raw mut (*v8_flags.p()).wasm_revectorize,
            true,
        );
        let _scope_wasm_revectorize1 = rt::guard(scope_wasm_revectorize1);
        rt::local!(r, WasmRunner_i32_f32_f32_f32);
        WasmRunner_i32_f32_f32_f32::wasm_ctor_TestExecutionTier_91_da8d6(r, test_execution_tier::kTurbofan);
        let _r = rt::guard(r);
        let memory = TestingModuleBuilder::AddMemoryElems::<f32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            8,
            address_type::kI32,
        );
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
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
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param3,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfma) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfma) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param3,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfma) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfma) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    16u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 52] as *const u8,
                __size_: 52,
            },
        );
        let range_1 = qfma_vector_f32();
        for x in rt::values(range_1.begin(), range_1.end()) {
            CommonWasmRunner_i32_f32_f32_f32::Call_f32_f32_f32(
                r as *mut CommonWasmRunner_i32_f32_f32_f32,
                x.a,
                x.b,
                x.c,
            );
            let expected: f32 =
                if ExpectFused(test_execution_tier::kTurbofan) { x.fused_result } else { x.unfused_result };
            for i in 0..4i32 {
                let actual0 = TestingModuleBuilder::ReadMemory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                );
                let actual1 = TestingModuleBuilder::ReadMemory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(4).offset(i as isize),
                );
                // exact
                CheckFloatResult(x.a, x.b, expected, actual0, true);
                // exact
                CheckFloatResult(x.a, x.b, expected, actual1, true);
            }
        }
    }
}

pub static RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a876);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasm_F32x8Qfma_turbofan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                519,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                519,
            ),
            unique_ptr_a876::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test>::internal_new_c4bd8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasm_F32x8Qfma_turbofan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        rt::local!(scope_wasm_revectorize2, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            scope_wasm_revectorize2,
            &raw mut (*v8_flags.p()).wasm_revectorize,
            true,
        );
        let _scope_wasm_revectorize2 = rt::guard(scope_wasm_revectorize2);
        rt::local!(r, WasmRunner_i32_f32_f32_f32);
        WasmRunner_i32_f32_f32_f32::wasm_ctor_TestExecutionTier_91_da8d6(r, test_execution_tier::kTurbofan);
        let _r = rt::guard(r);
        let memory = TestingModuleBuilder::AddMemoryElems::<f32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            8,
            address_type::kI32,
        );
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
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
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param3,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfms) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfms) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param3,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfms) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF32x4Qfms) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    16u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 52] as *const u8,
                __size_: 52,
            },
        );
        let range_1 = qfms_vector_f32();
        for x in rt::values(range_1.begin(), range_1.end()) {
            CommonWasmRunner_i32_f32_f32_f32::Call_f32_f32_f32(
                r as *mut CommonWasmRunner_i32_f32_f32_f32,
                x.a,
                x.b,
                x.c,
            );
            let expected: f32 =
                if ExpectFused(test_execution_tier::kTurbofan) { x.fused_result } else { x.unfused_result };
            for i in 0..4i32 {
                let actual0 = TestingModuleBuilder::ReadMemory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                );
                let actual1 = TestingModuleBuilder::ReadMemory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(4).offset(i as isize),
                );
                // exact
                CheckFloatResult(x.a, x.b, expected, actual0, true);
                // exact
                CheckFloatResult(x.a, x.b, expected, actual1, true);
            }
        }
    }
}

pub static RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da4a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasm_F32x8Qfms_turbofan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_da4a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test>::internal_new_58a37(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasm_F32x8Qfms_turbofan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        rt::local!(scope_wasm_revectorize3, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            scope_wasm_revectorize3,
            &raw mut (*v8_flags.p()).wasm_revectorize,
            true,
        );
        let _scope_wasm_revectorize3 = rt::guard(scope_wasm_revectorize3);
        rt::local!(r, WasmRunner_i32_f64_f64_f64);
        WasmRunner_i32_f64_f64_f64::wasm_ctor_TestExecutionTier_91_5a165(r, test_execution_tier::kTurbofan);
        let _r = rt::guard(r);
        let memory = TestingModuleBuilder::AddMemoryElems::<f64>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            4,
            address_type::kI32,
        );
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param3,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Qfma) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Qfma) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param3,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Qfma) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Qfma) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    16u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 52] as *const u8,
                __size_: 52,
            },
        );
        let range_1 = qfma_vector_f64();
        for x in rt::values(range_1.begin(), range_1.end()) {
            CommonWasmRunner_i32_f64_f64_f64::Call_f64_f64_f64(
                r as *mut CommonWasmRunner_i32_f64_f64_f64,
                x.a,
                x.b,
                x.c,
            );
            let expected: f64 =
                if ExpectFused(test_execution_tier::kTurbofan) { x.fused_result } else { x.unfused_result };
            for i in 0..2i32 {
                let actual0 = TestingModuleBuilder::ReadMemory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                );
                let actual1 = TestingModuleBuilder::ReadMemory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(2).offset(i as isize),
                );
                // exact
                CheckFloatResult(x.a as f32, x.b as f32, expected as f32, actual0 as f32, true);
                // exact
                CheckFloatResult(x.a as f32, x.b as f32, expected as f32, actual1 as f32, true);
            }
        }
    }
}

pub static RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_663c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasm_F64x4Qfma_turbofan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                593,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                593,
            ),
            unique_ptr_663c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test>::internal_new_4d420(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasm_F64x4Qfma_turbofan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        rt::local!(scope_wasm_revectorize4, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            scope_wasm_revectorize4,
            &raw mut (*v8_flags.p()).wasm_revectorize,
            true,
        );
        let _scope_wasm_revectorize4 = rt::guard(scope_wasm_revectorize4);
        rt::local!(r, WasmRunner_i32_f64_f64_f64);
        WasmRunner_i32_f64_f64_f64::wasm_ctor_TestExecutionTier_91_5a165(r, test_execution_tier::kTurbofan);
        let _r = rt::guard(r);
        let memory = TestingModuleBuilder::AddMemoryElems::<f64>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            4,
            address_type::kI32,
        );
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param3,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Qfms) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Qfms) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param3,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Qfms) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprF64x2Qfms) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    16u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 52] as *const u8,
                __size_: 52,
            },
        );
        let range_1 = qfms_vector_f64();
        for x in rt::values(range_1.begin(), range_1.end()) {
            CommonWasmRunner_i32_f64_f64_f64::Call_f64_f64_f64(
                r as *mut CommonWasmRunner_i32_f64_f64_f64,
                x.a,
                x.b,
                x.c,
            );
            let expected: f64 =
                if ExpectFused(test_execution_tier::kTurbofan) { x.fused_result } else { x.unfused_result };
            for i in 0..2i32 {
                let actual0 = TestingModuleBuilder::ReadMemory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                );
                let actual1 = TestingModuleBuilder::ReadMemory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(2).offset(i as isize),
                );
                // exact
                CheckFloatResult(x.a as f32, x.b as f32, expected as f32, actual0 as f32, true);
                // exact
                CheckFloatResult(x.a as f32, x.b as f32, expected as f32, actual1 as f32, true);
            }
        }
    }
}

pub static RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f841_8f841);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasm_F64x4Qfms_turbofan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                630,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                630,
            ),
            __Cr_unique_ptr_f841_8f841::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test>::internal_new_1f34d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasm_F64x4Qfms_turbofan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RelaxedLaneSelectRevecTest_u8_16(
    l1: *const u8,
    l2: *const u8,
    r1: *const u8,
    r2: *const u8,
    s1: *const u8,
    s2: *const u8,
    expected: *const u8,
    laneselect: WasmOpcode,
) {
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(scope_wasm_revectorize5, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize5,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize5 = rt::guard(scope_wasm_revectorize5);
    let vector_gap = (16 / size_of::<u8>()) as i32;
    rt::local!(r, WasmRunner_i32_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_be9b7(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8i32.wrapping_mul(vector_gap) as u32,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let param4: u8 = 3;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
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
                kExprLocalGet as u8,
                param3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                kExprLocalGet as u8,
                param3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                offset,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                param4,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalGet as u8,
                param4,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                offset,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 72] as *const u8,
            __size_: 72,
        },
    );
    for i in 0..(16 / size_of::<u8>()) as i32 {
        TestingModuleBuilder::WriteMemory::<u8>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(0i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *l1.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u8>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(1i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *l2.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u8>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(2i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r1.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u8>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(3i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r2.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u8>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(4i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s1.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u8>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(5i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s2.offset(i as isize),
        );
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        CommonWasmRunner_i32_i32_i32_i32_i32::Call_i32(r as *mut CommonWasmRunner_i32_i32_i32_i32_i32, 0, 32, 64, 96),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call(0, 32, 64, 96)");
    for i in 0..2i32 * 16 {
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            *expected.offset(i as isize),
            *memory.offset(6i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
        );
        rt::check!(_cmp, V8_Fatal, c"expected[i] == memory[6 * vector_gap + i]");
    }
}

pub unsafe fn RelaxedLaneSelectRevecTest_u32_4(
    l1: *const u32,
    l2: *const u32,
    r1: *const u32,
    r2: *const u32,
    s1: *const u32,
    s2: *const u32,
    expected: *const u32,
    laneselect: WasmOpcode,
) {
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(scope_wasm_revectorize5, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize5,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize5 = rt::guard(scope_wasm_revectorize5);
    let vector_gap = (16 / size_of::<u32>()) as i32;
    rt::local!(r, WasmRunner_i32_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_be9b7(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8i32.wrapping_mul(vector_gap) as u32,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let param4: u8 = 3;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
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
                kExprLocalGet as u8,
                param3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                kExprLocalGet as u8,
                param3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                offset,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                param4,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalGet as u8,
                param4,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                offset,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 72] as *const u8,
            __size_: 72,
        },
    );
    for i in 0..(16 / size_of::<u32>()) as i32 {
        TestingModuleBuilder::WriteMemory::<u32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(0i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *l1.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(1i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *l2.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(2i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r1.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(3i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r2.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(4i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s1.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(5i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s2.offset(i as isize),
        );
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        CommonWasmRunner_i32_i32_i32_i32_i32::Call_i32(r as *mut CommonWasmRunner_i32_i32_i32_i32_i32, 0, 32, 64, 96),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call(0, 32, 64, 96)");
    for i in 0..2i32 * 4 {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *expected.offset(i as isize),
            *memory.offset(6i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
        );
        rt::check!(_cmp, V8_Fatal, c"expected[i] == memory[6 * vector_gap + i]");
    }
}

pub unsafe fn RelaxedLaneSelectRevecTest_usize_2(
    l1: *const usize,
    l2: *const usize,
    r1: *const usize,
    r2: *const usize,
    s1: *const usize,
    s2: *const usize,
    expected: *const usize,
    laneselect: WasmOpcode,
) {
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(scope_wasm_revectorize5, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize5,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize5 = rt::guard(scope_wasm_revectorize5);
    let vector_gap = (16 / size_of::<usize>()) as i32;
    rt::local!(r, WasmRunner_i32_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_be9b7(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8i32.wrapping_mul(vector_gap) as u32,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let param4: u8 = 3;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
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
                kExprLocalGet as u8,
                param3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                kExprLocalGet as u8,
                param3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                offset,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                param4,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalGet as u8,
                param4,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                offset,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 72] as *const u8,
            __size_: 72,
        },
    );
    for i in 0..(16 / size_of::<usize>()) as i32 {
        TestingModuleBuilder::WriteMemory::<usize>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(0i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *l1.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<usize>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(1i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *l2.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<usize>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(2i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r1.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<usize>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(3i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r2.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<usize>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(4i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s1.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<usize>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(5i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s2.offset(i as isize),
        );
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        CommonWasmRunner_i32_i32_i32_i32_i32::Call_i32(r as *mut CommonWasmRunner_i32_i32_i32_i32_i32, 0, 32, 64, 96),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call(0, 32, 64, 96)");
    for i in 0..2i32 * 2 {
        let _cmp = CmpEQImpl_usize_usize(
            *expected.offset(i as isize),
            *memory.offset(6i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
        );
        rt::check!(_cmp, V8_Fatal, c"expected[i] == memory[6 * vector_gap + i]");
    }
}

pub unsafe fn RelaxedLaneSelectRevecTest_u16_8(
    l1: *const u16,
    l2: *const u16,
    r1: *const u16,
    r2: *const u16,
    s1: *const u16,
    s2: *const u16,
    expected: *const u16,
    laneselect: WasmOpcode,
) {
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(scope_wasm_revectorize5, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize5,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize5 = rt::guard(scope_wasm_revectorize5);
    let vector_gap = (16 / size_of::<u16>()) as i32;
    rt::local!(r, WasmRunner_i32_i32_i32_i32_i32);
    WasmRunner_i32_i32_i32_i32_i32::wasm_ctor_TestExecutionTier_91_be9b7(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8i32.wrapping_mul(vector_gap) as u32,
        address_type::kI32,
    );
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let param4: u8 = 3;
    let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let temp2 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let offset: u8 = 16;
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
                kExprLocalGet as u8,
                param3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                kExprLocalGet as u8,
                param3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                offset,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                temp2,
                kExprLocalGet as u8,
                param4,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalGet as u8,
                param4,
                kExprLocalGet as u8,
                temp2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                offset,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 72] as *const u8,
            __size_: 72,
        },
    );
    for i in 0..(16 / size_of::<u16>()) as i32 {
        TestingModuleBuilder::WriteMemory::<u16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(0i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *l1.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(1i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *l2.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(2i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r1.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(3i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r2.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(4i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s1.offset(i as isize),
        );
        TestingModuleBuilder::WriteMemory::<u16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.offset(5i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s2.offset(i as isize),
        );
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        CommonWasmRunner_i32_i32_i32_i32_i32::Call_i32(r as *mut CommonWasmRunner_i32_i32_i32_i32_i32, 0, 32, 64, 96),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call(0, 32, 64, 96)");
    for i in 0..2i32 * 8 {
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            *expected.offset(i as isize),
            *memory.offset(6i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
        );
        rt::check!(_cmp, V8_Fatal, c"expected[i] == memory[6 * vector_gap + i]");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut l1: [usize; 2] = [0, 1];
        let mut l2: [usize; 2] = [2, 3];
        let mut r1: [usize; 2] = [4, 5];
        let mut r2: [usize; 2] = [6, 7];
        let mut s1: [usize; 2] = [0, 0xFFFF_FFFF_FFFF_FFFF];
        let mut s2: [usize; 2] = [0xFFFF_FFFF_FFFF_FFFF, 0];
        RelaxedLaneSelectRevecTest_usize_2(
            &raw mut l1 as *const usize,
            &raw mut l2 as *const usize,
            &raw mut r1 as *const usize,
            &raw mut r2 as *const usize,
            &raw mut s1 as *const usize,
            &raw mut s2 as *const usize,
            RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test_TestBody_expected.p() as *const usize,
            kExprI64x2RelaxedLaneSelect,
        );
    }
}

pub static RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_df08);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasm_I64x4RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                720,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                720,
            ),
            unique_ptr_df08::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test,
                >::internal_new_4df99());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub static RunWasmRelaxedSimdTest_RunWasm_I64x4RelaxedLaneSelect_Test_TestBody_expected: rt::Const<[usize; 4]> =
    rt::Const::new([4, 1, 2, 7]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut l1: [u32; 4] = [0, 1, 2, 3];
        let mut l2: [u32; 4] = [8, 9, 10, 11];
        let mut r1: [u32; 4] = [4, 5, 6, 7];
        let mut r2: [u32; 4] = [12, 13, 14, 15];
        let mut s1: [u32; 4] = [0, 0xFFFF_FFFF, 0, 0xFFFF_FFFF];
        let mut s2: [u32; 4] = [0, 0xFFFF_FFFF, 0, 0xFFFF_FFFF];
        RelaxedLaneSelectRevecTest_u32_4(
            &raw mut l1 as *const u32,
            &raw mut l2 as *const u32,
            &raw mut r1 as *const u32,
            &raw mut r2 as *const u32,
            &raw mut s1 as *const u32,
            &raw mut s2 as *const u32,
            RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test_TestBody_expected.p() as *const u32,
            kExprI32x4RelaxedLaneSelect,
        );
    }
}

pub static RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_abff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasm_I32x8RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                733,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                733,
            ),
            unique_ptr_abff::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test,
                >::internal_new_81e41());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub static RunWasmRelaxedSimdTest_RunWasm_I32x8RelaxedLaneSelect_Test_TestBody_expected: rt::Const<[u32; 8]> =
    rt::Const::new([4, 1, 6, 3, 12, 9, 14, 11]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut l1: [u16; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
        let mut r1: [u16; 8] = [8, 9, 10, 11, 12, 13, 14, 15];
        let mut l2: [u16; 8] = [16, 17, 18, 19, 20, 21, 22, 23];
        let mut r2: [u16; 8] = [24, 25, 26, 27, 28, 29, 30, 31];
        let mut s1: [u16; 8] = [0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF];
        let mut s2: [u16; 8] = [0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0];
        RelaxedLaneSelectRevecTest_u16_8(
            &raw mut l1 as *const u16,
            &raw mut l2 as *const u16,
            &raw mut r1 as *const u16,
            &raw mut r2 as *const u16,
            &raw mut s1 as *const u16,
            &raw mut s2 as *const u16,
            RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test_TestBody_expected.p() as *const u16,
            kExprI16x8RelaxedLaneSelect,
        );
    }
}

pub static RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f945);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasm_I16x16RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                746,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                746,
            ),
            unique_ptr_f945::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test,
                >::internal_new_8ee3a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub static RunWasmRelaxedSimdTest_RunWasm_I16x16RelaxedLaneSelect_Test_TestBody_expected: rt::Const<[u16; 16]> =
    rt::Const::new([8, 1, 10, 3, 12, 5, 14, 7, 16, 25, 18, 27, 20, 29, 22, 31]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut l1: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let mut r1: [u8; 16] = [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31];
        let mut l2: [u8; 16] = [32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47];
        let mut r2: [u8; 16] = [48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63];
        let mut s1: [u8; 16] = [0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF];
        let mut s2: [u8; 16] = [0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0, 0xFF, 0];
        RelaxedLaneSelectRevecTest_u8_16(
            &raw mut l1 as *const u8,
            &raw mut l2 as *const u8,
            &raw mut r1 as *const u8,
            &raw mut r2 as *const u8,
            &raw mut s1 as *const u8,
            &raw mut s2 as *const u8,
            RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test_TestBody_expected.p() as *const u8,
            kExprI8x16RelaxedLaneSelect,
        );
    }
}

pub static RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4f17);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasm_I8x32RelaxedLaneSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                760,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                760,
            ),
            unique_ptr_4f17::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test,
                >::internal_new_1cc86());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub static RunWasmRelaxedSimdTest_RunWasm_I8x32RelaxedLaneSelect_Test_TestBody_expected: rt::Const<[u8; 32]> =
    rt::Const::new([
        16, 1, 18, 3, 20, 5, 22, 7, 24, 9, 26, 11, 28, 13, 30, 15, 32, 49, 34, 51, 36, 53, 38, 55, 40, 57, 42, 59, 44,
        61, 46, 63,
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        rt::local!(scope_wasm_revectorize6, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            scope_wasm_revectorize6,
            &raw mut (*v8_flags.p()).wasm_revectorize,
            true,
        );
        let _scope_wasm_revectorize6 = rt::guard(scope_wasm_revectorize6);
        rt::local!(r, WasmRunner_i32_i8_i8_i32);
        WasmRunner_i32_i8_i8_i32::wasm_ctor_TestExecutionTier_91_2aaa5(r, test_execution_tier::kTurbofan);
        let _r = rt::guard(r);
        let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            8,
            address_type::kI32,
        );
        let param1: u8 = 0;
        let param2: u8 = 1;
        let param3: u8 = 2;
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param3,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4DotI8x16I7x16AddS) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4DotI8x16I7x16AddS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param3,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4DotI8x16I7x16AddS) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4DotI8x16I7x16AddS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    16u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 52] as *const u8,
                __size_: 52,
            },
        );
        let range_1 = ValueHelper::GetVector_i8();
        for x in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::GetVector_i8();
            for y in rt::values(range_2.begin(), range_2.end()) {
                let range_3 = ValueHelper::GetVector_i32();
                for z in rt::values(range_3.begin(), range_3.end()) {
                    let expected =
                        AddWithWraparound_i32(MulWithWraparound_i32((x as i32).wrapping_mul((y & 0x7F) as i32), 4), z);
                    CommonWasmRunner_i32_i8_i8_i32::Call(r as *mut CommonWasmRunner_i32_i8_i8_i32, x, y & 0x7F, z);
                    for i in 0..4i32 {
                        let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, *memory.offset(i as isize));
                        rt::check!(_cmp, V8_Fatal, c"expected == memory[i]");
                        let _cmp =
                            base_CmpEQImpl_T_T_424_52daf(expected, *memory.offset(4i32.wrapping_add(i) as isize));
                        rt::check!(_cmp, V8_Fatal, c"expected == memory[4 + i]");
                    }
                }
            }
        }
    }
}

pub static RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a6a0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasm_I32x8DotI8x32I7x32AddS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                781,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                781,
            ),
            unique_ptr_a6a0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test,
                >::internal_new_61da2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasm_I32x8DotI8x32I7x32AddS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        rt::local!(scope_wasm_revectorize7, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            scope_wasm_revectorize7,
            &raw mut (*v8_flags.p()).wasm_revectorize,
            true,
        );
        let _scope_wasm_revectorize7 = rt::guard(scope_wasm_revectorize7);
        rt::local!(r, WasmRunner_i32_i8_i8);
        WasmRunner_i32_i8_i8::wasm_ctor_TestExecutionTier_91_762a6(r, test_execution_tier::kTurbofan);
        let _r = rt::guard(r);
        let memory = TestingModuleBuilder::AddMemoryElems::<i16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            16,
            address_type::kI32,
        );
        let param1: u8 = 0;
        let param2: u8 = 1;
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param1,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI16x8DotI8x16I7x16S) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI16x8DotI8x16I7x16S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    param2,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI16x8DotI8x16I7x16S) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI16x8DotI8x16I7x16S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    16u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 42] as *const u8,
                __size_: 42,
            },
        );
        let range_1 = ValueHelper::GetVector_i8();
        for x in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::GetVector_i8();
            for y in rt::values(range_2.begin(), range_2.end()) {
                CommonWasmRunner_i32_i8_i8::Call(r as *mut CommonWasmRunner_i32_i8_i8, x, y & 0x7F);
                // * 2 because we of (x*y) + (x*y) = 2*x*y
                let expected = MulWithWraparound_i32((x as i32).wrapping_mul((y & 0x7F) as i32), 2) as i16;
                let _cmp = CmpEQImpl_i16_i16(expected, *memory.add(0));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[0]");
                let _cmp = CmpEQImpl_i16_i16(expected, *memory.add(8));
                rt::check!(_cmp, V8_Fatal, c"expected == memory[8]");
            }
        }
    }
}

pub static RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_86ab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasm_I16x16DotI8x32I7x32S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                817,
            ),
            unique_ptr_86ab::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test>>(
                    TestFactoryImpl::<RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test>::internal_new_21d52(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasm_I16x16DotI8x32I7x32S_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunF32x8BinOpRevecTest(kExprF32x4RelaxedMin, Some(Minimum_f32)); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e816);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F32x8RelaxedMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                847,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                847,
            ),
            unique_ptr_e816::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test,
                >::internal_new_122ba());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunF32x8BinOpRevecTest(kExprF32x4RelaxedMax, Some(Maximum_f32)); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b7d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F32x8RelaxedMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                851,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                851,
            ),
            unique_ptr_6b7d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test,
                >::internal_new_109eb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F32x8RelaxedMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunF64x4BinOpRevecTest(kExprF64x2RelaxedMin, Some(Minimum_f64)); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_11a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F64x4RelaxedMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                855,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                855,
            ),
            unique_ptr_11a2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test,
                >::internal_new_ba3c0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunF64x4BinOpRevecTest(kExprF64x2RelaxedMax, Some(Maximum_f64)); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6ed2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F64x4RelaxedMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                859,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                859,
            ),
            unique_ptr_6ed2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test,
                >::internal_new_633d1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_F64x4RelaxedMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn I32x8RelaxedTruncF32x8RevecTest_i32(trunc_op: WasmOpcode) {
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(scope_wasm_revectorize8, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize8,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize8 = rt::guard(scope_wasm_revectorize8);
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f32>);
    wasm_WasmRunner_97b6d::<i32, f32>::wasm_ctor_TestExecutionTier_91_e7d5e(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8,
        address_type::kI32,
    );
    let param1: u8 = 0;
    rt::local!(ts_scope, TSSimd256VerifyScope);
    {
        rt::temp!(t_1, __Cr_function_8eaa9<*const Graph>);
        TSSimd256VerifyScope::ctor(
            ts_scope,
            WasmRunnerBase::zone(r as *mut WasmRunnerBase),
            {
                <__Cr_function_8eaa9<*const Graph>>::__Cr_ctor_fn_void_fn_647_99f9e(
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
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                16u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 32] as *const u8,
            __size_: 32,
        },
    );
    let range_1 = ValueHelper::GetVector_f32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if ShouldSkipTestingConstant_i32_f32(x) {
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
        let expected = checked_cast_i32_CheckOnFailure_f32(x);
        for i in 0..8i32 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, *memory.offset(i as isize));
            rt::check!(_cmp, V8_Fatal, c"expected == memory[i]");
        }
    }
}

pub unsafe fn I32x8RelaxedTruncF32x8RevecTest_u32(trunc_op: WasmOpcode) {
    if !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    rt::local!(scope_wasm_revectorize8, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_wasm_revectorize8,
        &raw mut (*v8_flags.p()).wasm_revectorize,
        true,
    );
    let _scope_wasm_revectorize8 = rt::guard(scope_wasm_revectorize8);
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f32>);
    wasm_WasmRunner_97b6d::<i32, f32>::wasm_ctor_TestExecutionTier_91_e7d5e(r, test_execution_tier::kTurbofan);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8,
        address_type::kI32,
    );
    let param1: u8 = 0;
    rt::local!(ts_scope, TSSimd256VerifyScope);
    {
        rt::temp!(t_1, __Cr_function_8eaa9<*const Graph>);
        TSSimd256VerifyScope::ctor(
            ts_scope,
            WasmRunnerBase::zone(r as *mut WasmRunnerBase),
            {
                <__Cr_function_8eaa9<*const Graph>>::__Cr_ctor_fn_void_fn_647_99f9e(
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
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                16u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 32] as *const u8,
            __size_: 32,
        },
    );
    let range_1 = ValueHelper::GetVector_f32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if ShouldSkipTestingConstant_u32_f32(x) {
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
        let expected = checked_cast_u32_CheckOnFailure_f32(x);
        for i in 0..8i32 {
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, *memory.offset(i as isize));
            rt::check!(_cmp, V8_Fatal, c"expected == memory[i]");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { I32x8RelaxedTruncF32x8RevecTest_u32(kExprI32x4RelaxedTruncF32x4U); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_37eb_d37eb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32x8RelaxedTruncF32x8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                896,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                896,
            ),
            __Cr_unique_ptr_37eb_d37eb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test,
                >::internal_new_1b74a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test),
    pub delete: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test),
    pub SetUp: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test),
    pub TearDown: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test),
    pub TestBody: unsafe fn(*mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test),
    pub Setup: unsafe fn(
        *mut RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test_vtable {
        destroy: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test::dtor,
        delete: |p0| unsafe {
            RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { I32x8RelaxedTruncF32x8RevecTest_i32(kExprI32x4RelaxedTruncF32x4S); }
}

pub static RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test_test_info_() {
    *RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9138);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmRelaxedSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32x8RelaxedTruncF32x8S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                900,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc".as_ptr(),
                900,
            ),
            unique_ptr_9138::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test>,
                >(TestFactoryImpl::<
                    RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test,
                >::internal_new_39ea2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmRelaxedSimdTest_RunWasmTurbofan_I32x8RelaxedTruncF32x8S_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
