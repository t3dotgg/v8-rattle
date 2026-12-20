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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3641_f3641, make_unique_T_712, unique_ptr_64af, unique_ptr_90ff, unique_ptr_ae48, unique_ptr_b565,
    unique_ptr_d44c, unique_ptr_e083, unique_ptr_e448,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::signature::Signature;
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::logging::CmpEQImpl_i32_isize;
use crate::src::wasm::value_type::{ValueType, kWasmI64, kWasmS128};
use crate::src::wasm::wasm_opcodes::{
    kExprCallFunction, kExprDrop, kExprGlobalGet, kExprGlobalSet, kExprI16x8ExtractLaneU, kExprI32Const, kExprI64Const,
    kExprI64x2Mul, kExprI8x16Shuffle, kExprI8x16Splat, kExprLocalGet, kExprLocalSet, kExprNop, kSimdPrefix,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::ExtractPrefixedOpcodeBytes;
use crate::test_::common::wasm::wasm_run_utils::{
    TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase, test_execution_tier, wasm_CommonWasmRunner_43501,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_i32_i8;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, wasm_WasmRunner_2f23b};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_S128Local_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_S128Local_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Local_Test),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Local_Test),
    pub SetUp: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Local_Test),
    pub TearDown: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Local_Test),
    pub TestBody: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Local_Test),
    pub Setup: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Local_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSimdLiftoffTest_S128Local_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTest_S128Local_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTest_S128Local_Test_vtable {
        destroy: RunWasmSimdLiftoffTest_S128Local_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTest_S128Local_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSimdLiftoffTest_S128Local_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSimdLiftoffTest_S128Local_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSimdLiftoffTest_S128Local_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, wasm_WasmRunner_2f23b<i32>);
        wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, test_execution_tier::kLiftoff);
        let _r = rt::guard(r);
        let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    temp1,
                    kExprLocalSet as u8,
                    temp1,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 6] as *const u8,
                __size_: 6,
            },
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
    }
}

pub static RunWasmSimdLiftoffTest_S128Local_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmSimdLiftoffTest_S128Local_Test_test_info_() {
    *RunWasmSimdLiftoffTest_S128Local_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ae48);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"S128Local".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                25,
            ),
            unique_ptr_ae48::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunWasmSimdLiftoffTest_S128Local_Test>>(TestFactoryImpl::<
                        RunWasmSimdLiftoffTest_S128Local_Test,
                    >::internal_new_06f3b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTest_S128Local_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_S128Global_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_S128Global_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Global_Test),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Global_Test),
    pub SetUp: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Global_Test),
    pub TearDown: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Global_Test),
    pub TestBody: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Global_Test),
    pub Setup: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Global_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSimdLiftoffTest_S128Global_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTest_S128Global_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTest_S128Global_Test_vtable {
        destroy: RunWasmSimdLiftoffTest_S128Global_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTest_S128Global_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSimdLiftoffTest_S128Global_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSimdLiftoffTest_S128Global_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSimdLiftoffTest_S128Global_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, wasm_WasmRunner_2f23b<i32>);
        wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, test_execution_tier::kLiftoff);
        let _r = rt::guard(r);
        let g0 = TestingModuleBuilder::AddGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmS128.to_ValueType(),
        );
        let g1 = TestingModuleBuilder::AddGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmS128.to_ValueType(),
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprGlobalGet as u8,
                    0,
                    kExprGlobalSet as u8,
                    1,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 6] as *const u8,
                __size_: 6,
            },
        );
        let expected: i32 = 0x1234;
        let mut g0_val = rt::room!(__Cr_array_b7f31<i32, 4>);
        for i in 0..4i32 {
            *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut g0_val, i as usize) = expected;
        }
        TestingModuleBuilder::WriteGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g0, {
            rt::local!(v_1, WasmValue);
            WasmValue::ctor_Simd128(v_1, Simd128::new_array_i32_4(g0_val));
            *v_1
        });
        wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g1,
        ));
        for i in 0..4i32 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                *__Cr_array_b7f31::<i32, 4>::op_index(&mut Simd128::to_i32x4(&raw const actual), i as usize),
                expected,
            );
            rt::check!(_cmp, V8_Fatal, c"actual.to_i32x4()[i] == expected");
        }
    }
}

