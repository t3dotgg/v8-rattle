// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-f16-unittest.cc

use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::math::{abs, fma, isnan, sqrt};
use crate::lib::memory::{
    UniquePtrRunWasmF16TestF16x8FmaReferenceTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16LoadTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16StoreTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8AbsTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8AddRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8AddTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8CeilRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8CeilTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8DivRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8DivTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8EqTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8FloorRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8FloorTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8GeTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8GtTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8LeTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8LtTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MaxRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MaxTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MinRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MinTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MulRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MulTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8NeTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8NearestIntTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8NegTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8PmaxTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8PminRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8PminTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8QfmaTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8QfmsTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SplatTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SqrtTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SubRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SubTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF16x8TruncRawTest, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8TruncTest,
    UniquePtrRunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test,
    UniquePtrRunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test, UniquePtrRunWasmF16TestRunWasmTurbofanF16LoadTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16StoreTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8AbsTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8AddRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8AddTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8CeilRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8CeilTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8DivRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8DivTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8EqTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8FloorRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8FloorTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8GeTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8GtTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8LeTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8LtTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MaxRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MaxTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MinRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MinTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MulRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MulTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8NeTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8NearestIntTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8NegTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8PmaxTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8PminRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8PminTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8QfmaTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8QfmsTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SplatTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SqrtTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SubRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SubTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF16x8TruncRawTest, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8TruncTest,
    UniquePtrRunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test,
    UniquePtrRunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl, cmp_eq_impl_14, cmp_eq_impl_i32_3, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::overflowing_math::divide_f32;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{ConstVector, array_vector};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::x64::assembler_x64::use_avx10_1;
use crate::src::common::globals::{MAX_INT16, MAX_UINT16, MIN_INT16};
use crate::src::common::simd128::Simd128;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::numbers::conversions::double_to_float16;
use crate::src::utils::utils::{js_max_f32, js_min_f32};
use crate::src::wasm::value_type::{WASM_F32, WASM_S128};
use crate::src::wasm::wasm_module::{AddressType, WasmGlobal};
use crate::src::wasm::wasm_opcodes::{
    EXPR_F16X8_ABS, EXPR_F16X8_ADD, EXPR_F16X8_CEIL, EXPR_F16X8_DEMOTE_F32X4_ZERO, EXPR_F16X8_DEMOTE_F64X2_ZERO,
    EXPR_F16X8_DIV, EXPR_F16X8_EQ, EXPR_F16X8_EXTRACT_LANE, EXPR_F16X8_FLOOR, EXPR_F16X8_GE, EXPR_F16X8_GT,
    EXPR_F16X8_LE, EXPR_F16X8_LT, EXPR_F16X8_MAX, EXPR_F16X8_MIN, EXPR_F16X8_MUL, EXPR_F16X8_NE,
    EXPR_F16X8_NEAREST_INT, EXPR_F16X8_NEG, EXPR_F16X8_PMAX, EXPR_F16X8_PMIN, EXPR_F16X8_QFMA, EXPR_F16X8_QFMS,
    EXPR_F16X8_REPLACE_LANE, EXPR_F16X8_SPLAT, EXPR_F16X8_SQRT, EXPR_F16X8_SUB, EXPR_F16X8_S_CONVERT_I16X8,
    EXPR_F16X8_TRUNC, EXPR_F16X8_U_CONVERT_I16X8, EXPR_F32X4_PROMOTE_LOW_F16X8, EXPR_F32X4_SPLAT, EXPR_F32_CONST,
    EXPR_F32_LOAD_MEM_F16, EXPR_F32_STORE_MEM_F16, EXPR_F64X2_SPLAT, EXPR_GLOBAL_GET, EXPR_GLOBAL_SET,
    EXPR_I16X8_SPLAT, EXPR_I16X8_S_CONVERT_F16X8, EXPR_I16X8_U_CONVERT_F16X8, EXPR_I32X4_SPLAT, EXPR_I32_CONST,
    EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_S128_LOAD_MEM, EXPR_S128_STORE_MEM, NUMERIC_PREFIX, SIMD_PREFIX, WasmOpcode,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f32;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::common::wasm::wasm_macro_gen::{extract_prefixed_opcode_bytes, lane_3};
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunnerF32F32I32, CommonWasmRunner_3, TestExecutionTier, TestingModuleBuilder,
    WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::src::base::bits::unsigned_i16;
use crate::test_::unittests::copies::src::base::logging::{cmp_eq_impl_i16, cmp_eq_impl_i32_f32};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_simd_utils;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner, WasmRunnerF32F32I32, WasmRunner_2};
use crate::test_::unittests::wasm::wasm_simd_utils::{
    check_float16_lane_result, check_float16_lane_result_f32, check_float_result, is_canonical, maximum_f32,
    minimum_f32, platform_can_represent, run_f16x8_bin_op_test, run_f16x8_compare_op_test, run_f16x8_un_op_test,
};
use crate::third_party::fp16::src::include::fp16::fp16::{fp16_ieee_from_fp32_value, fp16_ieee_to_fp32_value};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16LoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16LoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16_load(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16LoadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                24,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16LoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16LoadTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16LoadTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16LoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16LoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16_load(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16_load_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16LoadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                24,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16LoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16LoadTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16LoadTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16_load(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunner_2::<f32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        4,
        AddressType::I32,
    );
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                4 & (1u8 << 7).wrapping_sub(1),
                NUMERIC_PREFIX as u8,
                EXPR_F32_LOAD_MEM_F16 as u8,
                0,
                0,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    TestingModuleBuilder::write_memory::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(2),
        fp16_ieee_from_fp32_value(2.75f64 as f32),
    );
    let _cmp = cmp_eq_impl_f32(2.75, CommonWasmRunner_3::<f32>::call(r as *mut CommonWasmRunner_3<f32>));
    rt::check!(_cmp, v8_fatal, c"2.75f == r.Call()");
}

impl RunWasmF16TestRunWasmLiftoffF16LoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16_LOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16LoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16_LOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16LoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16LoadTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16LoadTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16LoadTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16LoadTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16LoadTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16LoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16LoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16LoadTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16LoadTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16LoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16LoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16LoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16LoadTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16LoadTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16LoadTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16LoadTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16LoadTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16LoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16LoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16LoadTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16LoadTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16LoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16LoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16StoreTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16StoreTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16_store(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16_store_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16_STORE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16StoreTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16Store".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16StoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16StoreTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16StoreTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16_store_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16StoreTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16StoreTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16_store(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16_store_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16_STORE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16StoreTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16Store".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16StoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16StoreTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16StoreTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16_store_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16_store(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        4,
        AddressType::I32,
    );
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                4 & (1u8 << 7).wrapping_sub(1),
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&(2.75f64 as f32)) as u8,
                (bit_cast::<f32, u32>(&(2.75f64 as f32)) >> 8) as u8,
                (bit_cast::<f32, u32>(&(2.75f64 as f32)) >> 16) as u8,
                (bit_cast::<f32, u32>(&(2.75f64 as f32)) >> 24) as u8,
                NUMERIC_PREFIX as u8,
                EXPR_F32_STORE_MEM_F16 as u8,
                0,
                0,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 13] as *const u8,
            __size: 13,
        },
    );
    CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>);
    let _cmp = cmp_eq_impl(
        TestingModuleBuilder::read_memory::<u16>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(2)),
        fp16_ieee_from_fp32_value(2.75f64 as f32),
    );
    rt::check!(_cmp, v8_fatal, c"r.builder().ReadMemory(&memory[2]) == fp16_ieee_from_fp32_value(2.75)");
}

impl RunWasmF16TestRunWasmLiftoffF16StoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16_STORE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16StoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16_STORE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16StoreTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16StoreTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16StoreTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16StoreTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16StoreTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16StoreTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16StoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16StoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16StoreTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16StoreTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16StoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16StoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16StoreTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16StoreTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16StoreTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16StoreTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16StoreTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16StoreTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16StoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16StoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16StoreTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16StoreTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16StoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16StoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8SplatTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8SplatTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_splat(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SPLAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_splat_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SPLAT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SplatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                42,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SplatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8SplatTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8SplatTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_splat_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8SplatTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8SplatTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_splat(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SPLAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_splat_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SPLAT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SplatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                42,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SplatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8SplatTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8SplatTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_splat_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_splat(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunner::<i32, f32>::construct(execution_tier));
    // Set up a global to hold output vector.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    let param1: u8 = 0;
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                param1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 9] as *const u8,
            __size: 9,
        },
    );
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunner::<i32, f32>::call(r as *mut CommonWasmRunner<i32, f32>, x);
        let expected = fp16_ieee_from_fp32_value(x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..8i32 {
            let actual_lane = *array::<i16, 8>::index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            if isnan(x) {
                check!(wasm_simd_utils::isnan(actual_lane), c"isnan(actual_lane)");
            } else {
                let _cmp = cmp_eq_impl(actual_lane, expected);
                rt::check!(_cmp, v8_fatal, c"actual_lane == expected");
            }
        }
    }
}

impl RunWasmF16TestRunWasmLiftoffF16x8SplatTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SPLAT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8SplatTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SPLAT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8SplatTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SplatTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SplatTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SplatTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SplatTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SplatTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SplatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SPLAT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8SplatTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8SplatTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8SplatTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8SplatTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8SplatTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8SplatTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SplatTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SplatTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SplatTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SplatTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SplatTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SplatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SPLAT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8SplatTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8SplatTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8SplatTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8SplatTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8SplatTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_replace_lane(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_REPLACE_LANE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_replace_lane_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_REPLACE_LANE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8ReplaceLane".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                66,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_replace_lane_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_replace_lane(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_REPLACE_LANE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_replace_lane_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_REPLACE_LANE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8ReplaceLane".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                66,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_replace_lane_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_replace_lane(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
    // Set up a global to hold output vector.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build function to replace each lane with its (FP) index.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&3.14159) as u8,
                (bit_cast::<f32, u32>(&3.14159) >> 8) as u8,
                (bit_cast::<f32, u32>(&3.14159) >> 16) as u8,
                (bit_cast::<f32, u32>(&3.14159) >> 24) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&0.0) as u8,
                (bit_cast::<f32, u32>(&0.0) >> 8) as u8,
                (bit_cast::<f32, u32>(&0.0) >> 16) as u8,
                (bit_cast::<f32, u32>(&0.0) >> 24) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&1.0) as u8,
                (bit_cast::<f32, u32>(&1.0) >> 8) as u8,
                (bit_cast::<f32, u32>(&1.0) >> 16) as u8,
                (bit_cast::<f32, u32>(&1.0) >> 24) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                1u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&2.0) as u8,
                (bit_cast::<f32, u32>(&2.0) >> 8) as u8,
                (bit_cast::<f32, u32>(&2.0) >> 16) as u8,
                (bit_cast::<f32, u32>(&2.0) >> 24) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                2u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&3.0) as u8,
                (bit_cast::<f32, u32>(&3.0) >> 8) as u8,
                (bit_cast::<f32, u32>(&3.0) >> 16) as u8,
                (bit_cast::<f32, u32>(&3.0) >> 24) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                3u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&4.0) as u8,
                (bit_cast::<f32, u32>(&4.0) >> 8) as u8,
                (bit_cast::<f32, u32>(&4.0) >> 16) as u8,
                (bit_cast::<f32, u32>(&4.0) >> 24) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                4u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&5.0) as u8,
                (bit_cast::<f32, u32>(&5.0) >> 8) as u8,
                (bit_cast::<f32, u32>(&5.0) >> 16) as u8,
                (bit_cast::<f32, u32>(&5.0) >> 24) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                5u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&6.0) as u8,
                (bit_cast::<f32, u32>(&6.0) >> 8) as u8,
                (bit_cast::<f32, u32>(&6.0) >> 16) as u8,
                (bit_cast::<f32, u32>(&6.0) >> 24) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                6u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&7.0) as u8,
                (bit_cast::<f32, u32>(&7.0) >> 8) as u8,
                (bit_cast::<f32, u32>(&7.0) >> 16) as u8,
                (bit_cast::<f32, u32>(&7.0) >> 24) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_REPLACE_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                7u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 84] as *const u8,
            __size: 84,
        },
    );
    CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>);
    let actual =
        WasmValue::to_s128(&TestingModuleBuilder::read_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
    for i in 0..8i32 {
        let _cmp = cmp_eq_impl_14::<u16, i16>(
            fp16_ieee_from_fp32_value(i as f32),
            lane_3!(&mut Simd128::to_i16x8(&raw const actual), i as usize),
        );
        rt::check!(_cmp, v8_fatal, c"fp16_ieee_from_fp32_value(static_cast<float>(i)) == actual.to_i16x8()[i]");
    }
}

impl RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_REPLACE_LANE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_REPLACE_LANE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_REPLACE_LANE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8ReplaceLaneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_REPLACE_LANE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8ReplaceLaneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_extract_lane(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_EXTRACT_LANE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_extract_lane_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_EXTRACT_LANE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8ExtractLane".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_extract_lane_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_extract_lane(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_EXTRACT_LANE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_extract_lane_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_EXTRACT_LANE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8ExtractLane".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_extract_lane_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_extract_lane(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    rt::local!(globals, [*const WasmGlobal; 8]);
    rt::local!(g_val, array<i16, 8>);
    for i in 0..8i32 {
        lane_3!(g_val, i as usize) = fp16_ieee_from_fp32_value(i as f32) as i16;
        *(globals as *mut *const WasmGlobal).offset(i as isize) = TestingModuleBuilder::add_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_F32.to_value_type(),
        );
    }
    TestingModuleBuilder::write_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g, {
        rt::local!(v = WasmValue::construct_from_simd128(Simd128::with_val_i16(*g_val)));
        *v
    });
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_GLOBAL_GET as u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                EXPR_GLOBAL_SET as u8,
                1u8,
                EXPR_GLOBAL_GET as u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                1u8,
                EXPR_GLOBAL_SET as u8,
                2u8,
                EXPR_GLOBAL_GET as u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                2u8,
                EXPR_GLOBAL_SET as u8,
                3u8,
                EXPR_GLOBAL_GET as u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                3u8,
                EXPR_GLOBAL_SET as u8,
                4u8,
                EXPR_GLOBAL_GET as u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                4u8,
                EXPR_GLOBAL_SET as u8,
                5u8,
                EXPR_GLOBAL_GET as u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                5u8,
                EXPR_GLOBAL_SET as u8,
                6u8,
                EXPR_GLOBAL_GET as u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                6u8,
                EXPR_GLOBAL_SET as u8,
                7u8,
                EXPR_GLOBAL_GET as u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                7u8,
                EXPR_GLOBAL_SET as u8,
                8u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 66] as *const u8,
            __size: 66,
        },
    );
    CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>);
    for i in 0..8i32 {
        let _cmp = cmp_eq_impl_i32_f32(
            WasmValue::to_f32(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                *(globals as *mut *const WasmGlobal).offset(i as isize),
            )),
            i,
        );
        rt::check!(_cmp, v8_fatal, c"r.builder().ReadGlobal(*globals[i]).to_f32() == i");
    }
}

impl RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_EXTRACT_LANE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_EXTRACT_LANE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_EXTRACT_LANE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8ExtractLaneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_EXTRACT_LANE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8ExtractLaneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn abs_f16(a: u16) -> u16 { fp16_ieee_from_fp32_value(abs(fp16_ieee_to_fp32_value(a))) }

pub unsafe fn ceil_f16(a: u16) -> u16 { fp16_ieee_from_fp32_value(rt::math::ceilf(fp16_ieee_to_fp32_value(a))) }

