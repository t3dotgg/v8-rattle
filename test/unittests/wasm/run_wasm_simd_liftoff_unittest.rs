// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// This file contains tests that run only on Liftoff, and each test verifies
// that the code was compiled by Liftoff. The default behavior is that each
// function is first attempted to be compiled by Liftoff, and if it fails, fall
// back to TurboFan. However we want to enforce that Liftoff is the tier that
// compiles these functions, in order to verify correctness of SIMD
// implementation in Liftoff.
//
// From test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc

use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrRunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest,
    UniquePtrRunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest, UniquePtrRunWasmSimdLiftoffTestI8x16ShuffleTest,
    UniquePtrRunWasmSimdLiftoffTestREGRESS1088273Test, UniquePtrRunWasmSimdLiftoffTestS128GlobalTest,
    UniquePtrRunWasmSimdLiftoffTestS128LocalTest, UniquePtrRunWasmSimdLiftoffTestS128ParamTest,
    UniquePtrRunWasmSimdLiftoffTestS128ReturnTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check_eq, v8_fatal};
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::signature::Signature;
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::logging::cmp_eq_impl_isize_i32;
use crate::src::wasm::value_type::{ValueType, WASM_I64, WASM_S128};
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_DROP, EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_I16X8_EXTRACT_LANE_U, EXPR_I32_CONST,
    EXPR_I64X2_MUL, EXPR_I64_CONST, EXPR_I8X16_SHUFFLE, EXPR_I8X16_SPLAT, EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_NOP,
    SIMD_PREFIX,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{extract_prefixed_opcode_bytes, lane, lane_2};
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_3, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_i8_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner_2};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestS128LocalTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSimdLiftoffTestS128LocalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = WasmRunner_2::<i32>::construct(test_execution_tier::LIFTOFF));
        let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 6] as *const u8,
                __size: 6,
            },
        );
        check_eq!(1, CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>), c"1 == r.Call()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmSimdLiftoffTestS128LocalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"S128Local".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                25,
            ),
            UniquePtrRunWasmSimdLiftoffTestS128LocalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmSimdLiftoffTestS128LocalTest>>(TestFactoryImplVtable::<RunWasmSimdLiftoffTestS128LocalTest>::new_run_wasm_simd_liftoff_test_s128_local_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTestS128LocalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_SIMD_LIFTOFF_TEST_S128_LOCAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestS128LocalTestVtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTestS128LocalTest),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTestS128LocalTest),
    pub set_up: unsafe fn(*mut RunWasmSimdLiftoffTestS128LocalTest),
    pub tear_down: unsafe fn(*mut RunWasmSimdLiftoffTestS128LocalTest),
    pub test_body: unsafe fn(*mut RunWasmSimdLiftoffTestS128LocalTest),
    pub setup: unsafe fn(*mut RunWasmSimdLiftoffTestS128LocalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_S128_LOCAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTestS128LocalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTestS128LocalTestVtable {
        destroy: RunWasmSimdLiftoffTestS128LocalTest::destroy,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTestS128LocalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSimdLiftoffTestS128LocalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestS128GlobalTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSimdLiftoffTestS128GlobalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = WasmRunner_2::<i32>::construct(test_execution_tier::LIFTOFF));
        let g0 = TestingModuleBuilder::add_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_S128.to_value_type(),
        );
        let g1 = TestingModuleBuilder::add_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_S128.to_value_type(),
        );
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_GLOBAL_GET as u8,
                    0,
                    EXPR_GLOBAL_SET as u8,
                    1,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 6] as *const u8,
                __size: 6,
            },
        );
        let expected: i32 = 0x1234;
        let mut g0_val = rt::room!(array<i32, 4>);
        for i in 0..4i32 {
            lane_2!(&raw mut g0_val, i as usize) = expected;
        }
        TestingModuleBuilder::write_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g0, {
            rt::local!(v = WasmValue::construct_from_simd128(Simd128::with_val_i32(g0_val)));
            *v
        });
        CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g1,
        ));
        for i in 0..4i32 {
            check_eq!(
                lane_2!(&mut Simd128::to_i32x4(&raw const actual), i as usize),
                expected,
                c"actual.to_i32x4()[i] == expected"
            );
        }
    }
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_S128_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_simd_liftoff_test_s128_global_test_test_info() {
    *RUN_WASM_SIMD_LIFTOFF_TEST_S128_GLOBAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmSimdLiftoffTestS128GlobalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"S128Global".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                32,
            ),
            UniquePtrRunWasmSimdLiftoffTestS128GlobalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmSimdLiftoffTestS128GlobalTest>>(TestFactoryImplVtable::<RunWasmSimdLiftoffTestS128GlobalTest>::new_run_wasm_simd_liftoff_test_s128_global_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTestS128GlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_SIMD_LIFTOFF_TEST_S128_GLOBAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestS128GlobalTestVtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTestS128GlobalTest),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTestS128GlobalTest),
    pub set_up: unsafe fn(*mut RunWasmSimdLiftoffTestS128GlobalTest),
    pub tear_down: unsafe fn(*mut RunWasmSimdLiftoffTestS128GlobalTest),
    pub test_body: unsafe fn(*mut RunWasmSimdLiftoffTestS128GlobalTest),
    pub setup: unsafe fn(*mut RunWasmSimdLiftoffTestS128GlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_S128_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTestS128GlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTestS128GlobalTestVtable {
        destroy: RunWasmSimdLiftoffTestS128GlobalTest::destroy,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTestS128GlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSimdLiftoffTestS128GlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestS128ParamTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSimdLiftoffTestS128ParamTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test how SIMD parameters in functions are processed. There is no easy way
        // to specify a SIMD value when initializing a WasmRunner, so we manually
        // add a new function with the right signature, and call it from main.
        rt::object!(r = WasmRunner_2::<i32>::construct(test_execution_tier::LIFTOFF));
        let sigs = rt::room!(TestSignatures);
        // We use a temp local to materialize a SIMD value, since at this point
        // Liftoff does not support any SIMD operations.
        let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
        let simd_func = WasmRunnerBase::new_function_function_sig(
            r as *mut WasmRunnerBase,
            TestSignatures::i_s(),
            std::ptr::null::<i8>(),
        );
        WasmFunctionCompiler::build(
            simd_func,
            initializer_list::<u8> {
                __begin: &[EXPR_I32_CONST as u8, 1 & (1u8 << 7).wrapping_sub(1)] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    EXPR_CALL_FUNCTION as u8,
                    WasmFunctionCompiler::function_index(simd_func) as u8,
                ] as *const [u8; 4] as *const u8,
                __size: 4,
            },
        );
        check_eq!(1, CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>), c"1 == r.Call()");
    }
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_S128_PARAM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_simd_liftoff_test_s128_param_test_test_info() {
    *RUN_WASM_SIMD_LIFTOFF_TEST_S128_PARAM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmSimdLiftoffTestS128ParamTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"S128Param".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                52,
            ),
            UniquePtrRunWasmSimdLiftoffTestS128ParamTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmSimdLiftoffTestS128ParamTest>>(TestFactoryImplVtable::<RunWasmSimdLiftoffTestS128ParamTest>::new_run_wasm_simd_liftoff_test_s128_param_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTestS128ParamTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_SIMD_LIFTOFF_TEST_S128_PARAM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestS128ParamTestVtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTestS128ParamTest),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTestS128ParamTest),
    pub set_up: unsafe fn(*mut RunWasmSimdLiftoffTestS128ParamTest),
    pub tear_down: unsafe fn(*mut RunWasmSimdLiftoffTestS128ParamTest),
    pub test_body: unsafe fn(*mut RunWasmSimdLiftoffTestS128ParamTest),
    pub setup: unsafe fn(*mut RunWasmSimdLiftoffTestS128ParamTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_S128_PARAM_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTestS128ParamTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTestS128ParamTestVtable {
        destroy: RunWasmSimdLiftoffTestS128ParamTest::destroy,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTestS128ParamTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSimdLiftoffTestS128ParamTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestS128ReturnTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSimdLiftoffTestS128ReturnTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test how functions returning SIMD values are processed.
        rt::object!(r = WasmRunner_2::<i32>::construct(test_execution_tier::LIFTOFF));
        let sigs = rt::room!(TestSignatures);
        let simd_func = WasmRunnerBase::new_function_function_sig(
            r as *mut WasmRunnerBase,
            TestSignatures::s_i(),
            std::ptr::null::<i8>(),
        );
        let temp1 = WasmFunctionCompiler::allocate_local(simd_func, WASM_S128.to_value_type());
        WasmFunctionCompiler::build(
            simd_func,
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, temp1] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_CALL_FUNCTION as u8,
                    WasmFunctionCompiler::function_index(simd_func) as u8,
                    EXPR_DROP as u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 7] as *const u8,
                __size: 7,
            },
        );
        check_eq!(1, CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>), c"1 == r.Call()");
    }
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_S128_RETURN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_simd_liftoff_test_s128_return_test_test_info() {
    *RUN_WASM_SIMD_LIFTOFF_TEST_S128_RETURN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmSimdLiftoffTestS128ReturnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"S128Return".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                70,
            ),
            UniquePtrRunWasmSimdLiftoffTestS128ReturnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmSimdLiftoffTestS128ReturnTest>>(TestFactoryImplVtable::<RunWasmSimdLiftoffTestS128ReturnTest>::new_run_wasm_simd_liftoff_test_s128_return_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTestS128ReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_SIMD_LIFTOFF_TEST_S128_RETURN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestS128ReturnTestVtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTestS128ReturnTest),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTestS128ReturnTest),
    pub set_up: unsafe fn(*mut RunWasmSimdLiftoffTestS128ReturnTest),
    pub tear_down: unsafe fn(*mut RunWasmSimdLiftoffTestS128ReturnTest),
    pub test_body: unsafe fn(*mut RunWasmSimdLiftoffTestS128ReturnTest),
    pub setup: unsafe fn(*mut RunWasmSimdLiftoffTestS128ReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_S128_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTestS128ReturnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTestS128ReturnTestVtable {
        destroy: RunWasmSimdLiftoffTestS128ReturnTest::destroy,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTestS128ReturnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSimdLiftoffTestS128ReturnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestREGRESS1088273Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSimdLiftoffTestREGRESS1088273Test {
    pub unsafe fn test_body(this: *mut Self) {
        // TODO(v8:9418): This is a regression test for Liftoff, translated from a
        // mjsunit test. We do not have i64x2_mul lowering yet, so this will cause a
        // crash on arch that don't support SIMD 128 and require lowering, thus
        // explicitly skip them.
        if !CpuFeatures::supports_simd128() {
            return;
        }
        rt::object!(r = WasmRunner_2::<i32>::construct(test_execution_tier::LIFTOFF));
        let sigs = rt::room!(TestSignatures);
        let simd_func = WasmRunnerBase::new_function_function_sig(
            r as *mut WasmRunnerBase,
            TestSignatures::s_i(),
            std::ptr::null::<i8>(),
        );
        let temp1 = WasmFunctionCompiler::allocate_local(simd_func, WASM_S128.to_value_type());
        WasmFunctionCompiler::build(
            simd_func,
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, temp1] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    (0x80 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((0x80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0x80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0x80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((0x80i32 >> 28) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_CONST as u8,
                    (0x92 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((0x92i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0x92i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0x92i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((0x92i32 >> 28) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I64X2_MUL) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I64X2_MUL) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I16X8_EXTRACT_LANE_U) as u8 & (1u8 << 7).wrapping_sub(1))
                        | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I16X8_EXTRACT_LANE_U) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                ] as *const [u8; 25] as *const u8,
                __size: 25,
            },
        );
        check_eq!(18688, CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>), c"18688 == r.Call()");
    }
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_REGRESS_1088273_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_simd_liftoff_test_regress_1088273_test_test_info() {
    *RUN_WASM_SIMD_LIFTOFF_TEST_REGRESS_1088273_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmSimdLiftoffTestREGRESS1088273Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"REGRESS_1088273".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                84,
            ),
            UniquePtrRunWasmSimdLiftoffTestREGRESS1088273Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmSimdLiftoffTestREGRESS1088273Test>>(TestFactoryImplVtable::<RunWasmSimdLiftoffTestREGRESS1088273Test>::new_run_wasm_simd_liftoff_test_regress_1088273_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTestREGRESS1088273Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_SIMD_LIFTOFF_TEST_REGRESS1088273_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestREGRESS1088273TestVtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTestREGRESS1088273Test),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTestREGRESS1088273Test),
    pub set_up: unsafe fn(*mut RunWasmSimdLiftoffTestREGRESS1088273Test),
    pub tear_down: unsafe fn(*mut RunWasmSimdLiftoffTestREGRESS1088273Test),
    pub test_body: unsafe fn(*mut RunWasmSimdLiftoffTestREGRESS1088273Test),
    pub setup: unsafe fn(*mut RunWasmSimdLiftoffTestREGRESS1088273Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_REGRESS1088273_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTestREGRESS1088273TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTestREGRESS1088273TestVtable {
        destroy: RunWasmSimdLiftoffTestREGRESS1088273Test::destroy,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTestREGRESS1088273Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSimdLiftoffTestREGRESS1088273Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// A test to exercise logic in Liftoff's implementation of shuffle. The
/// implementation in Liftoff is a bit more tricky due to shuffle requiring
/// adjacent registers in ARM/ARM64.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestI8x16ShuffleTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSimdLiftoffTestI8x16ShuffleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = WasmRunner_2::<i32>::construct(test_execution_tier::LIFTOFF));
        // Temps to use up registers and force non-adjacent registers for shuffle.
        let local0 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
        let local1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
        //  g0 and g1 are globals that hold input values for the shuffle,
        //  g0 contains byte array [0, 1, ... 15], g1 contains byte array [16, 17,
        //  ... 31]. They should never be overwritten - write only to output.
        let g0 = TestingModuleBuilder::add_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_S128.to_value_type(),
        );
        let g1 = TestingModuleBuilder::add_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_S128.to_value_type(),
        );
        rt::local!(g0_val, array<i8, 16>);
        rt::local!(g1_val, array<i8, 16>);
        for i in 0..16i32 {
            lane!(g0_val, i as usize) = i as i8;
            lane!(g1_val, i as usize) = (i + 16) as i8;
        }
        TestingModuleBuilder::write_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g0, {
            rt::local!(v = WasmValue::construct_from_simd128(Simd128::with_val_i8(*g0_val)));
            *v
        });
        TestingModuleBuilder::write_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g1, {
            rt::local!(v = WasmValue::construct_from_simd128(Simd128::with_val_i8(*g1_val)));
            *v
        });
        // Output global holding a WASM_S128.
        let output = TestingModuleBuilder::add_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_S128.to_value_type(),
        );
        // i8x16_shuffle(lhs, rhs, pattern) will take the last element of rhs and
        // place it into the last lane of lhs.
        let mut pattern = array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 31] };
        // Set up locals so shuffle is called with non-adjacent registers v2 and v0.
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_GLOBAL_GET as u8,
                    1u8,
                    /* local0 is in v0 */ EXPR_LOCAL_SET as u8,
                    local0,
                    EXPR_GLOBAL_GET as u8,
                    0u8,
                    /* local1 is in v1 */ EXPR_LOCAL_SET as u8,
                    local1,
                    /* global0 is in v2 */ EXPR_GLOBAL_GET as u8,
                    0u8,
                    /* local0 is in v0 */ EXPR_LOCAL_GET as u8,
                    local0,
                    EXPR_NOP as u8,
                    EXPR_NOP as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    *array::<u8, 16>::index(&raw mut pattern, 0),
                    *array::<u8, 16>::index(&raw mut pattern, 1),
                    *array::<u8, 16>::index(&raw mut pattern, 2),
                    *array::<u8, 16>::index(&raw mut pattern, 3),
                    *array::<u8, 16>::index(&raw mut pattern, 4),
                    *array::<u8, 16>::index(&raw mut pattern, 5),
                    *array::<u8, 16>::index(&raw mut pattern, 6),
                    *array::<u8, 16>::index(&raw mut pattern, 7),
                    *array::<u8, 16>::index(&raw mut pattern, 8),
                    *array::<u8, 16>::index(&raw mut pattern, 9),
                    *array::<u8, 16>::index(&raw mut pattern, 10),
                    *array::<u8, 16>::index(&raw mut pattern, 11),
                    *array::<u8, 16>::index(&raw mut pattern, 12),
                    *array::<u8, 16>::index(&raw mut pattern, 13),
                    *array::<u8, 16>::index(&raw mut pattern, 14),
                    *array::<u8, 16>::index(&raw mut pattern, 15),
                    EXPR_GLOBAL_SET as u8,
                    2u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 37] as *const u8,
                __size: 37,
            },
        );
        CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>);
        // The shuffle pattern only changes the last element.
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            output,
        ));
        for i in 0..15i32 {
            let _cmp = cmp_eq_impl_i8_i32(i, lane!(&mut Simd128::to_i8x16(&raw const actual), i as usize));
            rt::check!(_cmp, v8_fatal, c"i == actual.to_i8x16()[i]");
        }
        let _cmp = cmp_eq_impl_i8_i32(31, lane!(&mut Simd128::to_i8x16(&raw const actual), 15));
        rt::check!(_cmp, v8_fatal, c"31 == actual.to_i8x16()[15]");
    }
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_I8X16_SHUFFLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_simd_liftoff_test_i8x16_shuffle_test_test_info() {
    *RUN_WASM_SIMD_LIFTOFF_TEST_I8X16_SHUFFLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmSimdLiftoffTestI8x16ShuffleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I8x16Shuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                106,
            ),
            UniquePtrRunWasmSimdLiftoffTestI8x16ShuffleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmSimdLiftoffTestI8x16ShuffleTest>>(TestFactoryImplVtable::<RunWasmSimdLiftoffTestI8x16ShuffleTest>::new_run_wasm_simd_liftoff_test_i8x16_shuffle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTestI8x16ShuffleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_SIMD_LIFTOFF_TEST_I8X16_SHUFFLE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // A test to exercise logic in Liftoff's implementation of shuffle. The
        // implementation in Liftoff is a bit more tricky due to shuffle requiring
        // adjacent registers in ARM/ARM64.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestI8x16ShuffleTestVtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTestI8x16ShuffleTest),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTestI8x16ShuffleTest),
    pub set_up: unsafe fn(*mut RunWasmSimdLiftoffTestI8x16ShuffleTest),
    pub tear_down: unsafe fn(*mut RunWasmSimdLiftoffTestI8x16ShuffleTest),
    pub test_body: unsafe fn(*mut RunWasmSimdLiftoffTestI8x16ShuffleTest),
    pub setup: unsafe fn(*mut RunWasmSimdLiftoffTestI8x16ShuffleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_I8X16_SHUFFLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTestI8x16ShuffleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTestI8x16ShuffleTestVtable {
        destroy: RunWasmSimdLiftoffTestI8x16ShuffleTest::destroy,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTestI8x16ShuffleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSimdLiftoffTestI8x16ShuffleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Exercise logic in Liftoff's implementation of shuffle when inputs to the
/// shuffle are the same register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = WasmRunner_2::<i32>::construct(test_execution_tier::LIFTOFF));
        let local0 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
        let g0 = TestingModuleBuilder::add_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_S128.to_value_type(),
        );
        rt::local!(g0_val, array<i8, 16>);
        for i in 0..16i32 {
            lane!(g0_val, i as usize) = i as i8;
        }
        TestingModuleBuilder::write_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g0, {
            rt::local!(v = WasmValue::construct_from_simd128(Simd128::with_val_i8(*g0_val)));
            *v
        });
        let output = TestingModuleBuilder::add_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_S128.to_value_type(),
        );
        // This pattern reverses first operand. 31 should select the last lane of
        // the second operand, but since the operands are the same, the effect is that
        // the first operand is reversed.
        let mut pattern = array::<u8, 16> { __elems: [31, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0] };
        // Set up locals so shuffle is called with non-adjacent registers v2 and v0.
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_GLOBAL_GET as u8,
                    0u8,
                    EXPR_LOCAL_SET as u8,
                    local0,
                    EXPR_LOCAL_GET as u8,
                    local0,
                    EXPR_LOCAL_GET as u8,
                    local0,
                    EXPR_NOP as u8,
                    EXPR_NOP as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    *array::<u8, 16>::index(&raw mut pattern, 0),
                    *array::<u8, 16>::index(&raw mut pattern, 1),
                    *array::<u8, 16>::index(&raw mut pattern, 2),
                    *array::<u8, 16>::index(&raw mut pattern, 3),
                    *array::<u8, 16>::index(&raw mut pattern, 4),
                    *array::<u8, 16>::index(&raw mut pattern, 5),
                    *array::<u8, 16>::index(&raw mut pattern, 6),
                    *array::<u8, 16>::index(&raw mut pattern, 7),
                    *array::<u8, 16>::index(&raw mut pattern, 8),
                    *array::<u8, 16>::index(&raw mut pattern, 9),
                    *array::<u8, 16>::index(&raw mut pattern, 10),
                    *array::<u8, 16>::index(&raw mut pattern, 11),
                    *array::<u8, 16>::index(&raw mut pattern, 12),
                    *array::<u8, 16>::index(&raw mut pattern, 13),
                    *array::<u8, 16>::index(&raw mut pattern, 14),
                    *array::<u8, 16>::index(&raw mut pattern, 15),
                    EXPR_GLOBAL_SET as u8,
                    1u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 33] as *const u8,
                __size: 33,
            },
        );
        CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            output,
        ));
        for i in 0..16i32 {
            // Check that the output is the reverse of input.
            let _cmp = cmp_eq_impl_i8_i32(15 - i, lane!(&mut Simd128::to_i8x16(&raw const actual), i as usize));
            rt::check!(_cmp, v8_fatal, c"15 - i == actual.to_i8x16()[i]");
        }
    }
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_I8X16_SHUFFLE_SINGLE_OPERAND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_simd_liftoff_test_i8x16_shuffle_single_operand_test_test_info() {
    *RUN_WASM_SIMD_LIFTOFF_TEST_I8X16_SHUFFLE_SINGLE_OPERAND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I8x16Shuffle_SingleOperand".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrRunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest>>(TestFactoryImplVtable::<RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest>::new_run_wasm_simd_liftoff_test_i8x16_shuffle_single_operand_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_SIMD_LIFTOFF_TEST_I8X16_SHUFFLE_SINGLE_OPERAND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Exercise logic in Liftoff's implementation of shuffle when inputs to the
        // shuffle are the same register.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTestVtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest),
    pub set_up: unsafe fn(*mut RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest),
    pub tear_down: unsafe fn(*mut RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest),
    pub test_body: unsafe fn(*mut RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest),
    pub setup:
        unsafe fn(*mut RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_I8X16_SHUFFLE_SINGLE_OPERAND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTestVtable {
        destroy: RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest::destroy,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSimdLiftoffTestI8x16ShuffleSingleOperandTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Exercise Liftoff's logic for zero-initializing stack slots. We were using an
/// incorrect instruction for storing zeroes into the slot when the slot offset
/// was too large to fit in the instruction as an immediate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = WasmRunner_2::<isize>::construct(test_execution_tier::LIFTOFF));
        // Function that takes in 32 i64 arguments, returns i64. This gets us a large
        // enough starting offset from which we spill locals.
        // start = 32 * 8 + 16 (instance) = 272 (cannot fit in signed int9).
        let sig = WasmRunnerBase::create_sig_isize_isize_isize(r as *mut WasmRunnerBase) as *const Signature<ValueType>;
        let simd_func =
            WasmRunnerBase::new_function_function_sig(r as *mut WasmRunnerBase, sig, std::ptr::null::<i8>());
        // We zero 16 bytes at a time using stp, so allocate locals such that we get a
        // remainder, 8 in this case, so we hit the case where we use str.
        WasmFunctionCompiler::allocate_local(simd_func, WASM_S128.to_value_type());
        WasmFunctionCompiler::allocate_local(simd_func, WASM_I64.to_value_type());
        WasmFunctionCompiler::build(
            simd_func,
            initializer_list::<u8> {
                __begin: &[EXPR_I64_CONST as u8, 1 & (1u8 << 7).wrapping_sub(1)] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_CALL_FUNCTION as u8,
                    WasmFunctionCompiler::function_index(simd_func) as u8,
                ] as *const [u8; 66] as *const u8,
                __size: 66,
            },
        );
        let _cmp = cmp_eq_impl_isize_i32(1, CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>));
        rt::check!(_cmp, v8_fatal, c"1 == r.Call()");
    }
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_FILL_STACK_SLOTS_WITH_ZERO_CHECK_START_OFFSET_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_simd_liftoff_test_fill_stack_slots_with_zero_check_start_offset_test_test_info() {
    *RUN_WASM_SIMD_LIFTOFF_TEST_FILL_STACK_SLOTS_WITH_ZERO_CHECK_START_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FillStackSlotsWithZero_CheckStartOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    194,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                194,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                194,
            ),
            UniquePtrRunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest>>(TestFactoryImplVtable::<RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest>::new_run_wasm_simd_liftoff_test_fill_stack_slots_with_zero_check_start_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_SIMD_LIFTOFF_TEST_FILL_STACK_SLOTS_WITH_ZERO_CHECK_START_OFFSET_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Exercise Liftoff's logic for zero-initializing stack slots. We were using an
        // incorrect instruction for storing zeroes into the slot when the slot offset
        // was too large to fit in the instruction as an immediate.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTestVtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest),
    pub set_up: unsafe fn(*mut RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest),
    pub tear_down: unsafe fn(*mut RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest),
    pub test_body: unsafe fn(*mut RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest),
    pub setup: unsafe fn(
        *mut RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIMD_LIFTOFF_TEST_FILL_STACK_SLOTS_WITH_ZERO_CHECK_START_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTestVtable {
        destroy: RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest::destroy,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSimdLiftoffTestFillStackSlotsWithZeroCheckStartOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