pub static RunWasmSimdLiftoffTest_S128Global_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmSimdLiftoffTest_S128Global_Test_test_info_() {
    *RunWasmSimdLiftoffTest_S128Global_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_64af);
            <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"S128Global".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                    32,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                    32,
                ),
                unique_ptr_64af::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmSimdLiftoffTest_S128Global_Test>>(
                        TestFactoryImpl::<RunWasmSimdLiftoffTest_S128Global_Test>::internal_new_8d639(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasmSimdLiftoffTest_S128Global_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_S128Param_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_S128Param_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Param_Test),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Param_Test),
    pub SetUp: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Param_Test),
    pub TearDown: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Param_Test),
    pub TestBody: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Param_Test),
    pub Setup: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Param_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSimdLiftoffTest_S128Param_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTest_S128Param_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTest_S128Param_Test_vtable {
        destroy: RunWasmSimdLiftoffTest_S128Param_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTest_S128Param_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSimdLiftoffTest_S128Param_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSimdLiftoffTest_S128Param_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSimdLiftoffTest_S128Param_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test how SIMD parameters in functions are processed. There is no easy way
        // to specify a SIMD value when initializing a WasmRunner, so we manually
        // add a new function with the right signature, and call it from main.
        rt::local!(r, wasm_WasmRunner_2f23b<i32>);
        wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, test_execution_tier::kLiftoff);
        let _r = rt::guard(r);
        let sigs = rt::room!(TestSignatures);
        // We use a temp local to materialize a SIMD value, since at this point
        // Liftoff does not support any SIMD operations.
        let temp1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        let simd_func =
            WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_s(), std::ptr::null::<i8>());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            simd_func,
            initializer_list::<u8> {
                __begin_: &[kExprI32Const as u8, (1i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    temp1,
                    kExprCallFunction as u8,
                    WasmFunctionCompiler::function_index(simd_func) as u8,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
    }
}

pub static RunWasmSimdLiftoffTest_S128Param_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmSimdLiftoffTest_S128Param_Test_test_info_() {
    *RunWasmSimdLiftoffTest_S128Param_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_90ff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"S128Param".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                52,
            ),
            unique_ptr_90ff::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunWasmSimdLiftoffTest_S128Param_Test>>(TestFactoryImpl::<
                        RunWasmSimdLiftoffTest_S128Param_Test,
                    >::internal_new_037ae(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTest_S128Param_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_S128Return_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_S128Return_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Return_Test),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Return_Test),
    pub SetUp: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Return_Test),
    pub TearDown: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Return_Test),
    pub TestBody: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Return_Test),
    pub Setup: unsafe fn(*mut RunWasmSimdLiftoffTest_S128Return_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSimdLiftoffTest_S128Return_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTest_S128Return_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTest_S128Return_Test_vtable {
        destroy: RunWasmSimdLiftoffTest_S128Return_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTest_S128Return_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSimdLiftoffTest_S128Return_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSimdLiftoffTest_S128Return_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSimdLiftoffTest_S128Return_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test how functions returning SIMD values are processed.
        rt::local!(r, wasm_WasmRunner_2f23b<i32>);
        wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, test_execution_tier::kLiftoff);
        let _r = rt::guard(r);
        let sigs = rt::room!(TestSignatures);
        let simd_func =
            WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::s_i(), std::ptr::null::<i8>());
        let temp1 = WasmFunctionCompiler::AllocateLocal(simd_func, kWasmS128.to_ValueType());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            simd_func,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, temp1] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                    kExprCallFunction as u8,
                    WasmFunctionCompiler::function_index(simd_func) as u8,
                    kExprDrop as u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
    }
}