pub unsafe fn floor_f16(a: u16) -> u16 { fp16_ieee_from_fp32_value(rt::math::floorf(fp16_ieee_to_fp32_value(a))) }

pub unsafe fn nearest_int_f16(a: u16) -> u16 {
    fp16_ieee_from_fp32_value(rt::math::nearbyintf(fp16_ieee_to_fp32_value(a)))
}

pub unsafe fn neg_f16(a: u16) -> u16 { fp16_ieee_from_fp32_value(-fp16_ieee_to_fp32_value(a)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8AbsTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8AbsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_abs(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_ABS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_abs_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_ABS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8AbsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8AbsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8AbsTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8AbsTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_abs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8CeilTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8CeilTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_ceil(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_CEIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_ceil_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_CEIL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8CeilTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Ceil".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8CeilTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8CeilTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8CeilTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_ceil_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8FloorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8FloorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_floor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_FLOOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_floor_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_FLOOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8FloorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Floor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8FloorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8FloorTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8FloorTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_floor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_nearest_int(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NEAREST_INT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_nearest_int_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NEAREST_INT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8NearestIntTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8NearestInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8NearestIntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_nearest_int_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8NegTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8NegTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_neg(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NEG_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_neg_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NEG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8NegTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Neg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8NegTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8NegTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8NegTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_neg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8SqrtTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8SqrtTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_sqrt(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SQRT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_sqrt_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SQRT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SqrtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Sqrt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SqrtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8SqrtTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8SqrtTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_sqrt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8TruncTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8TruncTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_trunc(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_TRUNC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_trunc_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_TRUNC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8TruncTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Trunc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8TruncTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8TruncTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8TruncTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_trunc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8AbsTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8AbsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_abs(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_ABS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_abs_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_ABS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8AbsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8AbsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8AbsTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8AbsTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_abs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8CeilTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8CeilTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_ceil(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_CEIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_ceil_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_CEIL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8CeilTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Ceil".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8CeilTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8CeilTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8CeilTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_ceil_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8FloorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8FloorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_floor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_FLOOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_floor_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_FLOOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8FloorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Floor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8FloorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8FloorTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8FloorTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_floor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_nearest_int(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NEAREST_INT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_nearest_int_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NEAREST_INT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8NearestIntTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8NearestInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8NearestIntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_nearest_int_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8NegTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8NegTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_neg(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NEG_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_neg_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NEG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8NegTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Neg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8NegTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8NegTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8NegTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_neg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8SqrtTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8SqrtTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_sqrt(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SQRT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_sqrt_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SQRT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SqrtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Sqrt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SqrtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8SqrtTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8SqrtTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_sqrt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8TruncTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8TruncTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_trunc(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_TRUNC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_trunc_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_TRUNC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8TruncTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Trunc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8TruncTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8TruncTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8TruncTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_trunc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_abs(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_un_op_test(execution_tier, EXPR_F16X8_ABS, Some(abs_f16), true);
}

pub unsafe fn run_wasm_f16x8_ceil(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_un_op_test(execution_tier, EXPR_F16X8_CEIL, Some(ceil_f16), true);
}

pub unsafe fn run_wasm_f16x8_floor(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_un_op_test(execution_tier, EXPR_F16X8_FLOOR, Some(floor_f16), true);
}

pub unsafe fn run_wasm_f16x8_nearest_int(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_un_op_test(execution_tier, EXPR_F16X8_NEAREST_INT, Some(nearest_int_f16), true);
}

pub unsafe fn run_wasm_f16x8_neg(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_un_op_test(execution_tier, EXPR_F16X8_NEG, Some(neg_f16), true);
}

pub unsafe fn run_wasm_f16x8_sqrt(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_un_op_test(execution_tier, EXPR_F16X8_SQRT, Some(sqrt_f16), true);
}

pub unsafe fn run_wasm_f16x8_trunc(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_un_op_test(execution_tier, EXPR_F16X8_TRUNC, Some(trunc_f16), true);
}

pub unsafe fn sqrt_f16(a: u16) -> u16 { fp16_ieee_from_fp32_value(sqrt(fp16_ieee_to_fp32_value(a))) }

pub unsafe fn trunc_f16(a: u16) -> u16 { fp16_ieee_from_fp32_value(rt::math::truncf(fp16_ieee_to_fp32_value(a))) }

impl RunWasmF16TestRunWasmLiftoffF16x8AbsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_ABS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8CeilTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_CEIL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8FloorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_FLOOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NEAREST_INT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8NegTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NEG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8SqrtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SQRT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8TruncTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_TRUNC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8AbsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_ABS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8CeilTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_CEIL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8FloorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_FLOOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NEAREST_INT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8NegTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NEG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8SqrtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SQRT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8TruncTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_TRUNC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8AbsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AbsTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AbsTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AbsTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AbsTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AbsTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AbsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_ABS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8AbsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8AbsTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8AbsTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8AbsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8AbsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8CeilTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8CeilTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8CeilTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8CeilTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8CeilTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8CeilTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8CeilTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_CEIL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8CeilTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8CeilTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8CeilTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8CeilTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8CeilTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8FloorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8FloorTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8FloorTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8FloorTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8FloorTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8FloorTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8FloorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_FLOOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8FloorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8FloorTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8FloorTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8FloorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8FloorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8NearestIntTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NEAREST_INT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8NearestIntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8NearestIntTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8NearestIntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8NegTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NegTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NegTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NegTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NegTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NegTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NegTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NEG_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8NegTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8NegTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8NegTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8NegTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8NegTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8SqrtTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SqrtTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SqrtTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SqrtTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SqrtTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SqrtTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SqrtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SQRT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8SqrtTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8SqrtTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8SqrtTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8SqrtTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8SqrtTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8TruncTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8TruncTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8TruncTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8TruncTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8TruncTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8TruncTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8TruncTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_TRUNC_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8TruncTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8TruncTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8TruncTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8TruncTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8TruncTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8AbsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AbsTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AbsTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AbsTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AbsTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AbsTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AbsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_ABS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8AbsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8AbsTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8AbsTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8AbsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8AbsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8CeilTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8CeilTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8CeilTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8CeilTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8CeilTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8CeilTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8CeilTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_CEIL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8CeilTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8CeilTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8CeilTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8CeilTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8CeilTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8FloorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8FloorTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8FloorTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8FloorTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8FloorTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8FloorTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8FloorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_FLOOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8FloorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8FloorTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8FloorTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8FloorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8FloorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8NearestIntTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NEAREST_INT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8NearestIntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8NearestIntTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8NearestIntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8NegTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NegTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NegTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NegTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NegTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NegTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NegTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NEG_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8NegTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8NegTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8NegTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8NegTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8NegTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8SqrtTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SqrtTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SqrtTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SqrtTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SqrtTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SqrtTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SqrtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SQRT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8SqrtTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8SqrtTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8SqrtTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8SqrtTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8SqrtTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8TruncTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8TruncTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8TruncTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8TruncTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8TruncTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8TruncTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8TruncTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_TRUNC_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8TruncTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8TruncTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8TruncTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8TruncTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8TruncTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_sqrt_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SQRT_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_sqrt_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SQRT_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8SqrtRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                162,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_sqrt_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_sqrt_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SQRT_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_sqrt_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SQRT_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8SqrtRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                162,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_sqrt_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_sqrt_raw(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let lanes: i32 = 8;
    let mut memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (5i32 * 8) as u32,
        AddressType::I32,
    );
    let input = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let root = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                input,
                EXPR_LOCAL_GET as u8,
                input,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SQRT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SQRT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                root,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                root,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                root,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SQRT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SQRT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (48 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SQRT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SQRT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                input,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 81] as *const u8,
            __size: 81,
        },
    );
    let mut square_root = RunWasmF16x8SqrtRawClosure { _empty: 0 };
    let mut check_lane = RunWasmF16x8SqrtRawClosure_2 { _empty: 0 };
    let check = RunWasmF16x8SqrtRawClosure_3 {
        runner,
        memory: &raw mut memory,
        square_root: &raw mut square_root,
        check_lane: &raw mut check_lane,
    };
    for lane in 0..lanes {
        let test = (ROUNDING_CASES.p() as *const RunWasmF16x8SqrtRawStruct).offset(lane as isize);
        let _cmp =
            cmp_eq_impl((*test).expected, RunWasmF16x8SqrtRawClosure::call(&raw const square_root, (*test).input));
        rt::check!(_cmp, v8_fatal, c"test.expected == square_root(test.input)");
        TestingModuleBuilder::write_memory::<u16>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            memory.offset(lane as isize),
            (*test).input,
        );
    }
    RunWasmF16x8SqrtRawClosure_3::call(&raw const check);
    for lane in 0..lanes {
        let _cmp = cmp_eq_impl(
            (*(ROUNDING_CASES.p() as *const RunWasmF16x8SqrtRawStruct).offset(lane as isize)).expected,
            TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset((lanes + lane) as isize),
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"rounding_cases[lane].expected == runner.builder().ReadMemory(&memory[kLanes + lane])"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8SqrtRawClosure {
    pub _empty: u8,
}

impl RunWasmF16x8SqrtRawClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, bits: u16) -> u16 {
        let value = fp16_ieee_to_fp32_value(bits) as f64;
        double_to_float16(rt::math::sqrt(value))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8SqrtRawClosure_2 {
    pub _empty: u8,
}

impl RunWasmF16x8SqrtRawClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, input_bits: u16, expected: u16, actual: u16) {
        if !wasm_simd_utils::isnan(expected) {
            let _cmp = cmp_eq_impl(expected, actual);
            rt::check!(_cmp, v8_fatal, c"expected == actual");
            return;
        }
        check_eq!(0x7e00, (actual & 0x7e00) as i32, c"0x7e00 == actual & 0x7e00");
        if !wasm_simd_utils::isnan(input_bits) || is_canonical(input_bits) {
            check!(is_canonical(actual), c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8SqrtRawClosure_3 {
    pub runner: *mut WasmRunner_2<i32>,
    pub memory: *mut *mut u16,
    pub square_root: *mut RunWasmF16x8SqrtRawClosure,
    pub check_lane: *mut RunWasmF16x8SqrtRawClosure_2,
}

impl RunWasmF16x8SqrtRawClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        check_eq!(
            1,
            CommonWasmRunner_3::<i32>::call((*this).runner as *mut CommonWasmRunner_3<i32>),
            c"1 == runner.Call()"
        );
        for lane in 0..8i32 {
            let input_bits = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset(lane as isize),
            );
            let expected_root = RunWasmF16x8SqrtRawClosure::call((*this).square_root, input_bits);
            let actual_root = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset((8 + lane) as isize),
            );
            RunWasmF16x8SqrtRawClosure_2::call((*this).check_lane, input_bits, expected_root, actual_root);
            RunWasmF16x8SqrtRawClosure_2::call(
                (*this).check_lane,
                actual_root,
                RunWasmF16x8SqrtRawClosure::call((*this).square_root, expected_root),
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((2 * 8 + lane) as isize),
                ),
            );
            RunWasmF16x8SqrtRawClosure_2::call(
                (*this).check_lane,
                input_bits,
                expected_root,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((3 * 8 + lane) as isize),
                ),
            );
            let _cmp = cmp_eq_impl(
                input_bits,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((4 * 8 + lane) as isize),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"input_bits == runner.builder().ReadMemory(&memory[4 * kLanes + lane])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8SqrtRawStruct {
    pub input: u16,
    pub expected: u16,
}

pub static ROUNDING_CASES: rt::Const<[RunWasmF16x8SqrtRawStruct; 8]> = rt::Const::new([
    RunWasmF16x8SqrtRawStruct { input: 0, expected: 0 },
    RunWasmF16x8SqrtRawStruct { input: 0x8000, expected: 0x8000 },
    RunWasmF16x8SqrtRawStruct { input: 1, expected: 0x0c00 },
    RunWasmF16x8SqrtRawStruct { input: 0x03ff, expected: 0x1fff },
    RunWasmF16x8SqrtRawStruct { input: 0x0401, expected: 0x2000 },
    RunWasmF16x8SqrtRawStruct { input: 0x4000, expected: 0x3da8 },
    RunWasmF16x8SqrtRawStruct { input: 0x7bff, expected: 0x5bff },
    RunWasmF16x8SqrtRawStruct { input: 0x7c00, expected: 0x7c00 },
]);

impl RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SQRT_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SQRT_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SQRT_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8SqrtRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SQRT_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8SqrtRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_f16x8_round_raw(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    round: Option<unsafe fn(u16) -> u16>,
) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let lanes: i32 = 8;
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (5i32 * 8) as u32,
        AddressType::I32,
    );
    let input = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let rounded = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                input,
                EXPR_LOCAL_GET as u8,
                input,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                rounded,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rounded,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rounded,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (48 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                input,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 81] as *const u8,
            __size: 81,
        },
    );
    let check_lane = RunF16x8RoundRawClosure { _empty: 0 };
    let mut offset: usize = 0;
    while offset < rt::len(RUN_F16X8_ROUND_RAW_INPUTS.p()) {
        for lane in 0..lanes {
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                *(RUN_F16X8_ROUND_RAW_INPUTS.p() as *const u16).add(offset + lane as usize),
            );
        }
        check_eq!(1, CommonWasmRunner_3::<i32>::call(runner as *mut CommonWasmRunner_3<i32>), c"1 == runner.Call()");
        for lane in 0..lanes {
            let input_bits = *(RUN_F16X8_ROUND_RAW_INPUTS.p() as *const u16).add(offset + lane as usize);
            let expected: u16 = rt::known(round)(input_bits);
            let actual = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset((lanes + lane) as isize),
            );
            RunF16x8RoundRawClosure::call(&raw const check_lane, input_bits, expected, actual);
            RunF16x8RoundRawClosure::call(
                &raw const check_lane,
                actual,
                rt::known(round)(expected),
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset((2 * 8 + lane) as isize),
                ),
            );
            RunF16x8RoundRawClosure::call(
                &raw const check_lane,
                input_bits,
                expected,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset((3 * 8 + lane) as isize),
                ),
            );
            let _cmp = cmp_eq_impl(
                input_bits,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset((4 * 8 + lane) as isize),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"input_bits == runner.builder().ReadMemory(&memory[4 * kLanes + lane])");
        }
        offset += lanes as usize;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8RoundRawClosure {
    pub _empty: u8,
}

impl RunF16x8RoundRawClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, input_bits: u16, expected: u16, actual: u16) {
        if !wasm_simd_utils::isnan(expected) {
            let _cmp = cmp_eq_impl(expected, actual);
            rt::check!(_cmp, v8_fatal, c"expected == actual");
            return;
        }
        check_eq!(0x7e00, (actual & 0x7e00) as i32, c"0x7e00 == actual & 0x7e00");
        if !wasm_simd_utils::isnan(input_bits) || is_canonical(input_bits) {
            check!(is_canonical(actual), c"IsCanonical(actual)");
        }
    }
}

pub static RUN_F16X8_ROUND_RAW_INPUTS: rt::Const<[u16; 24]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 0x37ff, 0xb7ff, 0x3800, 0xb800, 0x3801, 0xb801, 0x3e00, 0xbe00, 0x4100, 0xc100, 0x3c00,
    0xbc00, 0x7c00, 0xfc00, 0x7e00, 0xfe00, 0x7c01, 0xfc01, 0x7fff, 0xffff,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_ceil_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_CEIL_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_ceil_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_CEIL_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8CeilRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8CeilRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    286,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                286,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                286,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8CeilRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_ceil_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_ceil_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_CEIL_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_ceil_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_CEIL_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8CeilRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8CeilRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    286,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                286,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                286,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8CeilRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_ceil_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_ceil_raw(execution_tier: TestExecutionTier) {
    run_f16x8_round_raw(execution_tier, EXPR_F16X8_CEIL, Some(ceil_f16));
}

impl RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_CEIL_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_CEIL_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8CeilRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_CEIL_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8CeilRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8CeilRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8CeilRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8CeilRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_CEIL_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8CeilRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8CeilRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8CeilRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_floor_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_FLOOR_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_floor_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_FLOOR_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8FloorRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8FloorRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    290,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                290,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8FloorRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_floor_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_floor_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_FLOOR_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_floor_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_FLOOR_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8FloorRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8FloorRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    290,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                290,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8FloorRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_floor_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_floor_raw(execution_tier: TestExecutionTier) {
    run_f16x8_round_raw(execution_tier, EXPR_F16X8_FLOOR, Some(floor_f16));
}

impl RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_FLOOR_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_FLOOR_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8FloorRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_FLOOR_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8FloorRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8FloorRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8FloorRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8FloorRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_FLOOR_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8FloorRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8FloorRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8FloorRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_trunc_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_TRUNC_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_trunc_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_TRUNC_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8TruncRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8TruncRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                294,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8TruncRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_trunc_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_trunc_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_TRUNC_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_trunc_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_TRUNC_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8TruncRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8TruncRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                294,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8TruncRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_trunc_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_trunc_raw(execution_tier: TestExecutionTier) {
    run_f16x8_round_raw(execution_tier, EXPR_F16X8_TRUNC, Some(trunc_f16));
}

impl RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_TRUNC_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_TRUNC_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8TruncRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_TRUNC_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8TruncRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8TruncRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8TruncRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8TruncRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_TRUNC_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8TruncRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8TruncRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8TruncRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_nearest_int_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NEAREST_INT_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_nearest_int_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NEAREST_INT_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8NearestIntRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    298,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                298,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                298,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_nearest_int_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_nearest_int_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NEAREST_INT_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_nearest_int_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NEAREST_INT_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8NearestIntRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    298,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                298,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                298,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_nearest_int_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_nearest_int_raw(execution_tier: TestExecutionTier) {
    run_f16x8_round_raw(execution_tier, EXPR_F16X8_NEAREST_INT, Some(nearest_int_f16));
}