pub static RunWasmSimdLiftoffTest_S128Return_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmSimdLiftoffTest_S128Return_Test_test_info_() {
    *RunWasmSimdLiftoffTest_S128Return_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_e083);
            <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"S128Return".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                    70,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                    70,
                ),
                unique_ptr_e083::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmSimdLiftoffTest_S128Return_Test>>(
                        TestFactoryImpl::<RunWasmSimdLiftoffTest_S128Return_Test>::internal_new_cecc0(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasmSimdLiftoffTest_S128Return_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_REGRESS_1088273_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_REGRESS_1088273_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTest_REGRESS_1088273_Test),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTest_REGRESS_1088273_Test),
    pub SetUp: unsafe fn(*mut RunWasmSimdLiftoffTest_REGRESS_1088273_Test),
    pub TearDown: unsafe fn(*mut RunWasmSimdLiftoffTest_REGRESS_1088273_Test),
    pub TestBody: unsafe fn(*mut RunWasmSimdLiftoffTest_REGRESS_1088273_Test),
    pub Setup: unsafe fn(*mut RunWasmSimdLiftoffTest_REGRESS_1088273_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSimdLiftoffTest_REGRESS_1088273_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTest_REGRESS_1088273_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTest_REGRESS_1088273_Test_vtable {
        destroy: RunWasmSimdLiftoffTest_REGRESS_1088273_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTest_REGRESS_1088273_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSimdLiftoffTest_REGRESS_1088273_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSimdLiftoffTest_REGRESS_1088273_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSimdLiftoffTest_REGRESS_1088273_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // TODO(v8:9418): This is a regression test for Liftoff, translated from a
        // mjsunit test. We do not have I64x2Mul lowering yet, so this will cause a
        // crash on arch that don't support SIMD 128 and require lowering, thus
        // explicitly skip them.
        if !CpuFeatures::SupportsSimd128() {
            return;
        }
        rt::local!(r, wasm_WasmRunner_2f23b<i32>);
        wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, test_execution_tier::kLiftoff);
        let _r = rt::guard(r);
        let sigs = rt::room!(TestSignatures);
        let simd_func =
            WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::s_i(), std::ptr::null::<i8>());
        let temp1 = WasmFunctionCompiler::AllocateLocal(simd_func, kWasmS128.to_ValueType());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            simd_func,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, temp1] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    ((0x80i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0x80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0x80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0x80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((0x80i32 >> 28) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    ((0x92i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0x92i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0x92i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0x92i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((0x92i32 >> 28) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI64x2Mul) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI64x2Mul) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI16x8ExtractLaneU) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI16x8ExtractLaneU) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                ] as *const [u8; 25] as *const u8,
                __size_: 25,
            },
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            18688,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>),
        );
        rt::check!(_cmp, V8_Fatal, c"18688 == r.Call()");
    }
}

pub static RunWasmSimdLiftoffTest_REGRESS_1088273_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmSimdLiftoffTest_REGRESS_1088273_Test_test_info_() {
    *RunWasmSimdLiftoffTest_REGRESS_1088273_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b565);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"REGRESS_1088273".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                84,
            ),
            unique_ptr_b565::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmSimdLiftoffTest_REGRESS_1088273_Test>>(
                    TestFactoryImpl::<RunWasmSimdLiftoffTest_REGRESS_1088273_Test>::internal_new_6dfd5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTest_REGRESS_1088273_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

/// A test to exercise logic in Liftoff's implementation of shuffle. The
/// implementation in Liftoff is a bit more tricky due to shuffle requiring
/// adjacent registers in ARM/ARM64.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_I8x16Shuffle_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_I8x16Shuffle_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTest_I8x16Shuffle_Test),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTest_I8x16Shuffle_Test),
    pub SetUp: unsafe fn(*mut RunWasmSimdLiftoffTest_I8x16Shuffle_Test),
    pub TearDown: unsafe fn(*mut RunWasmSimdLiftoffTest_I8x16Shuffle_Test),
    pub TestBody: unsafe fn(*mut RunWasmSimdLiftoffTest_I8x16Shuffle_Test),
    pub Setup: unsafe fn(*mut RunWasmSimdLiftoffTest_I8x16Shuffle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSimdLiftoffTest_I8x16Shuffle_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTest_I8x16Shuffle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTest_I8x16Shuffle_Test_vtable {
        destroy: RunWasmSimdLiftoffTest_I8x16Shuffle_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTest_I8x16Shuffle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSimdLiftoffTest_I8x16Shuffle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSimdLiftoffTest_I8x16Shuffle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSimdLiftoffTest_I8x16Shuffle_Test_VTABLE.0.0.slots as *const rt::Table;
        // A test to exercise logic in Liftoff's implementation of shuffle. The
        // implementation in Liftoff is a bit more tricky due to shuffle requiring
        // adjacent registers in ARM/ARM64.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, wasm_WasmRunner_2f23b<i32>);
        wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, test_execution_tier::kLiftoff);
        let _r = rt::guard(r);
        // Temps to use up registers and force non-adjacent registers for shuffle.
        let local0 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        let local1 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        //  g0 and g1 are globals that hold input values for the shuffle,
        //  g0 contains byte array [0, 1, ... 15], g1 contains byte array [16, 17,
        //  ... 31]. They should never be overwritten - write only to output.
        let g0 = TestingModuleBuilder::AddGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmS128.to_ValueType(),
        );
        let g1 = TestingModuleBuilder::AddGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmS128.to_ValueType(),
        );
        rt::local!(g0_val, __Cr_array_b7f31<i8, 16>);
        rt::local!(g1_val, __Cr_array_b7f31<i8, 16>);
        for i in 0..16i32 {
            *__Cr_array_b7f31::<i8, 16>::op_index(g0_val, i as usize) = i as i8;
            *__Cr_array_b7f31::<i8, 16>::op_index(g1_val, i as usize) = i.wrapping_add(16) as i8;
        }
        TestingModuleBuilder::WriteGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g0, {
            rt::local!(v_1, WasmValue);
            WasmValue::ctor_Simd128(v_1, Simd128::new_array_i8_16(*g0_val));
            *v_1
        });
        TestingModuleBuilder::WriteGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g1, {
            rt::local!(v_2, WasmValue);
            WasmValue::ctor_Simd128(v_2, Simd128::new_array_i8_16(*g1_val));
            *v_2
        });
        // Output global holding a kWasmS128.
        let output = TestingModuleBuilder::AddGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmS128.to_ValueType(),
        );
        // i8x16_shuffle(lhs, rhs, pattern) will take the last element of rhs and
        // place it into the last lane of lhs.
        let mut pattern =
            __Cr_array_b7f31::<u8, 16> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 31] };
        // Set up locals so shuffle is called with non-adjacent registers v2 and v0.
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprGlobalGet as u8,
                    1u8,
                    /* local0 is in v0 */ kExprLocalSet as u8,
                    local0,
                    kExprGlobalGet as u8,
                    0u8,
                    /* local1 is in v1 */ kExprLocalSet as u8,
                    local1,
                    /* global0 is in v2 */ kExprGlobalGet as u8,
                    0u8,
                    /* local0 is in v0 */ kExprLocalGet as u8,
                    local0,
                    kExprNop as u8,
                    kExprNop as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 0),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 1),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 2),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 3),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 4),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 5),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 6),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 7),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 8),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 9),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 10),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 11),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 12),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 13),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 14),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 15),
                    kExprGlobalSet as u8,
                    2u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 37] as *const u8,
                __size_: 37,
            },
        );
        wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>);
        // The shuffle pattern only changes the last element.
        let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            output,
        ));
        for i in 0..15i32 {
            let _cmp = CmpEQImpl_i32_i8(
                i,
                *__Cr_array_b7f31::<i8, 16>::op_index(&mut Simd128::to_i8x16(&raw const actual), i as usize),
            );
            rt::check!(_cmp, V8_Fatal, c"i == actual.to_i8x16()[i]");
        }
        let _cmp =
            CmpEQImpl_i32_i8(31, *__Cr_array_b7f31::<i8, 16>::op_index(&mut Simd128::to_i8x16(&raw const actual), 15));
        rt::check!(_cmp, V8_Fatal, c"31 == actual.to_i8x16()[15]");
    }
}