impl RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NEAREST_INT_RAW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NEAREST_INT_RAW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NEAREST_INT_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8NearestIntRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest),
    pub setup:
        unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NEAREST_INT_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8NearestIntRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn eq(a: u16, b: u16) -> i16 {
    (if fp16_ieee_to_fp32_value(a) == fp16_ieee_to_fp32_value(b) { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn ge(a: u16, b: u16) -> i16 {
    (if fp16_ieee_to_fp32_value(a) >= fp16_ieee_to_fp32_value(b) { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn gt(a: u16, b: u16) -> i16 {
    (if fp16_ieee_to_fp32_value(a) > fp16_ieee_to_fp32_value(b) { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn le(a: u16, b: u16) -> i16 {
    (if fp16_ieee_to_fp32_value(a) <= fp16_ieee_to_fp32_value(b) { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn lt(a: u16, b: u16) -> i16 {
    (if fp16_ieee_to_fp32_value(a) < fp16_ieee_to_fp32_value(b) { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn ne(a: u16, b: u16) -> i16 {
    (if fp16_ieee_to_fp32_value(a) != fp16_ieee_to_fp32_value(b) { -1i32 } else { 0i32 }) as i16
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8EqTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8EqTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_eq(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_EQ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_eq_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_EQ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8EqTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Eq".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8EqTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8EqTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8EqTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_eq_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8GeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8GeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_ge(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_GE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_ge_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_GE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8GeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Ge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8GeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8GeTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8GeTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_ge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8GtTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8GtTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_gt(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_GT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_gt_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_GT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8GtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Gt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8GtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8GtTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8GtTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_gt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8LeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8LeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_le(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_LE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_le_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_LE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8LeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Le".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8LeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8LeTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8LeTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_le_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8LtTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8LtTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_lt(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_LT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_lt_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_LT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8LtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Lt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8LtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8LtTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8LtTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_lt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8NeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8NeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_ne(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_ne_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8NeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Ne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8NeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8NeTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8NeTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_ne_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8EqTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8EqTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_eq(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_EQ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_eq_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_EQ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8EqTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Eq".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8EqTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8EqTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8EqTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_eq_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8GeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8GeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_ge(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_GE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_ge_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_GE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8GeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Ge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8GeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8GeTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8GeTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_ge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8GtTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8GtTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_gt(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_GT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_gt_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_GT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8GtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Gt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8GtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8GtTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8GtTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_gt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8LeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8LeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_le(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_LE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_le_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_LE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8LeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Le".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8LeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8LeTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8LeTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_le_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8LtTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8LtTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_lt(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_LT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_lt_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_LT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8LtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Lt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8LtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8LtTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8LtTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_lt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8NeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8NeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_ne(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_ne_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8NeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Ne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8NeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8NeTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8NeTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_ne_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_eq(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_compare_op_test(execution_tier, EXPR_F16X8_EQ, Some(eq));
}

pub unsafe fn run_wasm_f16x8_ge(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_compare_op_test(execution_tier, EXPR_F16X8_GE, Some(ge));
}

pub unsafe fn run_wasm_f16x8_gt(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_compare_op_test(execution_tier, EXPR_F16X8_GT, Some(gt));
}

pub unsafe fn run_wasm_f16x8_le(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_compare_op_test(execution_tier, EXPR_F16X8_LE, Some(le));
}

pub unsafe fn run_wasm_f16x8_lt(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_compare_op_test(execution_tier, EXPR_F16X8_LT, Some(lt));
}

pub unsafe fn run_wasm_f16x8_ne(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_compare_op_test(execution_tier, EXPR_F16X8_NE, Some(ne));
}

impl RunWasmF16TestRunWasmLiftoffF16x8EqTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_EQ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8GeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_GE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8GtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_GT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8LeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_LE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8LtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_LT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8NeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8EqTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_EQ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8GeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_GE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8GtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_GT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8LeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_LE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8LtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_LT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8NeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8EqTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8EqTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8EqTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8EqTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8EqTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8EqTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8EqTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_EQ_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8EqTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8EqTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8EqTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8EqTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8EqTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8GeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8GeTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8GeTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8GeTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8GeTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8GeTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8GeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_GE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8GeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8GeTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8GeTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8GeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8GeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8GtTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8GtTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8GtTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8GtTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8GtTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8GtTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8GtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_GT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8GtTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8GtTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8GtTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8GtTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8GtTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8LeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8LeTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8LeTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8LeTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8LeTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8LeTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8LeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_LE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8LeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8LeTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8LeTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8LeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8LeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8LtTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8LtTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8LtTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8LtTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8LtTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8LtTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8LtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_LT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8LtTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8LtTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8LtTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8LtTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8LtTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8NeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NeTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NeTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NeTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NeTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NeTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8NeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_NE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8NeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8NeTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8NeTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8NeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8NeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8EqTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8EqTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8EqTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8EqTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8EqTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8EqTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8EqTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_EQ_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8EqTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8EqTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8EqTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8EqTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8EqTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8GeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8GeTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8GeTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8GeTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8GeTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8GeTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8GeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_GE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8GeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8GeTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8GeTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8GeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8GeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8GtTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8GtTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8GtTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8GtTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8GtTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8GtTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8GtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_GT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8GtTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8GtTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8GtTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8GtTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8GtTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8LeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8LeTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8LeTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8LeTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8LeTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8LeTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8LeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_LE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8LeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8LeTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8LeTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8LeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8LeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8LtTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8LtTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8LtTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8LtTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8LtTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8LtTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8LtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_LT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8LtTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8LtTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8LtTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8LtTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8LtTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8NeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NeTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NeTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NeTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NeTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NeTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8NeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_NE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8NeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8NeTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8NeTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8NeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8NeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn add(a: f32, b: f32) -> f32 { a + b }

pub unsafe fn sub(a: f32, b: f32) -> f32 { a - b }

pub unsafe fn mul(a: f32, b: f32) -> f32 { a * b }

pub unsafe fn add_f16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(add(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

pub unsafe fn div_f16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(divide_f32(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

pub unsafe fn max_f16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(js_max_f32(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

pub unsafe fn min_f16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(js_min_f32(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

pub unsafe fn mul_f16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(mul(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

pub unsafe fn pmax_f16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(maximum_f32(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

pub unsafe fn pmin_f16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(minimum_f32(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8AddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8AddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_add(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_add_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8AddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8AddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8AddTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8AddTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8DivTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8DivTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_div(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DIV_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_div_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DIV_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8DivTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Div".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8DivTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8DivTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8DivTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_div_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8MaxTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8MaxTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_max(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_max_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Max".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8MaxTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8MaxTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8MinTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8MinTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_min(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_min_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Min".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8MinTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8MinTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8MulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8MulTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_mul(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MUL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_mul_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Mul".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MulTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8MulTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8MulTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_mul_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8PmaxTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8PmaxTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_pmax(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_pmax_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8PmaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Pmax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8PmaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8PmaxTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8PmaxTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_pmax_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8PminTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8PminTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_pmin(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_pmin_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8PminTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Pmin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8PminTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8PminTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8PminTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_pmin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8SubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8SubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_sub_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8SubTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8SubTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8AddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8AddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_add_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8AddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8AddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8AddTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8AddTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8DivTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8DivTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_div(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DIV_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_div_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DIV_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8DivTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Div".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8DivTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8DivTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8DivTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_div_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8MaxTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8MaxTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_max(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_max_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Max".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8MaxTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8MaxTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8MinTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8MinTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_min(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_min_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Min".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8MinTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8MinTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8MulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8MulTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_mul(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MUL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_mul_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Mul".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MulTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8MulTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8MulTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_mul_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8PmaxTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8PmaxTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_pmax(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_pmax_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8PmaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Pmax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8PmaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8PmaxTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8PmaxTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_pmax_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8PminTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8PminTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_pmin(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_pmin_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8PminTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Pmin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8PminTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8PminTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8PminTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_pmin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8SubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8SubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_sub_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8SubTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8SubTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_add(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_bin_op_test(execution_tier, EXPR_F16X8_ADD, Some(add_f16));
}

pub unsafe fn run_wasm_f16x8_div(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_bin_op_test(execution_tier, EXPR_F16X8_DIV, Some(div_f16));
}

pub unsafe fn run_wasm_f16x8_max(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_bin_op_test(execution_tier, EXPR_F16X8_MAX, Some(max_f16));
}

pub unsafe fn run_wasm_f16x8_min(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_bin_op_test(execution_tier, EXPR_F16X8_MIN, Some(min_f16));
}

pub unsafe fn run_wasm_f16x8_mul(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_bin_op_test(execution_tier, EXPR_F16X8_MUL, Some(mul_f16));
}

pub unsafe fn run_wasm_f16x8_pmax(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_bin_op_test(execution_tier, EXPR_F16X8_PMAX, Some(pmax_f16));
}

pub unsafe fn run_wasm_f16x8_pmin(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_bin_op_test(execution_tier, EXPR_F16X8_PMIN, Some(pmin_f16));
}

pub unsafe fn run_wasm_f16x8_sub(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    run_f16x8_bin_op_test(execution_tier, EXPR_F16X8_SUB, Some(sub_f16));
}

pub unsafe fn sub_f16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(sub(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

impl RunWasmF16TestRunWasmLiftoffF16x8AddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8DivTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DIV_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8MaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8MinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8MulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MUL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8PmaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMAX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8PminTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmLiftoffF16x8SubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8AddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8DivTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DIV_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8MaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8MinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8MulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MUL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8PmaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMAX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8PminTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8SubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8AddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AddTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AddTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AddTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AddTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AddTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8AddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8AddTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8AddTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8AddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8AddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8DivTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DivTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DivTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DivTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DivTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DivTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DivTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DIV_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8DivTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8DivTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8DivTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8DivTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8DivTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8MaxTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MaxTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MaxTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MaxTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MaxTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MaxTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8MaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8MaxTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8MaxTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8MaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8MaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8MinTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MinTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MinTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MinTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MinTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MinTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8MinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8MinTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8MinTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8MinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8MinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8MulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MulTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MulTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MulTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MulTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MulTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MulTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8MulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8MulTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8MulTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8MulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8MulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8PmaxTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PmaxTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PmaxTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PmaxTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PmaxTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PmaxTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PmaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8PmaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8PmaxTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8PmaxTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8PmaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8PmaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8PminTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PminTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PminTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PminTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PminTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PminTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PminTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8PminTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8PminTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8PminTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8PminTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8PminTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8SubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SubTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SubTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SubTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SubTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SubTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8SubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8SubTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8SubTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8SubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8SubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8AddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AddTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AddTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AddTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AddTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AddTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8AddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8AddTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8AddTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8AddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8AddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8DivTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DivTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DivTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DivTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DivTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DivTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DivTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DIV_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8DivTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8DivTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8DivTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8DivTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8DivTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8MaxTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MaxTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MaxTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MaxTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MaxTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MaxTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8MaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8MaxTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8MaxTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8MaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8MaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8MinTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MinTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MinTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MinTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MinTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MinTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8MinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8MinTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8MinTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8MinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8MinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8MulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MulTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MulTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MulTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MulTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MulTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MulTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8MulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8MulTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8MulTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8MulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8MulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8PmaxTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PmaxTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PmaxTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PmaxTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PmaxTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PmaxTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PmaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8PmaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8PmaxTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8PmaxTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8PmaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8PmaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8PminTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PminTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PminTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PminTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PminTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PminTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PminTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMIN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8PminTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8PminTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8PminTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8PminTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8PminTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8SubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SubTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SubTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SubTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SubTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SubTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8SubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8SubTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8SubTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8SubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8SubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8AddRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8AddRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_add_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_ADD_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_add_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_ADD_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8AddRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8AddRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    353,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                353,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8AddRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8AddRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8AddRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_add_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8AddRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8AddRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_add_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_ADD_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_add_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_ADD_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8AddRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8AddRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    353,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                353,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8AddRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8AddRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8AddRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_add_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_add_raw(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
    let lanes: i32 = 8;
    // Two inputs and three outputs: a+b, a+a, and (a+b)+a.
    let mut memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (5i32 * 8) as u32,
        AddressType::I32,
    );
    let lhs = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let rhs = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let sum = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                rhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_ADD) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_ADD) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                sum,
                EXPR_I32_CONST as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                sum,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (48 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_ADD) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_ADD) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                sum,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_ADD) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_ADD) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 82] as *const u8,
            __size: 82,
        },
    );
    let mut check_lane = RunWasmF16x8AddRawClosure { _empty: 0 };
    let check = RunWasmF16x8AddRawClosure_2 { r, memory: &raw mut memory, check_lane: &raw mut check_lane };
    // Raw bits avoid splat conversions quieting NaNs or hiding subnormals.
    let mut i: usize = 0;
    while i < rt::len(RUN_WASM_F16X8_ADD_RAW_INPUTS.p()) {
        let mut j: usize = 0;
        while j < rt::len(RUN_WASM_F16X8_ADD_RAW_INPUTS.p()) {
            for lane in 0..lanes {
                TestingModuleBuilder::write_memory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(lane as isize),
                    *(RUN_WASM_F16X8_ADD_RAW_INPUTS.p() as *const u16)
                        .add((i + lane as usize) % rt::len(RUN_WASM_F16X8_ADD_RAW_INPUTS.p())),
                );
                TestingModuleBuilder::write_memory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((lanes + lane) as isize),
                    *(RUN_WASM_F16X8_ADD_RAW_INPUTS.p() as *const u16)
                        .add((j + (3 * lane) as usize) % rt::len(RUN_WASM_F16X8_ADD_RAW_INPUTS.p())),
                );
            }
            RunWasmF16x8AddRawClosure_2::call(&raw const check);
            j += 1;
        }
        i += lanes as usize;
    }
    rt::local!(rng = RandomNumberGenerator::construct_with_seed((*V8_FLAGS.p()).random_seed.to_i32() as isize));
    for _ in 0..512i32 {
        for lane in 0..2i32 * 8 {
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::next_int_with_max(rng, 65536) as u16,
            );
        }
        RunWasmF16x8AddRawClosure_2::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8AddRawClosure {
    pub _empty: u8,
}

impl RunWasmF16x8AddRawClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: u16, b: u16, expected: u16, actual: u16) {
        if !wasm_simd_utils::isnan(expected) {
            // Includes the sign of zero.
            let _cmp = cmp_eq_impl(expected, actual);
            rt::check!(_cmp, v8_fatal, c"expected == actual");
            return;
        }
        // The reference FP32-to-FP16 conversion canonicalizes NaNs. Check raw
        // operands instead: Wasm requires a canonical NaN if all NaN inputs are
        // canonical, and otherwise permits any arithmetic (quiet) NaN.
        check_eq!(0x7e00, (actual & 0x7e00) as i32, c"0x7e00 == actual & 0x7e00");
        if (!wasm_simd_utils::isnan(a) || is_canonical(a)) && (!wasm_simd_utils::isnan(b) || is_canonical(b)) {
            check!(is_canonical(actual), c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8AddRawClosure_2 {
    pub r: *mut WasmRunner_2<i32>,
    pub memory: *mut *mut u16,
    pub check_lane: *mut RunWasmF16x8AddRawClosure,
}

impl RunWasmF16x8AddRawClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        check_eq!(1, CommonWasmRunner_3::<i32>::call((*this).r as *mut CommonWasmRunner_3<i32>), c"1 == r.Call()");
        for lane in 0..8i32 {
            let a = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).r as *mut WasmRunnerBase),
                (*(*this).memory).offset(lane as isize),
            );
            let b = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).r as *mut WasmRunnerBase),
                (*(*this).memory).offset((8 + lane) as isize),
            );
            let expected_sum = add_f16(a, b);
            let actual_sum = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).r as *mut WasmRunnerBase),
                (*(*this).memory).offset((2 * 8 + lane) as isize),
            );
            RunWasmF16x8AddRawClosure::call((*this).check_lane, a, b, expected_sum, actual_sum);
            RunWasmF16x8AddRawClosure::call(
                (*this).check_lane,
                a,
                a,
                add_f16(a, a),
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).r as *mut WasmRunnerBase),
                    (*(*this).memory).offset((3 * 8 + lane) as isize),
                ),
            );
            // Use the already-checked intermediate's actual NaN class.
            RunWasmF16x8AddRawClosure::call(
                (*this).check_lane,
                actual_sum,
                a,
                add_f16(expected_sum, a),
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).r as *mut WasmRunnerBase),
                    (*(*this).memory).offset((4 * 8 + lane) as isize),
                ),
            );
        }
    }
}

/// Raw bits avoid splat conversions quieting NaNs or hiding subnormals.
/// Quiet NaNs
pub static RUN_WASM_F16X8_ADD_RAW_INPUTS: rt::Const<[u16; 33]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x0401, 0x8401, 0x1000, 0x9000, 0x3bff, 0x3c00, 0xbc00,
    0x3c01, 0xbc01, 0x4000, 0xc000, 0x7bff, 0xfbff, 0x7c00, 0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00, 0xfe00,
    0x7e55, 0xfe55, 0x7fff, 0xffff,
]);

impl RunWasmF16TestRunWasmLiftoffF16x8AddRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_ADD_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8AddRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_ADD_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8AddRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AddRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AddRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AddRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AddRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AddRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8AddRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_ADD_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8AddRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8AddRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8AddRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8AddRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8AddRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8AddRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AddRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AddRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AddRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AddRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AddRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8AddRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_ADD_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8AddRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8AddRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8AddRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8AddRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8AddRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8SubRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8SubRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_sub_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SUB_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_sub_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SUB_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SubRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8SubRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    439,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                439,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                439,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8SubRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8SubRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8SubRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_sub_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8SubRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8SubRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_sub_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SUB_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_sub_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SUB_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SubRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8SubRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    439,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                439,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                439,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8SubRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8SubRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8SubRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_sub_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_sub_raw(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let lanes: i32 = 8;
    let mut memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (10i32 * 8) as u32,
        AddressType::I32,
    );
    let lhs = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let rhs = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let difference = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                rhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SUB) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SUB) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                difference,
                EXPR_I32_CONST as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                difference,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (48 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SUB) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SUB) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SUB) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SUB) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (80 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((80i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                difference,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SUB) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SUB) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (96 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((96i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((96i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SUB) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SUB) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (112 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((112i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((112i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SUB) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SUB) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (128 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (144 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((144i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((144i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 176] as *const u8,
            __size: 176,
        },
    );
    let mut check_lane = RunWasmF16x8SubRawClosure { _empty: 0 };
    let check = RunWasmF16x8SubRawClosure_2 { runner, memory: &raw mut memory, check_lane: &raw mut check_lane };
    let mut left: usize = 0;
    while left < rt::len(RUN_WASM_F16X8_SUB_RAW_INPUTS.p()) {
        let mut right: usize = 0;
        while right < rt::len(RUN_WASM_F16X8_SUB_RAW_INPUTS.p()) {
            for lane in 0..lanes {
                TestingModuleBuilder::write_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(lane as isize),
                    *(RUN_WASM_F16X8_SUB_RAW_INPUTS.p() as *const u16)
                        .add((left + lane as usize) % rt::len(RUN_WASM_F16X8_SUB_RAW_INPUTS.p())),
                );
                TestingModuleBuilder::write_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset((lanes + lane) as isize),
                    *(RUN_WASM_F16X8_SUB_RAW_INPUTS.p() as *const u16)
                        .add((right + (3 * lane) as usize) % rt::len(RUN_WASM_F16X8_SUB_RAW_INPUTS.p())),
                );
            }
            RunWasmF16x8SubRawClosure_2::call(&raw const check);
            right += 1;
        }
        left += lanes as usize;
    }
    rt::local!(rng = RandomNumberGenerator::construct_with_seed((*V8_FLAGS.p()).random_seed.to_i32() as isize));
    for _ in 0..512i32 {
        for lane in 0..2i32 * 8 {
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::next_int_with_max(rng, 65536) as u16,
            );
        }
        RunWasmF16x8SubRawClosure_2::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8SubRawClosure {
    pub _empty: u8,
}

impl RunWasmF16x8SubRawClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_bits: u16, rhs_bits: u16, expected: u16, actual: u16) {
        if !wasm_simd_utils::isnan(expected) {
            let _cmp = cmp_eq_impl(expected, actual);
            rt::check!(_cmp, v8_fatal, c"expected == actual");
            return;
        }
        check_eq!(0x7e00, (actual & 0x7e00) as i32, c"0x7e00 == actual & 0x7e00");
        if (!wasm_simd_utils::isnan(lhs_bits) || is_canonical(lhs_bits))
            && (!wasm_simd_utils::isnan(rhs_bits) || is_canonical(rhs_bits))
        {
            check!(is_canonical(actual), c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8SubRawClosure_2 {
    pub runner: *mut WasmRunner_2<i32>,
    pub memory: *mut *mut u16,
    pub check_lane: *mut RunWasmF16x8SubRawClosure,
}

impl RunWasmF16x8SubRawClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        check_eq!(
            1,
            CommonWasmRunner_3::<i32>::call((*this).runner as *mut CommonWasmRunner_3<i32>),
            c"1 == runner.Call()"
        );
        for lane in 0..8i32 {
            let lhs_bits = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset(lane as isize),
            );
            let rhs_bits = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset((8 + lane) as isize),
            );
            let expected_difference = sub_f16(lhs_bits, rhs_bits);
            let actual_difference = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset((2 * 8 + lane) as isize),
            );
            RunWasmF16x8SubRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                expected_difference,
                actual_difference,
            );
            RunWasmF16x8SubRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                sub_f16(lhs_bits, lhs_bits),
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((3 * 8 + lane) as isize),
                ),
            );
            RunWasmF16x8SubRawClosure::call(
                (*this).check_lane,
                rhs_bits,
                lhs_bits,
                sub_f16(rhs_bits, lhs_bits),
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((4 * 8 + lane) as isize),
                ),
            );
            RunWasmF16x8SubRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                actual_difference,
                sub_f16(lhs_bits, expected_difference),
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((5 * 8 + lane) as isize),
                ),
            );
            {
                let mut t = rt::room!([i32; 2]);
                *(&raw mut t as *mut i32) = 6;
                *(&raw mut t as *mut i32).add(1) = 7;
                let range = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 2 };
                for slot in rt::values(range.begin(), range.end()) {
                    RunWasmF16x8SubRawClosure::call(
                        (*this).check_lane,
                        lhs_bits,
                        rhs_bits,
                        expected_difference,
                        TestingModuleBuilder::read_memory::<u16>(
                            WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                            (*(*this).memory).offset(slot.wrapping_mul(8).wrapping_add(lane) as isize),
                        ),
                    );
                }
            }
            let _cmp = cmp_eq_impl(
                lhs_bits,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((8 * 8 + lane) as isize),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"lhs_bits == runner.builder().ReadMemory(&memory[8 * kLanes + lane])");
            let _cmp = cmp_eq_impl(
                rhs_bits,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((9 * 8 + lane) as isize),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"rhs_bits == runner.builder().ReadMemory(&memory[9 * kLanes + lane])");
        }
    }
}

pub static RUN_WASM_F16X8_SUB_RAW_INPUTS: rt::Const<[u16; 33]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x0401, 0x8401, 0x1000, 0x9000, 0x3bff, 0x3c00, 0xbc00,
    0x3c01, 0xbc01, 0x4000, 0xc000, 0x7bff, 0xfbff, 0x7c00, 0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00, 0xfe00,
    0x7e55, 0xfe55, 0x7fff, 0xffff,
]);

impl RunWasmF16TestRunWasmLiftoffF16x8SubRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SUB_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8SubRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SUB_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8SubRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SubRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SubRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SubRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SubRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SubRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8SubRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_SUB_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8SubRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8SubRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8SubRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8SubRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8SubRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8SubRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SubRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SubRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SubRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SubRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SubRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8SubRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_SUB_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8SubRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8SubRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8SubRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8SubRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8SubRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8MulRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8MulRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_mul_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MUL_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_mul_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MUL_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MulRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8MulRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    540,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                540,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MulRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8MulRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8MulRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_mul_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8MulRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8MulRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_mul_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MUL_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_mul_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MUL_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MulRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8MulRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    540,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                540,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MulRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8MulRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8MulRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_mul_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_mul_raw(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let lanes: i32 = 8;
    let mut memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (9i32 * 8) as u32,
        AddressType::I32,
    );
    let lhs = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let rhs = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let product = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                rhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_MUL) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_MUL) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                product,
                EXPR_I32_CONST as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                product,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (48 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_MUL) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_MUL) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                product,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_MUL) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_MUL) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (80 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((80i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_MUL) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_MUL) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (96 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((96i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((96i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_MUL) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_MUL) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (112 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((112i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((112i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (128 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 158] as *const u8,
            __size: 158,
        },
    );
    let mut check_lane = RunWasmF16x8MulRawClosure { _empty: 0 };
    let check = RunWasmF16x8MulRawClosure_2 { runner, memory: &raw mut memory, check_lane: &raw mut check_lane };
    for lane in 0..lanes {
        let test = (RUN_WASM_F16X8_MUL_RAW_ROUNDING_CASES.p() as *const RunWasmF16x8MulRawStruct).offset(lane as isize);
        let _cmp = cmp_eq_impl((*test).expected, mul_f16((*test).lhs, (*test).rhs));
        rt::check!(_cmp, v8_fatal, c"test.expected == MulF16(test.lhs, test.rhs)");
        TestingModuleBuilder::write_memory::<u16>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            memory.offset(lane as isize),
            (*test).lhs,
        );
        TestingModuleBuilder::write_memory::<u16>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            memory.offset((lanes + lane) as isize),
            (*test).rhs,
        );
    }
    RunWasmF16x8MulRawClosure_2::call(&raw const check);
    for lane in 0..lanes {
        let _cmp = cmp_eq_impl(
            (*(RUN_WASM_F16X8_MUL_RAW_ROUNDING_CASES.p() as *const RunWasmF16x8MulRawStruct).offset(lane as isize))
                .expected,
            TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset((2 * 8 + lane) as isize),
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"rounding_cases[lane].expected == runner.builder().ReadMemory(&memory[2 * kLanes + lane])"
        );
    }
    let mut left: usize = 0;
    while left < rt::len(RUN_WASM_F16X8_MUL_RAW_INPUTS.p()) {
        let mut right: usize = 0;
        while right < rt::len(RUN_WASM_F16X8_MUL_RAW_INPUTS.p()) {
            for lane in 0..lanes {
                TestingModuleBuilder::write_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(lane as isize),
                    *(RUN_WASM_F16X8_MUL_RAW_INPUTS.p() as *const u16)
                        .add((left + lane as usize) % rt::len(RUN_WASM_F16X8_MUL_RAW_INPUTS.p())),
                );
                TestingModuleBuilder::write_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset((lanes + lane) as isize),
                    *(RUN_WASM_F16X8_MUL_RAW_INPUTS.p() as *const u16)
                        .add((right + (3 * lane) as usize) % rt::len(RUN_WASM_F16X8_MUL_RAW_INPUTS.p())),
                );
            }
            RunWasmF16x8MulRawClosure_2::call(&raw const check);
            right += 1;
        }
        left += lanes as usize;
    }
    rt::local!(rng = RandomNumberGenerator::construct_with_seed((*V8_FLAGS.p()).random_seed.to_i32() as isize));
    for _ in 0..512i32 {
        for lane in 0..2i32 * 8 {
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::next_int_with_max(rng, 65536) as u16,
            );
        }
        RunWasmF16x8MulRawClosure_2::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8MulRawClosure {
    pub _empty: u8,
}

impl RunWasmF16x8MulRawClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_bits: u16, rhs_bits: u16, expected: u16, actual: u16) {
        if !wasm_simd_utils::isnan(expected) {
            let _cmp = cmp_eq_impl(expected, actual);
            rt::check!(_cmp, v8_fatal, c"expected == actual");
            return;
        }
        check_eq!(0x7e00, (actual & 0x7e00) as i32, c"0x7e00 == actual & 0x7e00");
        if (!wasm_simd_utils::isnan(lhs_bits) || is_canonical(lhs_bits))
            && (!wasm_simd_utils::isnan(rhs_bits) || is_canonical(rhs_bits))
        {
            check!(is_canonical(actual), c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8MulRawClosure_2 {
    pub runner: *mut WasmRunner_2<i32>,
    pub memory: *mut *mut u16,
    pub check_lane: *mut RunWasmF16x8MulRawClosure,
}

impl RunWasmF16x8MulRawClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        check_eq!(
            1,
            CommonWasmRunner_3::<i32>::call((*this).runner as *mut CommonWasmRunner_3<i32>),
            c"1 == runner.Call()"
        );
        for lane in 0..8i32 {
            let lhs_bits = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset(lane as isize),
            );
            let rhs_bits = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset((8 + lane) as isize),
            );
            let expected_product = mul_f16(lhs_bits, rhs_bits);
            let actual_product = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset((2 * 8 + lane) as isize),
            );
            RunWasmF16x8MulRawClosure::call((*this).check_lane, lhs_bits, rhs_bits, expected_product, actual_product);
            RunWasmF16x8MulRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                mul_f16(lhs_bits, lhs_bits),
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((3 * 8 + lane) as isize),
                ),
            );
            RunWasmF16x8MulRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                actual_product,
                mul_f16(lhs_bits, expected_product),
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((4 * 8 + lane) as isize),
                ),
            );
            {
                let mut t = rt::room!([i32; 2]);
                *(&raw mut t as *mut i32) = 5;
                *(&raw mut t as *mut i32).add(1) = 6;
                let range = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 2 };
                for slot in rt::values(range.begin(), range.end()) {
                    RunWasmF16x8MulRawClosure::call(
                        (*this).check_lane,
                        lhs_bits,
                        rhs_bits,
                        expected_product,
                        TestingModuleBuilder::read_memory::<u16>(
                            WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                            (*(*this).memory).offset(slot.wrapping_mul(8).wrapping_add(lane) as isize),
                        ),
                    );
                }
            }
            let _cmp = cmp_eq_impl(
                lhs_bits,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((7 * 8 + lane) as isize),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"lhs_bits == runner.builder().ReadMemory(&memory[7 * kLanes + lane])");
            let _cmp = cmp_eq_impl(
                rhs_bits,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((8 * 8 + lane) as isize),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"rhs_bits == runner.builder().ReadMemory(&memory[8 * kLanes + lane])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8MulRawStruct {
    pub lhs: u16,
    pub rhs: u16,
    pub expected: u16,
}

pub static RUN_WASM_F16X8_MUL_RAW_ROUNDING_CASES: rt::Const<[RunWasmF16x8MulRawStruct; 8]> = rt::Const::new([
    RunWasmF16x8MulRawStruct { lhs: 1, rhs: 0x3800, expected: 0 },
    RunWasmF16x8MulRawStruct { lhs: 3, rhs: 0x3800, expected: 2 },
    RunWasmF16x8MulRawStruct { lhs: 0x8001, rhs: 0x3800, expected: 0x8000 },
    RunWasmF16x8MulRawStruct { lhs: 0x03ff, rhs: 0x3c01, expected: 0x0400 },
    RunWasmF16x8MulRawStruct { lhs: 0x0400, rhs: 0x3bff, expected: 0x0400 },
    RunWasmF16x8MulRawStruct { lhs: 0x3e00, rhs: 0x3c01, expected: 0x3e02 },
    RunWasmF16x8MulRawStruct { lhs: 0x3e00, rhs: 0x3c03, expected: 0x3e04 },
    RunWasmF16x8MulRawStruct { lhs: 0x7bff, rhs: 0x3c01, expected: 0x7c00 },
]);

pub static RUN_WASM_F16X8_MUL_RAW_INPUTS: rt::Const<[u16; 40]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 2, 0x8002, 3, 0x8003, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x0401, 0x8401, 0x3800, 0xb800, 0x3bff,
    0xbbff, 0x3c00, 0xbc00, 0x3c01, 0xbc01, 0x3c03, 0xbc03, 0x3e00, 0xbe00, 0x4000, 0xc000, 0x7bff, 0xfbff, 0x7c00,
    0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00, 0xfe00, 0x7e55, 0xfe55,
]);

impl RunWasmF16TestRunWasmLiftoffF16x8MulRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MUL_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8MulRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MUL_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8MulRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MulRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MulRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MulRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MulRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MulRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MulRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MUL_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8MulRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8MulRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8MulRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8MulRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8MulRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8MulRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MulRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MulRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MulRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MulRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MulRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MulRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MUL_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8MulRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8MulRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8MulRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8MulRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8MulRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8DivRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8DivRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_div_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DIV_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_div_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DIV_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8DivRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8DivRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    657,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                657,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8DivRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8DivRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8DivRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_div_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8DivRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8DivRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_div_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DIV_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_div_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DIV_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8DivRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8DivRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    657,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                657,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8DivRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8DivRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8DivRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_div_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_div_raw(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let lanes: i32 = 8;
    let mut memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (10i32 * 8) as u32,
        AddressType::I32,
    );
    let lhs = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let rhs = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let quotient = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                rhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_DIV) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_DIV) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                quotient,
                EXPR_I32_CONST as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                quotient,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (48 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_DIV) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_DIV) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                quotient,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_DIV) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_DIV) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (80 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((80i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_DIV) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_DIV) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (96 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((96i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((96i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_DIV) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_DIV) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (112 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((112i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((112i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_DIV) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_DIV) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (128 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (144 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((144i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((144i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 176] as *const u8,
            __size: 176,
        },
    );
    let mut divide = RunWasmF16x8DivRawClosure { _empty: 0 };
    let mut check_lane = RunWasmF16x8DivRawClosure_2 { _empty: 0 };
    let check = RunWasmF16x8DivRawClosure_3 {
        runner,
        memory: &raw mut memory,
        divide: &raw mut divide,
        check_lane: &raw mut check_lane,
    };
    for lane in 0..lanes {
        let test = (RUN_WASM_F16X8_DIV_RAW_ROUNDING_CASES.p() as *const RunWasmF16x8DivRawStruct).offset(lane as isize);
        let _cmp =
            cmp_eq_impl((*test).expected, RunWasmF16x8DivRawClosure::call(&raw const divide, (*test).lhs, (*test).rhs));
        rt::check!(_cmp, v8_fatal, c"test.expected == divide(test.lhs, test.rhs)");
        TestingModuleBuilder::write_memory::<u16>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            memory.offset(lane as isize),
            (*test).lhs,
        );
        TestingModuleBuilder::write_memory::<u16>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            memory.offset((lanes + lane) as isize),
            (*test).rhs,
        );
    }
    RunWasmF16x8DivRawClosure_3::call(&raw const check);
    for lane in 0..lanes {
        let _cmp = cmp_eq_impl(
            (*(RUN_WASM_F16X8_DIV_RAW_ROUNDING_CASES.p() as *const RunWasmF16x8DivRawStruct).offset(lane as isize))
                .expected,
            TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset((2 * 8 + lane) as isize),
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"rounding_cases[lane].expected == runner.builder().ReadMemory(&memory[2 * kLanes + lane])"
        );
    }
    let mut left: usize = 0;
    while left < rt::len(RUN_WASM_F16X8_DIV_RAW_INPUTS.p()) {
        let mut right: usize = 0;
        while right < rt::len(RUN_WASM_F16X8_DIV_RAW_INPUTS.p()) {
            for lane in 0..lanes {
                TestingModuleBuilder::write_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(lane as isize),
                    *(RUN_WASM_F16X8_DIV_RAW_INPUTS.p() as *const u16)
                        .add((left + lane as usize) % rt::len(RUN_WASM_F16X8_DIV_RAW_INPUTS.p())),
                );
                TestingModuleBuilder::write_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset((lanes + lane) as isize),
                    *(RUN_WASM_F16X8_DIV_RAW_INPUTS.p() as *const u16)
                        .add((right + (3 * lane) as usize) % rt::len(RUN_WASM_F16X8_DIV_RAW_INPUTS.p())),
                );
            }
            RunWasmF16x8DivRawClosure_3::call(&raw const check);
            right += 1;
        }
        left += lanes as usize;
    }
    rt::local!(rng = RandomNumberGenerator::construct_with_seed((*V8_FLAGS.p()).random_seed.to_i32() as isize));
    for _ in 0..512i32 {
        for lane in 0..2i32 * 8 {
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::next_int_with_max(rng, 65536) as u16,
            );
        }
        RunWasmF16x8DivRawClosure_3::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8DivRawClosure {
    pub _empty: u8,
}

impl RunWasmF16x8DivRawClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, numerator: u16, denominator: u16) -> u16 {
        let lhs_value = fp16_ieee_to_fp32_value(numerator) as f64;
        let rhs_value = fp16_ieee_to_fp32_value(denominator) as f64;
        double_to_float16(lhs_value / rhs_value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8DivRawClosure_2 {
    pub _empty: u8,
}

impl RunWasmF16x8DivRawClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_bits: u16, rhs_bits: u16, expected: u16, actual: u16) {
        if !wasm_simd_utils::isnan(expected) {
            let _cmp = cmp_eq_impl(expected, actual);
            rt::check!(_cmp, v8_fatal, c"expected == actual");
            return;
        }
        check_eq!(0x7e00, (actual & 0x7e00) as i32, c"0x7e00 == actual & 0x7e00");
        if (!wasm_simd_utils::isnan(lhs_bits) || is_canonical(lhs_bits))
            && (!wasm_simd_utils::isnan(rhs_bits) || is_canonical(rhs_bits))
        {
            check!(is_canonical(actual), c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8DivRawClosure_3 {
    pub runner: *mut WasmRunner_2<i32>,
    pub memory: *mut *mut u16,
    pub divide: *mut RunWasmF16x8DivRawClosure,
    pub check_lane: *mut RunWasmF16x8DivRawClosure_2,
}

impl RunWasmF16x8DivRawClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        check_eq!(
            1,
            CommonWasmRunner_3::<i32>::call((*this).runner as *mut CommonWasmRunner_3<i32>),
            c"1 == runner.Call()"
        );
        for lane in 0..8i32 {
            let lhs_bits = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset(lane as isize),
            );
            let rhs_bits = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset((8 + lane) as isize),
            );
            let expected_quotient = RunWasmF16x8DivRawClosure::call((*this).divide, lhs_bits, rhs_bits);
            let actual_quotient = TestingModuleBuilder::read_memory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset((2 * 8 + lane) as isize),
            );
            RunWasmF16x8DivRawClosure_2::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                expected_quotient,
                actual_quotient,
            );
            RunWasmF16x8DivRawClosure_2::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                RunWasmF16x8DivRawClosure::call((*this).divide, lhs_bits, lhs_bits),
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((3 * 8 + lane) as isize),
                ),
            );
            RunWasmF16x8DivRawClosure_2::call(
                (*this).check_lane,
                lhs_bits,
                actual_quotient,
                RunWasmF16x8DivRawClosure::call((*this).divide, lhs_bits, expected_quotient),
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((4 * 8 + lane) as isize),
                ),
            );
            {
                let mut t = rt::room!([i32; 2]);
                *(&raw mut t as *mut i32) = 5;
                *(&raw mut t as *mut i32).add(1) = 6;
                let range = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 2 };
                for slot in rt::values(range.begin(), range.end()) {
                    RunWasmF16x8DivRawClosure_2::call(
                        (*this).check_lane,
                        lhs_bits,
                        rhs_bits,
                        expected_quotient,
                        TestingModuleBuilder::read_memory::<u16>(
                            WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                            (*(*this).memory).offset(slot.wrapping_mul(8).wrapping_add(lane) as isize),
                        ),
                    );
                }
            }
            RunWasmF16x8DivRawClosure_2::call(
                (*this).check_lane,
                rhs_bits,
                lhs_bits,
                RunWasmF16x8DivRawClosure::call((*this).divide, rhs_bits, lhs_bits),
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((7 * 8 + lane) as isize),
                ),
            );
            let _cmp = cmp_eq_impl(
                lhs_bits,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((8 * 8 + lane) as isize),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"lhs_bits == runner.builder().ReadMemory(&memory[8 * kLanes + lane])");
            let _cmp = cmp_eq_impl(
                rhs_bits,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((9 * 8 + lane) as isize),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"rhs_bits == runner.builder().ReadMemory(&memory[9 * kLanes + lane])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16x8DivRawStruct {
    pub lhs: u16,
    pub rhs: u16,
    pub expected: u16,
}

pub static RUN_WASM_F16X8_DIV_RAW_ROUNDING_CASES: rt::Const<[RunWasmF16x8DivRawStruct; 8]> = rt::Const::new([
    RunWasmF16x8DivRawStruct { lhs: 1, rhs: 0x4000, expected: 0 },
    RunWasmF16x8DivRawStruct { lhs: 3, rhs: 0x4000, expected: 2 },
    RunWasmF16x8DivRawStruct { lhs: 0x8001, rhs: 0x4000, expected: 0x8000 },
    RunWasmF16x8DivRawStruct { lhs: 0x0400, rhs: 0x3c01, expected: 0x03ff },
    RunWasmF16x8DivRawStruct { lhs: 0x0400, rhs: 0x3bff, expected: 0x0401 },
    RunWasmF16x8DivRawStruct { lhs: 0x3c00, rhs: 0x4200, expected: 0x3555 },
    RunWasmF16x8DivRawStruct { lhs: 0x3c00, rhs: 0x3c01, expected: 0x3bfe },
    RunWasmF16x8DivRawStruct { lhs: 0x7bff, rhs: 0x3800, expected: 0x7c00 },
]);

pub static RUN_WASM_F16X8_DIV_RAW_INPUTS: rt::Const<[u16; 48]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 2, 0x8002, 3, 0x8003, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x0401, 0x8401, 0x3800, 0xb800, 0x3bff,
    0xbbff, 0x3c00, 0xbc00, 0x3c01, 0xbc01, 0x3c03, 0xbc03, 0x3e00, 0xbe00, 0x4000, 0xc000, 0x7bff, 0xfbff, 0x7c00,
    0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00, 0xfe00, 0x7e55, 0xfe55, 0x3555, 0xb555, 0x4200, 0xc200, 0x6800,
    0xe800, 0x7800, 0xf800,
]);

impl RunWasmF16TestRunWasmLiftoffF16x8DivRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DIV_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8DivRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DIV_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8DivRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DivRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DivRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DivRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DivRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DivRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DivRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DIV_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8DivRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8DivRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8DivRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8DivRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8DivRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8DivRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DivRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DivRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DivRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DivRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DivRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DivRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DIV_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8DivRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8DivRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8DivRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8DivRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8DivRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_f16x8_pmin_pmax_raw(execution_tier: TestExecutionTier, is_min: bool) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let lanes: i32 = 8;
    let mut memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (11i32 * 8) as u32,
        AddressType::I32,
    );
    let lhs = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let rhs = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let result = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let opcode: WasmOpcode = if is_min { EXPR_F16X8_PMIN } else { EXPR_F16X8_PMAX };
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                rhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                result,
                EXPR_I32_CONST as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                result,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (48 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (80 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((80i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                EXPR_LOCAL_GET as u8,
                result,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (96 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((96i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((96i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (112 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((112i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((112i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (128 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (144 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((144i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((144i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (160 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((160i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((160i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 210] as *const u8,
            __size: 210,
        },
    );
    let native = use_avx10_1()
        && (execution_tier == test_execution_tier::LIFTOFF || CpuFeatures::is_supported(CpuFeature::F16C));
    let mut check_lane = RunF16x8PminPmaxRawClosure { is_min, native };
    let check = RunF16x8PminPmaxRawClosure_2 { runner, memory: &raw mut memory, check_lane: &raw mut check_lane };
    let mut left: usize = 0;
    while left < rt::len(RUN_F16X8_PMIN_PMAX_RAW_INPUTS.p()) {
        let mut right: usize = 0;
        while right < rt::len(RUN_F16X8_PMIN_PMAX_RAW_INPUTS.p()) {
            for lane in 0..lanes {
                TestingModuleBuilder::write_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(lane as isize),
                    *(RUN_F16X8_PMIN_PMAX_RAW_INPUTS.p() as *const u16).add(left + lane as usize),
                );
                TestingModuleBuilder::write_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset((lanes + lane) as isize),
                    *(RUN_F16X8_PMIN_PMAX_RAW_INPUTS.p() as *const u16)
                        .add((right + (3 * lane) as usize) % rt::len(RUN_F16X8_PMIN_PMAX_RAW_INPUTS.p())),
                );
            }
            RunF16x8PminPmaxRawClosure_2::call(&raw const check);
            right += 1;
        }
        left += lanes as usize;
    }
    rt::local!(rng = RandomNumberGenerator::construct_with_seed((*V8_FLAGS.p()).random_seed.to_i32() as isize));
    for _ in 0..512i32 {
        for lane in 0..2i32 * 8 {
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::next_int_with_max(rng, 65536) as u16,
            );
        }
        RunF16x8PminPmaxRawClosure_2::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8PminPmaxRawClosure {
    pub is_min: bool,
    pub native: bool,
}

impl RunF16x8PminPmaxRawClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_bits: u16, rhs_bits: u16, actual: u16) {
        let lhs_value = fp16_ieee_to_fp32_value(lhs_bits);
        let rhs_value = fp16_ieee_to_fp32_value(rhs_bits);
        let select_rhs: bool = if (*this).is_min { rhs_value < lhs_value } else { lhs_value < rhs_value };
        let expected: u16 = if select_rhs { rhs_bits } else { lhs_bits };
        if (*this).native || !wasm_simd_utils::isnan(expected) {
            let _cmp = cmp_eq_impl(expected, actual);
            rt::check!(_cmp, v8_fatal, c"expected == actual");
            return;
        }
        check!(actual == expected || (actual & 0x7e00) == 0x7e00, c"actual == expected || (actual & 0x7e00) == 0x7e00");
        if is_canonical(expected) {
            check!(is_canonical(actual), c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8PminPmaxRawClosure_2 {
    pub runner: *mut WasmRunner_2<i32>,
    pub memory: *mut *mut u16,
    pub check_lane: *mut RunF16x8PminPmaxRawClosure,
}

impl RunF16x8PminPmaxRawClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        check_eq!(
            1,
            CommonWasmRunner_3::<i32>::call((*this).runner as *mut CommonWasmRunner_3<i32>),
            c"1 == runner.Call()"
        );
        let mut lane: i32 = 0;
        while lane < 8 {
            let read =
                RunF16x8PminPmaxRawClosure_3 { runner: (*this).runner, memory: (*this).memory, lane: &raw mut lane };
            let lhs_bits = RunF16x8PminPmaxRawClosure_3::call(&raw const read, 0);
            let rhs_bits = RunF16x8PminPmaxRawClosure_3::call(&raw const read, 1);
            RunF16x8PminPmaxRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                RunF16x8PminPmaxRawClosure_3::call(&raw const read, 2),
            );
            RunF16x8PminPmaxRawClosure::call(
                (*this).check_lane,
                rhs_bits,
                lhs_bits,
                RunF16x8PminPmaxRawClosure_3::call(&raw const read, 3),
            );
            RunF16x8PminPmaxRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                RunF16x8PminPmaxRawClosure_3::call(&raw const read, 4),
            );
            RunF16x8PminPmaxRawClosure::call(
                (*this).check_lane,
                rhs_bits,
                RunF16x8PminPmaxRawClosure_3::call(&raw const read, 2),
                RunF16x8PminPmaxRawClosure_3::call(&raw const read, 5),
            );
            RunF16x8PminPmaxRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                RunF16x8PminPmaxRawClosure_3::call(&raw const read, 6),
            );
            RunF16x8PminPmaxRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                RunF16x8PminPmaxRawClosure_3::call(&raw const read, 7),
            );
            let _cmp = cmp_eq_impl(lhs_bits, RunF16x8PminPmaxRawClosure_3::call(&raw const read, 8));
            rt::check!(_cmp, v8_fatal, c"lhs_bits == read(8)");
            let _cmp = cmp_eq_impl(rhs_bits, RunF16x8PminPmaxRawClosure_3::call(&raw const read, 9));
            rt::check!(_cmp, v8_fatal, c"rhs_bits == read(9)");
            RunF16x8PminPmaxRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                RunF16x8PminPmaxRawClosure_3::call(&raw const read, 10),
            );
            lane = lane.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8PminPmaxRawClosure_3 {
    pub runner: *mut WasmRunner_2<i32>,
    pub memory: *mut *mut u16,
    pub lane: *mut i32,
}

impl RunF16x8PminPmaxRawClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: i32) -> u16 {
        TestingModuleBuilder::read_memory::<u16>(
            WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
            (*(*this).memory).offset(slot.wrapping_mul(8).wrapping_add(*(*this).lane) as isize),
        )
    }
}

pub static RUN_F16X8_PMIN_PMAX_RAW_INPUTS: rt::Const<[u16; 32]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x0401, 0x8401, 0x3800, 0xb800, 0x3bff, 0xbbff, 0x3c00,
    0xbc00, 0x3c01, 0xbc01, 0x4000, 0xc000, 0x7bff, 0xfbff, 0x7c00, 0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00,
    0xfe00, 0x7e55, 0xfe55,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8PminRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8PminRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_pmin_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMIN_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_pmin_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMIN_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8PminRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8PminRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    888,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                888,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                888,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8PminRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8PminRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8PminRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_pmin_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8PminRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8PminRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_pmin_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMIN_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_pmin_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMIN_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8PminRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8PminRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    888,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                888,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                888,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8PminRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8PminRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8PminRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_pmin_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_pmin_raw(execution_tier: TestExecutionTier) {
    run_f16x8_pmin_pmax_raw(execution_tier, true);
}

impl RunWasmF16TestRunWasmLiftoffF16x8PminRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMIN_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8PminRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMIN_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8PminRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PminRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PminRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PminRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PminRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PminRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PminRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMIN_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8PminRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8PminRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8PminRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8PminRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8PminRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8PminRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PminRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PminRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PminRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PminRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PminRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PminRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMIN_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8PminRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8PminRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8PminRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8PminRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8PminRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_pmax_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMAX_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_pmax_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMAX_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8PmaxRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    892,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                892,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                892,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_pmax_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_pmax_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMAX_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_pmax_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMAX_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8PmaxRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    892,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                892,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                892,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_pmax_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_pmax_raw(execution_tier: TestExecutionTier) {
    run_f16x8_pmin_pmax_raw(execution_tier, false);
}

impl RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMAX_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMAX_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_PMAX_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8PmaxRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_PMAX_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8PmaxRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_f16x8_min_max_raw(execution_tier: TestExecutionTier, is_min: bool) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let lanes: i32 = 8;
    let mut memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (11i32 * 8) as u32,
        AddressType::I32,
    );
    let lhs = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let rhs = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let result = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let opcode: WasmOpcode = if is_min { EXPR_F16X8_MIN } else { EXPR_F16X8_MAX };
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                rhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                result,
                EXPR_I32_CONST as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                result,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (48 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (80 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((80i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                EXPR_LOCAL_GET as u8,
                result,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (96 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((96i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((96i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (112 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((112i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((112i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (128 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (144 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((144i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((144i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                rhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                (160 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((160i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((160i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_LOCAL_GET as u8,
                lhs,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                lhs,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 210] as *const u8,
            __size: 210,
        },
    );
    let mut check_lane = RunF16x8MinMaxRawClosure { is_min };
    let check = RunF16x8MinMaxRawClosure_2 { runner, memory: &raw mut memory, check_lane: &raw mut check_lane };
    let mut left: usize = 0;
    while left < rt::len(RUN_F16X8_MIN_MAX_RAW_INPUTS.p()) {
        let mut right: usize = 0;
        while right < rt::len(RUN_F16X8_MIN_MAX_RAW_INPUTS.p()) {
            for lane in 0..lanes {
                TestingModuleBuilder::write_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(lane as isize),
                    *(RUN_F16X8_MIN_MAX_RAW_INPUTS.p() as *const u16).add(left + lane as usize),
                );
                TestingModuleBuilder::write_memory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset((lanes + lane) as isize),
                    *(RUN_F16X8_MIN_MAX_RAW_INPUTS.p() as *const u16)
                        .add((right + (3 * lane) as usize) % rt::len(RUN_F16X8_MIN_MAX_RAW_INPUTS.p())),
                );
            }
            RunF16x8MinMaxRawClosure_2::call(&raw const check);
            right += 1;
        }
        left += lanes as usize;
    }
    rt::local!(rng = RandomNumberGenerator::construct_with_seed((*V8_FLAGS.p()).random_seed.to_i32() as isize));
    for _ in 0..512i32 {
        for lane in 0..2i32 * 8 {
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::next_int_with_max(rng, 65536) as u16,
            );
        }
        RunF16x8MinMaxRawClosure_2::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8MinMaxRawClosure {
    pub is_min: bool,
}

impl RunF16x8MinMaxRawClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_bits: u16, rhs_bits: u16, actual: u16) {
        let expected: u16 = if (*this).is_min { min_f16(lhs_bits, rhs_bits) } else { max_f16(lhs_bits, rhs_bits) };
        if !wasm_simd_utils::isnan(expected) {
            let _cmp = cmp_eq_impl(expected, actual);
            rt::check!(_cmp, v8_fatal, c"expected == actual");
            return;
        }
        check_eq!(0x7e00, (actual & 0x7e00) as i32, c"0x7e00 == actual & 0x7e00");
        if (!wasm_simd_utils::isnan(lhs_bits) || is_canonical(lhs_bits))
            && (!wasm_simd_utils::isnan(rhs_bits) || is_canonical(rhs_bits))
        {
            check!(is_canonical(actual), c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8MinMaxRawClosure_2 {
    pub runner: *mut WasmRunner_2<i32>,
    pub memory: *mut *mut u16,
    pub check_lane: *mut RunF16x8MinMaxRawClosure,
}

impl RunF16x8MinMaxRawClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        check_eq!(
            1,
            CommonWasmRunner_3::<i32>::call((*this).runner as *mut CommonWasmRunner_3<i32>),
            c"1 == runner.Call()"
        );
        let mut lane: i32 = 0;
        while lane < 8 {
            let read =
                RunF16x8MinMaxRawClosure_3 { runner: (*this).runner, memory: (*this).memory, lane: &raw mut lane };
            let lhs_bits = RunF16x8MinMaxRawClosure_3::call(&raw const read, 0);
            let rhs_bits = RunF16x8MinMaxRawClosure_3::call(&raw const read, 1);
            RunF16x8MinMaxRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                RunF16x8MinMaxRawClosure_3::call(&raw const read, 2),
            );
            RunF16x8MinMaxRawClosure::call(
                (*this).check_lane,
                rhs_bits,
                lhs_bits,
                RunF16x8MinMaxRawClosure_3::call(&raw const read, 3),
            );
            RunF16x8MinMaxRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                RunF16x8MinMaxRawClosure_3::call(&raw const read, 4),
            );
            RunF16x8MinMaxRawClosure::call(
                (*this).check_lane,
                rhs_bits,
                RunF16x8MinMaxRawClosure_3::call(&raw const read, 2),
                RunF16x8MinMaxRawClosure_3::call(&raw const read, 5),
            );
            RunF16x8MinMaxRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                RunF16x8MinMaxRawClosure_3::call(&raw const read, 6),
            );
            RunF16x8MinMaxRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                RunF16x8MinMaxRawClosure_3::call(&raw const read, 7),
            );
            let _cmp = cmp_eq_impl(lhs_bits, RunF16x8MinMaxRawClosure_3::call(&raw const read, 8));
            rt::check!(_cmp, v8_fatal, c"lhs_bits == read(8)");
            let _cmp = cmp_eq_impl(rhs_bits, RunF16x8MinMaxRawClosure_3::call(&raw const read, 9));
            rt::check!(_cmp, v8_fatal, c"rhs_bits == read(9)");
            RunF16x8MinMaxRawClosure::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                RunF16x8MinMaxRawClosure_3::call(&raw const read, 10),
            );
            lane = lane.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8MinMaxRawClosure_3 {
    pub runner: *mut WasmRunner_2<i32>,
    pub memory: *mut *mut u16,
    pub lane: *mut i32,
}

impl RunF16x8MinMaxRawClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: i32) -> u16 {
        TestingModuleBuilder::read_memory::<u16>(
            WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
            (*(*this).memory).offset(slot.wrapping_mul(8).wrapping_add(*(*this).lane) as isize),
        )
    }
}

pub static RUN_F16X8_MIN_MAX_RAW_INPUTS: rt::Const<[u16; 32]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x0401, 0x8401, 0x3800, 0xb800, 0x3bff, 0xbbff, 0x3c00,
    0xbc00, 0x3c01, 0xbc01, 0x4000, 0xc000, 0x7bff, 0xfbff, 0x7c00, 0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00,
    0xfe00, 0x7fff, 0xffff,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8MinRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8MinRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_min_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MIN_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_min_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MIN_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MinRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8MinRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    995,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                995,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                995,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MinRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8MinRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8MinRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_min_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8MinRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8MinRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_min_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MIN_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_min_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MIN_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MinRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8MinRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    995,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                995,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                995,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MinRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8MinRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8MinRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_min_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_min_raw(execution_tier: TestExecutionTier) { run_f16x8_min_max_raw(execution_tier, true); }

impl RunWasmF16TestRunWasmLiftoffF16x8MinRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MIN_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8MinRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MIN_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8MinRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MinRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MinRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MinRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MinRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MinRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MinRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MIN_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8MinRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8MinRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8MinRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8MinRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8MinRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8MinRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MinRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MinRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MinRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MinRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MinRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MinRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MIN_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8MinRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8MinRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8MinRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8MinRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8MinRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_max_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MAX_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_max_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MAX_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MaxRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8MaxRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    999,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                999,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                999,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8MaxRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_max_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_max_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MAX_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_max_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MAX_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MaxRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8MaxRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    999,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                999,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                999,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8MaxRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_max_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_max_raw(execution_tier: TestExecutionTier) {
    run_f16x8_min_max_raw(execution_tier, false);
}

impl RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MAX_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MAX_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8MaxRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_MAX_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8MaxRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8MaxRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8MaxRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8MaxRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_MAX_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8MaxRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8MaxRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8MaxRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_convert_i16x8(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_CONVERT_I16X8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_convert_i16x8_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_CONVERT_I16X8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8ConvertI16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1003,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1003,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1003,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_convert_i16x8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_convert_i16x8(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_CONVERT_I16X8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_convert_i16x8_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_CONVERT_I16X8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8ConvertI16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1003,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1003,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1003,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_convert_i16x8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_convert_i16x8(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunner::<i32, i32>::construct(execution_tier));
    // Create two output vectors to hold signed and unsigned results.
    let g0 =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    let g1 =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test value, perform conversions, and write the results.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_S_CONVERT_I16X8) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_S_CONVERT_I16X8) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                temp1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_U_CONVERT_I16X8) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_U_CONVERT_I16X8) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 23] as *const u8,
            __size: 23,
        },
    );
    let range = ValueHelper::int16_vector();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x as i32);
        let expected_signed = fp16_ieee_from_fp32_value(x as f32);
        let expected_unsigned = fp16_ieee_from_fp32_value(x as u16 as f32);
        let actual0 = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g0,
        ));
        let actual1 = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g1,
        ));
        for i in 0..8i32 {
            let _cmp = cmp_eq_impl(
                expected_signed,
                unsigned_i16(*array::<i16, 8>::index(&mut Simd128::to_i16x8(&raw const actual0), i as usize)),
            );
            rt::check!(_cmp, v8_fatal, c"expected_signed == base::bits::Unsigned(actual0.to_i16x8()[i])");
            let _cmp = cmp_eq_impl_14::<u16, i16>(
                expected_unsigned,
                lane_3!(&mut Simd128::to_i16x8(&raw const actual1), i as usize),
            );
            rt::check!(_cmp, v8_fatal, c"expected_unsigned == actual1.to_i16x8()[i]");
        }
    }
}

impl RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_CONVERT_I16X8_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_CONVERT_I16X8_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_CONVERT_I16X8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8TestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8ConvertI16x8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_CONVERT_I16X8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8TestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8ConvertI16x8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn convert_to_int(f16: u16, unsigned_result: bool) -> i16 {
    let f32_ = fp16_ieee_to_fp32_value(f16);
    if isnan(f32_) {
        return 0;
    }
    if unsigned_result {
        if f32_ > MAX_UINT16 as f32 {
            return MAX_UINT16 as i16;
        }
        if f32_ < 0.0 {
            return 0;
        }
        rt::f32_to_u16(f32_) as i16
    } else {
        if f32_ > MAX_INT16 as f32 {
            return MAX_INT16 as i16;
        }
        if f32_ < MIN_INT16 as f32 {
            return MIN_INT16 as i16;
        }
        rt::f32_to_i16(f32_)
    }
}

/// Tests both signed and unsigned conversion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Tests both signed and unsigned conversion.
        run_wasm_i16x8_convert_f16x8(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_I16X8_CONVERT_F16X8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_i16x8_convert_f16x8_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_I16X8_CONVERT_F16X8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I16x8ConvertF16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1048,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1048,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1048,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test>::new_run_wasm_f16_test_run_wasm_liftoff_i16x8_convert_f16x8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Tests both signed and unsigned conversion.
        run_wasm_i16x8_convert_f16x8(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_I16X8_CONVERT_F16X8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_i16x8_convert_f16x8_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_I16X8_CONVERT_F16X8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I16x8ConvertF16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1048,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1048,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1048,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test>::new_run_wasm_f16_test_run_wasm_turbofan_i16x8_convert_f16x8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i16x8_convert_f16x8(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunner::<i32, f32>::construct(execution_tier));
    // Create two output vectors to hold signed and unsigned results.
    let g0 =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    let g1 =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test value, perform conversions, and write the results.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_S_CONVERT_F16X8) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_S_CONVERT_F16X8) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                temp1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_U_CONVERT_F16X8) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_U_CONVERT_F16X8) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 23] as *const u8,
            __size: 23,
        },
    );
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f32>(x) {
            continue;
        }
        CommonWasmRunner::<i32, f32>::call(r as *mut CommonWasmRunner<i32, f32>, x);
        let expected_signed = convert_to_int(fp16_ieee_from_fp32_value(x), false);
        let expected_unsigned = convert_to_int(fp16_ieee_from_fp32_value(x), true) as u16;
        let actual0 = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g0,
        ));
        let actual1 = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g1,
        ));
        for i in 0..8i32 {
            let _cmp =
                cmp_eq_impl_i16(expected_signed, lane_3!(&mut Simd128::to_i16x8(&raw const actual0), i as usize));
            rt::check!(_cmp, v8_fatal, c"expected_signed == actual0.to_i16x8()[i]");
            let _cmp = cmp_eq_impl(
                expected_unsigned,
                unsigned_i16(*array::<i16, 8>::index(&mut Simd128::to_i16x8(&raw const actual1), i as usize)),
            );
            rt::check!(_cmp, v8_fatal, c"expected_unsigned == base::bits::Unsigned(actual1.to_i16x8()[i])");
        }
    }
}

impl RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_I16X8_CONVERT_F16X8_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Tests both signed and unsigned conversion.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_I16X8_CONVERT_F16X8_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests both signed and unsigned conversion.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_I16X8_CONVERT_F16X8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8TestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffI16x8ConvertF16x8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_I16X8_CONVERT_F16X8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8TestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanI16x8ConvertF16x8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_demote_f32x4_zero(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DEMOTE_F32X4_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_demote_f32x4_zero_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DEMOTE_F32X4_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8DemoteF32x4Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1079,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1079,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1079,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_demote_f32x4_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_demote_f32x4_zero(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DEMOTE_F32X4_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_demote_f32x4_zero_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DEMOTE_F32X4_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8DemoteF32x4Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1079,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1079,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1079,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_demote_f32x4_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_demote_f32x4_zero(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunner::<i32, f32>::construct(execution_tier));
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_DEMOTE_F32X4_ZERO) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_DEMOTE_F32X4_ZERO) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunner::<i32, f32>::call(r as *mut CommonWasmRunner<i32, f32>, x);
        let expected = fp16_ieee_from_fp32_value(x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..4i32 {
            let actual_lane = *array::<i16, 8>::index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            check_float16_lane_result(x, x, expected, actual_lane, true);
        }
        for i in 4..8i32 {
            let actual_lane = *array::<i16, 8>::index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            check_float16_lane_result(x, x, 0, actual_lane, true);
        }
    }
}

impl RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DEMOTE_F32X4_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DEMOTE_F32X4_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest),
    pub setup:
        unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DEMOTE_F32X4_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8DemoteF32x4ZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest),
    pub setup:
        unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DEMOTE_F32X4_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8DemoteF32x4ZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_demote_f64x2_zero(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DEMOTE_F64X2_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_demote_f64x2_zero_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DEMOTE_F64X2_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8DemoteF64x2Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1103,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1103,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1103,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_demote_f64x2_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_demote_f64x2_zero(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DEMOTE_F64X2_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_demote_f64x2_zero_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DEMOTE_F64X2_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8DemoteF64x2Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1103,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1103,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1103,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_demote_f64x2_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_demote_f64x2_zero(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunner::<i32, f64>::construct(execution_tier));
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_DEMOTE_F64X2_ZERO) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_DEMOTE_F64X2_ZERO) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    let range = ValueHelper::float64_vector();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunner::<i32, f64>::call(r as *mut CommonWasmRunner<i32, f64>, x);
        let expected = double_to_float16(x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..2i32 {
            let actual_lane = *array::<i16, 8>::index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            check_float16_lane_result(x as f32, x as f32, expected, actual_lane, true);
        }
        for i in 2..8i32 {
            let actual_lane = *array::<i16, 8>::index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            check_float16_lane_result(x as f32, x as f32, 0, actual_lane, true);
        }
    }
}

impl RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DEMOTE_F64X2_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DEMOTE_F64X2_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest),
    pub setup:
        unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_DEMOTE_F64X2_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8DemoteF64x2ZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest),
    pub setup:
        unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_DEMOTE_F64X2_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8DemoteF64x2ZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32x4_promote_low_f16x8(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F32X4_PROMOTE_LOW_F16X8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f32x4_promote_low_f16x8_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F32X4_PROMOTE_LOW_F16X8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F32x4PromoteLowF16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1127,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1127,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1127,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test>::new_run_wasm_f16_test_run_wasm_liftoff_f32x4_promote_low_f16x8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32x4_promote_low_f16x8(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F32X4_PROMOTE_LOW_F16X8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f32x4_promote_low_f16x8_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F32X4_PROMOTE_LOW_F16X8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F32x4PromoteLowF16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1127,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1127,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1127,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test>::new_run_wasm_f16_test_run_wasm_turbofan_f32x4_promote_low_f16x8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f32x4_promote_low_f16x8(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunner::<i32, f32>::construct(execution_tier));
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_PROMOTE_LOW_F16X8) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_PROMOTE_LOW_F16X8) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunner::<i32, f32>::call(r as *mut CommonWasmRunner<i32, f32>, x);
        let expected = fp16_ieee_to_fp32_value(fp16_ieee_from_fp32_value(x));
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..4i32 {
            let actual_lane = *array::<f32, 4>::index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
            check_float_result(x, x, expected, actual_lane, true);
        }
    }
}