pub static RunWasmSimdLiftoffTest_I8x16Shuffle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmSimdLiftoffTest_I8x16Shuffle_Test_test_info_() {
    *RunWasmSimdLiftoffTest_I8x16Shuffle_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_3641_f3641);
            <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"I8x16Shuffle".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                    106,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                    106,
                ),
                __Cr_unique_ptr_3641_f3641::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmSimdLiftoffTest_I8x16Shuffle_Test>>(
                        TestFactoryImpl::<RunWasmSimdLiftoffTest_I8x16Shuffle_Test>::internal_new_bedfa(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunWasmSimdLiftoffTest_I8x16Shuffle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

/// Exercise logic in Liftoff's implementation of shuffle when inputs to the
/// shuffle are the same register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test),
    pub SetUp: unsafe fn(*mut RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test),
    pub TearDown: unsafe fn(*mut RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test),
    pub TestBody: unsafe fn(*mut RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test),
    pub Setup: unsafe fn(
        *mut RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test_vtable {
        destroy: RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test_VTABLE.0.0.slots as *const rt::Table;
        // Exercise logic in Liftoff's implementation of shuffle when inputs to the
        // shuffle are the same register.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, wasm_WasmRunner_2f23b<i32>);
        wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, test_execution_tier::kLiftoff);
        let _r = rt::guard(r);
        let local0 = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        let g0 = TestingModuleBuilder::AddGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmS128.to_ValueType(),
        );
        rt::local!(g0_val, __Cr_array_b7f31<i8, 16>);
        for i in 0..16i32 {
            *__Cr_array_b7f31::<i8, 16>::op_index(g0_val, i as usize) = i as i8;
        }
        TestingModuleBuilder::WriteGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g0, {
            rt::local!(v_1, WasmValue);
            WasmValue::ctor_Simd128(v_1, Simd128::new_array_i8_16(*g0_val));
            *v_1
        });
        let output = TestingModuleBuilder::AddGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmS128.to_ValueType(),
        );
        // This pattern reverses first operand. 31 should select the last lane of
        // the second operand, but since the operands are the same, the effect is that
        // the first operand is reversed.
        let mut pattern =
            __Cr_array_b7f31::<u8, 16> { __elems_: [31, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0] };
        // Set up locals so shuffle is called with non-adjacent registers v2 and v0.
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprGlobalGet as u8,
                    0u8,
                    kExprLocalSet as u8,
                    local0,
                    kExprLocalGet as u8,
                    local0,
                    kExprLocalGet as u8,
                    local0,
                    kExprNop as u8,
                    kExprNop as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 0),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 1),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 2),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 3),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 4),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 5),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 6),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 7),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 8),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 9),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 10),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 11),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 12),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 13),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 14),
                    *__Cr_array_b7f31::<u8, 16>::op_index(&raw mut pattern, 15),
                    kExprGlobalSet as u8,
                    1u8,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 33] as *const u8,
                __size_: 33,
            },
        );
        wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            output,
        ));
        for i in 0..16i32 {
            // Check that the output is the reverse of input.
            let _cmp = CmpEQImpl_i32_i8(
                15i32.wrapping_sub(i),
                *__Cr_array_b7f31::<i8, 16>::op_index(&mut Simd128::to_i8x16(&raw const actual), i as usize),
            );
            rt::check!(_cmp, V8_Fatal, c"15 - i == actual.to_i8x16()[i]");
        }
    }
}