impl RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F32X4_PROMOTE_LOW_F16X8_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F32X4_PROMOTE_LOW_F16X8_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test),
    pub setup:
        unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F32X4_PROMOTE_LOW_F16X8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8TestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF32x4PromoteLowF16x8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test),
    pub setup:
        unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F32X4_PROMOTE_LOW_F16X8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8TestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF32x4PromoteLowF16x8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// A binary16 product has at most 22 significant bits. Binary64 retains the
/// product and any addend capable of affecting binary16 rounding, including
/// perturbations of a halfway product. Convert directly to half: going through
/// float can erase those perturbations and introduce double rounding.
pub unsafe fn fma_f16(a: u16, b: u16, c: u16, negate: bool, through_float: bool) -> u16 {
    let mut lhs = fp16_ieee_to_fp32_value(a) as f64;
    let rhs = fp16_ieee_to_fp32_value(b) as f64;
    let acc = fp16_ieee_to_fp32_value(c) as f64;
    if negate {
        lhs = -lhs;
    }
    if through_float {
        return fp16_ieee_from_fp32_value(fma(lhs as f32, rhs as f32, acc as f32));
    }
    double_to_float16(rt::math::fma(lhs, rhs, acc))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestF16x8FmaReferenceTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestF16x8FmaReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([bool; 2]);
            *(&raw mut t as *mut bool) = false;
            *(&raw mut t as *mut bool).add(1) = true;
            let range = initializer_list::<bool> { __begin: &raw mut t as *const bool, __size: 2 };
            for negate in rt::values(range.begin(), range.end()) {
                let sign = if negate { 0x8000i32 } else { 0i32 } as u16;
                // A tiny addend changes which side of a half-way product is rounded.
                let _cmp = cmp_eq_impl_i32_3(0x3e01, fma_f16(0x3e00 ^ sign, 0x3c01, 0x8001, negate, false));
                rt::check!(_cmp, v8_fatal, c"0x3e01 == FmaF16(0x3e00 ^ sign, 0x3c01, 0x8001, negate)");
                let _cmp = cmp_eq_impl_i32_3(0x3e02, fma_f16(0x3e00 ^ sign, 0x3c01, 0x8001, negate, true));
                rt::check!(_cmp, v8_fatal, c"0x3e02 == FmaF16(0x3e00 ^ sign, 0x3c01, 0x8001, negate, true)");
                let _cmp = cmp_eq_impl_i32_3(0x3e05, fma_f16(0x3e00 ^ sign, 0x3c03, 1, negate, false));
                rt::check!(_cmp, v8_fatal, c"0x3e05 == FmaF16(0x3e00 ^ sign, 0x3c03, 0x0001, negate)");
                let _cmp = cmp_eq_impl_i32_3(0x3e04, fma_f16(0x3e00 ^ sign, 0x3c03, 1, negate, true));
                rt::check!(_cmp, v8_fatal, c"0x3e04 == FmaF16(0x3e00 ^ sign, 0x3c03, 0x0001, negate, true)");
                // (1 + 2^-10) * (1 - 2^-10) - 1 = -2^-20, not zero.
                let _cmp = cmp_eq_impl_i32_3(0x8010, fma_f16(0x3c01 ^ sign, 0x3bfe, 0xbc00, negate, false));
                rt::check!(_cmp, v8_fatal, c"0x8010 == FmaF16(0x3c01 ^ sign, 0x3bfe, 0xbc00, negate)");
                let _cmp = cmp_eq_impl_i32_3(0, fma_f16(0x3c00 ^ sign, 0x3c00, 0xbc00, negate, false));
                rt::check!(_cmp, v8_fatal, c"0x0000 == FmaF16(0x3c00 ^ sign, 0x3c00, 0xbc00, negate)");
                let _cmp = cmp_eq_impl_i32_3(0x8000, fma_f16(0x8000 ^ sign, 0x3c00, 0x8000, negate, false));
                rt::check!(_cmp, v8_fatal, c"0x8000 == FmaF16(0x8000 ^ sign, 0x3c00, 0x8000, negate)");
                let _cmp = cmp_eq_impl_i32_3(0, fma_f16(1 ^ sign, 0x3800, 0, negate, false));
                rt::check!(_cmp, v8_fatal, c"0x0000 == FmaF16(0x0001 ^ sign, 0x3800, 0x0000, negate)");
                let _cmp = cmp_eq_impl_i32_3(2, fma_f16(3 ^ sign, 0x3800, 0, negate, false));
                rt::check!(_cmp, v8_fatal, c"0x0002 == FmaF16(0x0003 ^ sign, 0x3800, 0x0000, negate)");
            }
        }
    }
}

pub static RUN_WASM_F16_TEST_F16X8_FMA_REFERENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_f16x8_fma_reference_test_test_info() {
    *RUN_WASM_F16_TEST_F16X8_FMA_REFERENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestF16x8FmaReferenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"F16x8FmaReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1165,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1165,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1165,
            ),
            UniquePtrRunWasmF16TestF16x8FmaReferenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestF16x8FmaReferenceTest>>(TestFactoryImplVtable::<RunWasmF16TestF16x8FmaReferenceTest>::new_run_wasm_f16_test_f16x8_fma_reference_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16TestF16x8FmaReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_F16X8_FMA_REFERENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestF16x8FmaReferenceTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestF16x8FmaReferenceTest),
    pub delete: unsafe fn(*mut RunWasmF16TestF16x8FmaReferenceTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestF16x8FmaReferenceTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestF16x8FmaReferenceTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestF16x8FmaReferenceTest),
    pub setup: unsafe fn(*mut RunWasmF16TestF16x8FmaReferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_F16X8_FMA_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestF16x8FmaReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestF16x8FmaReferenceTestVtable {
        destroy: RunWasmF16TestF16x8FmaReferenceTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestF16x8FmaReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestF16x8FmaReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_f16x8_fma_raw(execution_tier: TestExecutionTier, negate: bool) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
    let lanes: i32 = 8;
    // Three inputs, thirteen FMA results, and three copies of the live inputs.
    let mut memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (19i32 * 8) as u32,
        AddressType::I32,
    );
    let a = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let b = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let c = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let result = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let opcode: WasmOpcode = if negate { EXPR_F16X8_QFMS } else { EXPR_F16X8_QFMA };
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                a,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                b,
                EXPR_I32_CONST as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                c,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                b,
                EXPR_LOCAL_GET as u8,
                c,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                result,
                EXPR_I32_CONST as u8,
                (48 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                result,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                c,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (80 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((80i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                b,
                EXPR_LOCAL_GET as u8,
                a,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (96 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((96i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((96i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                b,
                EXPR_LOCAL_GET as u8,
                b,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (112 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((112i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((112i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                a,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (128 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                b,
                EXPR_LOCAL_GET as u8,
                result,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (192 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((192i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((192i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((192i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((192i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                b,
                EXPR_LOCAL_GET as u8,
                c,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (208 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((208i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((208i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((208i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((208i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                c,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (224 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((224i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((224i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((224i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((224i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                b,
                EXPR_I32_CONST as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (144 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((144i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((144i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                a,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (160 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((160i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((160i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                b,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (176 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((176i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((176i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((176i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((176i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                c,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                (240 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((240i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((240i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((240i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((240i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                a,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                a,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((256i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((256i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((256i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((256i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                b,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                a,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                a,
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((272i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((272i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((272i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((272i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                b,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                a,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_LOCAL_SET as u8,
                a,
                EXPR_I32_CONST as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((288i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((288i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((288i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((288i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                a,
                EXPR_LOCAL_GET as u8,
                b,
                EXPR_LOCAL_GET as u8,
                b,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                b,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 418] as *const u8,
            __size: 418,
        },
    );
    let mut check_lane = RunF16x8FmaRawClosure { negate, execution_tier };
    let check = RunF16x8FmaRawClosure_2 { r, memory: &raw mut memory, check_lane: &raw mut check_lane };
    for lane in 0..lanes {
        for input in 0..3i32 {
            let mut bits = *((RUN_F16X8_FMA_RAW_ROUNDING.p() as *const [u16; 3]).offset(lane as isize) as *const u16)
                .offset(input as isize);
            if negate && input == 0 {
                bits ^= 0x8000;
            }
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.offset((input * lanes + lane) as isize),
                bits,
            );
        }
    }
    RunF16x8FmaRawClosure_2::call(&raw const check);
    for lhs in rt::values_in(RUN_F16X8_FMA_RAW_EDGES.p()) {
        for rhs in rt::values_in(RUN_F16X8_FMA_RAW_EDGES.p()) {
            let mut acc: usize = 0;
            while acc < rt::len(RUN_F16X8_FMA_RAW_EDGES.p()) {
                for lane in 0..lanes {
                    TestingModuleBuilder::write_memory::<u16>(
                        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                        memory.offset(lane as isize),
                        lhs,
                    );
                    TestingModuleBuilder::write_memory::<u16>(
                        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                        memory.offset((lanes + lane) as isize),
                        rhs,
                    );
                    TestingModuleBuilder::write_memory::<u16>(
                        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                        memory.offset((2 * 8 + lane) as isize),
                        *(RUN_F16X8_FMA_RAW_EDGES.p() as *const u16)
                            .add((acc + lane as usize) % rt::len(RUN_F16X8_FMA_RAW_EDGES.p())),
                    );
                }
                RunF16x8FmaRawClosure_2::call(&raw const check);
                acc += lanes as usize;
            }
        }
    }
    rt::local!(rng = RandomNumberGenerator::construct_with_seed(0xf16f00));
    for _ in 0..1024i32 {
        for lane in 0..3i32 * 8 {
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::next_int_with_max(rng, 65536) as u16,
            );
        }
        RunF16x8FmaRawClosure_2::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8FmaRawClosure {
    pub negate: bool,
    pub execution_tier: TestExecutionTier,
}

impl RunF16x8FmaRawClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: u16, rhs: u16, acc: u16, actual: u16) {
        let fused = fma_f16(lhs, rhs, acc, (*this).negate, false);
        let widened = fma_f16(lhs, rhs, acc, (*this).negate, true);
        if !wasm_simd_utils::isnan(fused) {
            // The proposal's native-half and FP32-widened lowerings can differ.
            // Keep both references separate; neither is an oracle for the other.

            let native = use_avx10_1()
                && ((*this).execution_tier == test_execution_tier::LIFTOFF
                    || CpuFeatures::is_supported(CpuFeature::F16C));
            let _cmp = cmp_eq_impl(if native { fused } else { widened }, actual);
            rt::check!(_cmp, v8_fatal, c"native ? fused : widened == actual");
            return;
        }
        check_eq!(0x7e00, (actual & 0x7e00) as i32, c"0x7e00 == actual & 0x7e00");
        if (!wasm_simd_utils::isnan(lhs) || is_canonical(lhs))
            && (!wasm_simd_utils::isnan(rhs) || is_canonical(rhs))
            && (!wasm_simd_utils::isnan(acc) || is_canonical(acc))
        {
            check!(is_canonical(actual), c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8FmaRawClosure_2 {
    pub r: *mut WasmRunner_2<i32>,
    pub memory: *mut *mut u16,
    pub check_lane: *mut RunF16x8FmaRawClosure,
}

impl RunF16x8FmaRawClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        check_eq!(1, CommonWasmRunner_3::<i32>::call((*this).r as *mut CommonWasmRunner_3<i32>), c"1 == r.Call()");
        let mut lane: i32 = 0;
        while lane < 8 {
            let read = RunF16x8FmaRawClosure_3 { r: (*this).r, memory: (*this).memory, lane: &raw mut lane };
            let lhs = RunF16x8FmaRawClosure_3::call(&raw const read, 0);
            let rhs = RunF16x8FmaRawClosure_3::call(&raw const read, 1);
            let acc = RunF16x8FmaRawClosure_3::call(&raw const read, 2);
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                rhs,
                acc,
                RunF16x8FmaRawClosure_3::call(&raw const read, 3),
            );
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                lhs,
                acc,
                RunF16x8FmaRawClosure_3::call(&raw const read, 4),
            );
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                rhs,
                lhs,
                RunF16x8FmaRawClosure_3::call(&raw const read, 5),
            );
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                rhs,
                rhs,
                RunF16x8FmaRawClosure_3::call(&raw const read, 6),
            );
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                lhs,
                lhs,
                RunF16x8FmaRawClosure_3::call(&raw const read, 7),
            );
            // Use the checked intermediate, including its actual NaN class.
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                rhs,
                RunF16x8FmaRawClosure_3::call(&raw const read, 3),
                RunF16x8FmaRawClosure_3::call(&raw const read, 8),
            );
            let _cmp = cmp_eq_impl(lhs, RunF16x8FmaRawClosure_3::call(&raw const read, 9));
            rt::check!(_cmp, v8_fatal, c"lhs == read(9)");
            let _cmp = cmp_eq_impl(rhs, RunF16x8FmaRawClosure_3::call(&raw const read, 10));
            rt::check!(_cmp, v8_fatal, c"rhs == read(10)");
            let _cmp = cmp_eq_impl(acc, RunF16x8FmaRawClosure_3::call(&raw const read, 11));
            rt::check!(_cmp, v8_fatal, c"acc == read(11)");
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                rhs,
                acc,
                RunF16x8FmaRawClosure_3::call(&raw const read, 12),
            );
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                rhs,
                acc,
                RunF16x8FmaRawClosure_3::call(&raw const read, 13),
            );
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                rhs,
                acc,
                RunF16x8FmaRawClosure_3::call(&raw const read, 14),
            );
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                lhs,
                lhs,
                RunF16x8FmaRawClosure_3::call(&raw const read, 15),
            );
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                lhs,
                rhs,
                RunF16x8FmaRawClosure_3::call(&raw const read, 16),
            );
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                rhs,
                lhs,
                RunF16x8FmaRawClosure_3::call(&raw const read, 17),
            );
            RunF16x8FmaRawClosure::call(
                (*this).check_lane,
                lhs,
                rhs,
                rhs,
                RunF16x8FmaRawClosure_3::call(&raw const read, 18),
            );
            lane = lane.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8FmaRawClosure_3 {
    pub r: *mut WasmRunner_2<i32>,
    pub memory: *mut *mut u16,
    pub lane: *mut i32,
}

impl RunF16x8FmaRawClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: i32) -> u16 {
        TestingModuleBuilder::read_memory::<u16>(
            WasmRunnerBase::builder((*this).r as *mut WasmRunnerBase),
            (*(*this).memory).offset(slot.wrapping_mul(8).wrapping_add(*(*this).lane) as isize),
        )
    }
}

pub static RUN_F16X8_FMA_RAW_ROUNDING: rt::Const<[[u16; 3]; 8]> = rt::Const::new([
    [0x3e00, 0x3c01, 0x8001],
    [0x3e00, 0x3c03, 1],
    [0x3c01, 0x3bfe, 0xbc00],
    [0x7bff, 0x4000, 0xfbff],
    [1, 0x3800, 0],
    [3, 0x3800, 0],
    [0x8000, 0x3c00, 0x8000],
    [0x3c00, 0x3c00, 0xbc00],
]);

pub static RUN_F16X8_FMA_RAW_EDGES: rt::Const<[u16; 30]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x3800, 0xb800, 0x3bff, 0x3c00, 0xbc00, 0x3c01, 0x4000,
    0xc000, 0x7bff, 0xfbff, 0x7c00, 0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00, 0xfe00, 0x7e55, 0xfe55, 0x7fff,
    0xffff,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_qfma_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMA_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_qfma_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMA_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8QfmaRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1354,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1354,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1354,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_qfma_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_qfma_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMA_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_qfma_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMA_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8QfmaRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1354,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1354,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1354,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_qfma_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_qfma_raw(execution_tier: TestExecutionTier) { run_f16x8_fma_raw(execution_tier, false); }

impl RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMA_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMA_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMA_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8QfmaRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMA_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8QfmaRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_qfms_raw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMS_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_qfms_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMS_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8QfmsRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1355,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1355,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1355,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_qfms_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_qfms_raw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMS_RAW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_qfms_raw_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMS_RAW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8QfmsRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1355,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1355,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1355,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_qfms_raw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_qfms_raw(execution_tier: TestExecutionTier) { run_f16x8_fma_raw(execution_tier, true); }

impl RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMS_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMS_RAW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMS_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8QfmsRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMS_RAW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8QfmsRawTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FMOperation {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub fused_result: f32,
}

pub const LARGE_N: f32 = 1e04;

pub const FINF: f32 = f32::INFINITY;

pub const Q_NAN: f32 = f32::NAN;

/// Fused Multiply-Add performs a * b + c.
pub static QFMA_ARRAY: rt::Global<[FMOperation; 5]> = rt::Global::new([
    FMOperation { a: 2.0, b: 3.0, c: 1.0, fused_result: 7.0 },
    FMOperation { a: LARGE_N, b: LARGE_N, c: f32::NEG_INFINITY, fused_result: f32::NEG_INFINITY },
    FMOperation { a: -1e04, b: LARGE_N, c: FINF, fused_result: FINF },
    FMOperation { a: 2.0, b: 3.0, c: Q_NAN, fused_result: Q_NAN },
    FMOperation { a: 2.0, b: 3.0, c: f32::from_bits(0xFFC00000), fused_result: Q_NAN },
]);

pub unsafe fn qfma_vector() -> ConstVector<FMOperation> {
    array_vector::<FMOperation, 5>(QFMA_ARRAY.p()).to_fm_operation_vector()
}

/// Fused Multiply-Subtract performs -(a * b) + c.
pub static QFMS_ARRAY: rt::Global<[FMOperation; 5]> = rt::Global::new([
    FMOperation { a: 2.0, b: 3.0, c: 1.0, fused_result: -5.0 },
    FMOperation { a: LARGE_N, b: LARGE_N, c: FINF, fused_result: FINF },
    FMOperation { a: -1e04, b: LARGE_N, c: f32::NEG_INFINITY, fused_result: f32::NEG_INFINITY },
    FMOperation { a: 2.0, b: 3.0, c: Q_NAN, fused_result: Q_NAN },
    FMOperation { a: 2.0, b: 3.0, c: f32::from_bits(0xFFC00000), fused_result: Q_NAN },
]);

pub unsafe fn qfms_vector() -> ConstVector<FMOperation> {
    array_vector::<FMOperation, 5>(QFMS_ARRAY.p()).to_fm_operation_vector()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8QfmaTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8QfmaTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_qfma(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMA_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_qfma_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8QfmaTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Qfma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1404,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1404,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1404,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8QfmaTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8QfmaTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8QfmaTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_qfma_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8QfmaTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8QfmaTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_qfma(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMA_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_qfma_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8QfmaTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Qfma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1404,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1404,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1404,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8QfmaTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8QfmaTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8QfmaTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_qfma_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_qfma(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunnerF32F32I32::construct(execution_tier));
    // Set up global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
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
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                value3,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_QFMA) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_QFMA) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 22] as *const u8,
            __size: 22,
        },
    );
    let range = qfma_vector();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunnerF32F32I32::call(r as *mut CommonWasmRunnerF32F32I32, x.a, x.b, x.c);
        let expected = fp16_ieee_from_fp32_value(x.fused_result);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..8i32 {
            let actual_lane = *array::<i16, 8>::index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            // exact
            check_float16_lane_result_f32(x.a, x.b, x.c, expected, actual_lane, true);
        }
    }
}

impl RunWasmF16TestRunWasmLiftoffF16x8QfmaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8QfmaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8QfmaTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmaTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmaTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmaTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmaTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmaTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8QfmaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8QfmaTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8QfmaTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8QfmaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8QfmaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8QfmaTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmaTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmaTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmaTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmaTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmaTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8QfmaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8QfmaTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8QfmaTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8QfmaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8QfmaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8QfmsTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmLiftoffF16x8QfmsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_qfms(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_liftoff_f16x8_qfms_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmLiftoffF16x8QfmsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F16x8Qfms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1428,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1428,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1428,
            ),
            UniquePtrRunWasmF16TestRunWasmLiftoffF16x8QfmsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmLiftoffF16x8QfmsTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmLiftoffF16x8QfmsTest>::new_run_wasm_f16_test_run_wasm_liftoff_f16x8_qfms_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8QfmsTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmF16TestRunWasmTurbofanF16x8QfmsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f16x8_qfms(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_f16_test_run_wasm_turbofan_f16x8_qfms_test_test_info() {
    *RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmF16TestRunWasmTurbofanF16x8QfmsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F16x8Qfms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1428,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1428,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1428,
            ),
            UniquePtrRunWasmF16TestRunWasmTurbofanF16x8QfmsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmF16TestRunWasmTurbofanF16x8QfmsTest>>(TestFactoryImplVtable::<RunWasmF16TestRunWasmTurbofanF16x8QfmsTest>::new_run_wasm_f16_test_run_wasm_turbofan_f16x8_qfms_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f16x8_qfms(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_fp16, true);
    rt::object!(r = WasmRunnerF32F32I32::construct(execution_tier));
    // Set up global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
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
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                value3,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_QFMS) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_QFMS) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 22] as *const u8,
            __size: 22,
        },
    );
    let range = qfms_vector();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunnerF32F32I32::call(r as *mut CommonWasmRunnerF32F32I32, x.a, x.b, x.c);
        let expected = fp16_ieee_from_fp32_value(x.fused_result);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..8i32 {
            let actual_lane = *array::<i16, 8>::index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            // exact
            check_float16_lane_result_f32(x.a, x.b, x.c, expected, actual_lane, true);
        }
    }
}

impl RunWasmF16TestRunWasmLiftoffF16x8QfmsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmF16TestRunWasmTurbofanF16x8QfmsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmLiftoffF16x8QfmsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmsTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmsTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmsTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmsTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmsTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmLiftoffF16x8QfmsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_LIFTOFF_F16X8_QFMS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmLiftoffF16x8QfmsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmLiftoffF16x8QfmsTestVtable {
        destroy: RunWasmF16TestRunWasmLiftoffF16x8QfmsTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmLiftoffF16x8QfmsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmLiftoffF16x8QfmsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16TestRunWasmTurbofanF16x8QfmsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmsTest),
    pub delete: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmsTest),
    pub set_up: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmsTest),
    pub tear_down: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmsTest),
    pub test_body: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmsTest),
    pub setup: unsafe fn(*mut RunWasmF16TestRunWasmTurbofanF16x8QfmsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_F16_TEST_RUN_WASM_TURBOFAN_F16X8_QFMS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16TestRunWasmTurbofanF16x8QfmsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16TestRunWasmTurbofanF16x8QfmsTestVtable {
        destroy: RunWasmF16TestRunWasmTurbofanF16x8QfmsTest::destroy,
        delete: |p0| unsafe {
            RunWasmF16TestRunWasmTurbofanF16x8QfmsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmF16TestRunWasmTurbofanF16x8QfmsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