pub static RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test_test_info_() {
    *RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d44c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I8x16Shuffle_SingleOperand".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                155,
            ),
            unique_ptr_d44c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test>>(
                    TestFactoryImpl::<RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test>::internal_new_0de88(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTest_I8x16Shuffle_SingleOperand_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

/// Exercise Liftoff's logic for zero-initializing stack slots. We were using an
/// incorrect instruction for storing zeroes into the slot when the slot offset
/// was too large to fit in the instruction as an immediate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test),
    pub delete: unsafe fn(*mut RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test),
    pub SetUp: unsafe fn(*mut RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test),
    pub TearDown: unsafe fn(*mut RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test),
    pub TestBody: unsafe fn(*mut RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test),
    pub Setup: unsafe fn(
        *mut RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test_vtable {
        destroy: RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Exercise Liftoff's logic for zero-initializing stack slots. We were using an
        // incorrect instruction for storing zeroes into the slot when the slot offset
        // was too large to fit in the instruction as an immediate.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, wasm_WasmRunner_2f23b<isize>);
        wasm_WasmRunner_2f23b::<isize>::wasm_ctor_TestExecutionTier_91_309fa(r, test_execution_tier::kLiftoff);
        let _r = rt::guard(r);
        // Function that takes in 32 i64 arguments, returns i64. This gets us a large
        // enough starting offset from which we spill locals.
        // start = 32 * 8 + 16 (instance) = 272 (cannot fit in signed int9).
        let sig = WasmRunnerBase::CreateSig_isize_isize_97bc(r as *mut WasmRunnerBase) as *const Signature<ValueType>;
        let simd_func = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, sig, std::ptr::null::<i8>());
        // We zero 16 bytes at a time using stp, so allocate locals such that we get a
        // remainder, 8 in this case, so we hit the case where we use str.
        WasmFunctionCompiler::AllocateLocal(simd_func, kWasmS128.to_ValueType());
        WasmFunctionCompiler::AllocateLocal(simd_func, kWasmI64.to_ValueType());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            simd_func,
            initializer_list::<u8> {
                __begin_: &[kExprI64Const as u8, (1isize & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprI64Const as u8,
                    (1isize & ((1 << 7) - 1)) as u8,
                    kExprCallFunction as u8,
                    WasmFunctionCompiler::function_index(simd_func) as u8,
                ] as *const [u8; 66] as *const u8,
                __size_: 66,
            },
        );
        let _cmp = CmpEQImpl_i32_isize(
            1,
            wasm_CommonWasmRunner_43501::<isize>::wasm_Call_d60e7(r as *mut wasm_CommonWasmRunner_43501<isize>),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
    }
}

pub static RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test_test_info_() {
    *RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e448);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSimdLiftoffTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FillStackSlotsWithZero_CheckStartOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                194,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-simd-liftoff-unittest.cc".as_ptr(),
                194,
            ),
            unique_ptr_e448::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test>,
                >(TestFactoryImpl::<
                    RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test,
                >::internal_new_c7497());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSimdLiftoffTest_FillStackSlotsWithZero_CheckStartOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
