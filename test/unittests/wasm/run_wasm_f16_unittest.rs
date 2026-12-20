// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-f16-unittest.cc

use crate::lib::__math::abs::abs;
use crate::lib::__math::fma::fma;
use crate::lib::__math::roots::sqrt;
use crate::lib::__math::traits::isnan;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_025a_7025a, __Cr_unique_ptr_22e4_c22e4, __Cr_unique_ptr_2dfb_e2dfb, __Cr_unique_ptr_372e_7372e,
    __Cr_unique_ptr_37d2_637d2, __Cr_unique_ptr_4357_d4357, __Cr_unique_ptr_5da8_35da8, __Cr_unique_ptr_6d0b_e6d0b,
    __Cr_unique_ptr_89f1_e89f1, __Cr_unique_ptr_8dbc_e8dbc, __Cr_unique_ptr_90c4_190c4, __Cr_unique_ptr_9293_39293,
    __Cr_unique_ptr_a96e_6a96e, make_unique_T_712, unique_ptr_049d, unique_ptr_0ada, unique_ptr_11ed, unique_ptr_13c7,
    unique_ptr_1400, unique_ptr_1523, unique_ptr_154f, unique_ptr_157e, unique_ptr_1b3b, unique_ptr_1c87,
    unique_ptr_1d62, unique_ptr_1e62, unique_ptr_1ec4, unique_ptr_2818, unique_ptr_281b, unique_ptr_2c3e,
    unique_ptr_2d1f, unique_ptr_3a2d, unique_ptr_3c15, unique_ptr_3cab, unique_ptr_3d1f, unique_ptr_416d,
    unique_ptr_422c, unique_ptr_445f, unique_ptr_4591, unique_ptr_4663, unique_ptr_49dd, unique_ptr_5060,
    unique_ptr_5592, unique_ptr_5786, unique_ptr_60f9, unique_ptr_60fb, unique_ptr_613c, unique_ptr_6255,
    unique_ptr_6484, unique_ptr_64be, unique_ptr_6cb7, unique_ptr_75cc, unique_ptr_77af, unique_ptr_7bf0,
    unique_ptr_7eb6, unique_ptr_7ec5, unique_ptr_8046, unique_ptr_8500, unique_ptr_8585, unique_ptr_8649,
    unique_ptr_8740, unique_ptr_89fa, unique_ptr_8a5a, unique_ptr_8ad0, unique_ptr_8f90, unique_ptr_903c,
    unique_ptr_90eb, unique_ptr_9574, unique_ptr_9667, unique_ptr_9806, unique_ptr_999b, unique_ptr_9d42,
    unique_ptr_9de1, unique_ptr_a480, unique_ptr_a69a, unique_ptr_b0a0, unique_ptr_b16f, unique_ptr_b957,
    unique_ptr_be03, unique_ptr_c15e, unique_ptr_c316, unique_ptr_c557, unique_ptr_d1e1, unique_ptr_d21b,
    unique_ptr_d291, unique_ptr_d828, unique_ptr_d9e1, unique_ptr_e664, unique_ptr_e7ae, unique_ptr_e972,
    unique_ptr_f1b5, unique_ptr_f6d7, unique_ptr_f799, unique_ptr_f889, unique_ptr_fabb, unique_ptr_fc1a,
    unique_ptr_fd08, unique_ptr_fd1e,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_eb435, base_CmpEQImpl_i32_T_443_fb101,
};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{base_ArrayVector_T_243_ac2ff, base_Vector_d161b};
use crate::src::codegen::cpu_features::{CpuFeatures, F16C};
use crate::src::codegen::x64::assembler_x64::UseAvx10_1;
use crate::src::common::globals::{kMaxInt16, kMaxUInt16, kMinInt16};
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::overflowing_math::Divide_f32;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::numbers::conversions::DoubleToFloat16;
use crate::src::utils::utils::{JSMax_f32, JSMin_f32};
use crate::src::wasm::value_type::{kWasmF32, kWasmS128};
use crate::src::wasm::wasm_module::{WasmGlobal, address_type};
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, kExprF16x8Abs, kExprF16x8Add, kExprF16x8Ceil, kExprF16x8DemoteF32x4Zero, kExprF16x8DemoteF64x2Zero,
    kExprF16x8Div, kExprF16x8Eq, kExprF16x8ExtractLane, kExprF16x8Floor, kExprF16x8Ge, kExprF16x8Gt, kExprF16x8Le,
    kExprF16x8Lt, kExprF16x8Max, kExprF16x8Min, kExprF16x8Mul, kExprF16x8Ne, kExprF16x8NearestInt, kExprF16x8Neg,
    kExprF16x8Pmax, kExprF16x8Pmin, kExprF16x8Qfma, kExprF16x8Qfms, kExprF16x8ReplaceLane, kExprF16x8SConvertI16x8,
    kExprF16x8Splat, kExprF16x8Sqrt, kExprF16x8Sub, kExprF16x8Trunc, kExprF16x8UConvertI16x8, kExprF32Const,
    kExprF32LoadMemF16, kExprF32StoreMemF16, kExprF32x4PromoteLowF16x8, kExprF32x4Splat, kExprF64x2Splat,
    kExprGlobalGet, kExprGlobalSet, kExprI16x8SConvertF16x8, kExprI16x8Splat, kExprI16x8UConvertF16x8, kExprI32Const,
    kExprI32x4Splat, kExprLocalGet, kExprLocalSet, kExprS128LoadMem, kExprS128StoreMem, kNumericPrefix, kSimdPrefix,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f32_f32;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::common::wasm::wasm_macro_gen::ExtractPrefixedOpcodeBytes;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_i32_f32_f32_f32, TestExecutionTier, TestingModuleBuilder, WasmRunnerBase, test_execution_tier,
    wasm_CommonWasmRunner_43501, wasm_CommonWasmRunner_ed68f,
};
use crate::test_::unittests::copies::src::base::bits::Unsigned_i16;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_f32_i32, CmpEQImpl_i16_i16, CmpEQImpl_u16_i16};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner_i32_f32_f32_f32, wasm_WasmRunner_2f23b, wasm_WasmRunner_97b6d,
};
use crate::test_::unittests::wasm::wasm_simd_utils::{
    CheckFloat16LaneResult, CheckFloat16LaneResult_f32, CheckFloatResult, IsCanonical_u16, Maximum_f32, Minimum_f32,
    PlatformCanRepresent, RunF16x8BinOpTest, RunF16x8CompareOpTest, RunF16x8UnOpTest,
};
use crate::third_party::fp16::src::include::fp16::fp16::{fp16_ieee_from_fp32_value, fp16_ieee_to_fp32_value};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16Load_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16Load_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16Load_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16Load_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16Load_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16Load_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16Load_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16Load_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16Load_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16Load_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16Load_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16Load_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16Load_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16Load_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16Load_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16Load_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16Load(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16Load_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16Load_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16Load_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_422c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                24,
            ),
            unique_ptr_422c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16Load_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16Load_Test>::internal_new_31b24(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16Load_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16Load_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16Load_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16Load_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16Load_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16Load_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16Load_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16Load_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16Load_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16Load_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16Load_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16Load_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16Load_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16Load_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16Load_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16Load_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16Load_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16Load(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16Load_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16Load_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16Load_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8585);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                24,
            ),
            unique_ptr_8585::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16Load_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16Load_Test>::internal_new_dae87(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16Load_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16Load(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, wasm_WasmRunner_2f23b<f32>);
    wasm_WasmRunner_2f23b::<f32>::wasm_ctor_TestExecutionTier_91_89529(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        4,
        address_type::kI32,
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (4i32 & ((1 << 7) - 1)) as u8,
                kNumericPrefix as u8,
                kExprF32LoadMemF16 as u8,
                0,
                0,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    TestingModuleBuilder::WriteMemory::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(2),
        fp16_ieee_from_fp32_value(2.75f64 as f32),
    );
    let _cmp = CmpEQImpl_f32_f32(
        2.75,
        wasm_CommonWasmRunner_43501::<f32>::wasm_Call_6b94f(r as *mut wasm_CommonWasmRunner_43501<f32>),
    );
    rt::check!(_cmp, V8_Fatal, c"2.75f == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16Store_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16Store_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16Store_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16Store_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16Store_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16Store_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16Store_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16Store_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16Store_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16Store_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16Store_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16Store_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16Store_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16Store_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16Store_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16Store_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16Store(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16Store_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16Store_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16Store_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b16f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16Store".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                33,
            ),
            unique_ptr_b16f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16Store_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16Store_Test>::internal_new_ef796(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16Store_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16Store_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16Store_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16Store_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16Store_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16Store_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16Store_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16Store_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16Store_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16Store_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16Store_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16Store_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16Store_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16Store_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16Store_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16Store_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16Store_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16Store(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16Store_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16Store_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16Store_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6cb7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16Store".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                33,
            ),
            unique_ptr_6cb7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16Store_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16Store_Test>::internal_new_cd1d8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16Store_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16Store(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    let memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        4,
        address_type::kI32,
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (4i32 & ((1 << 7) - 1)) as u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&(2.75f64 as f32)) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&(2.75f64 as f32)) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&(2.75f64 as f32)) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&(2.75f64 as f32)) >> 24) as u8,
                kNumericPrefix as u8,
                kExprF32StoreMemF16 as u8,
                0,
                0,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 13] as *const u8,
            __size_: 13,
        },
    );
    wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>);
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        TestingModuleBuilder::ReadMemory::<u16>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(2)),
        fp16_ieee_from_fp32_value(2.75f64 as f32),
    );
    rt::check!(_cmp, V8_Fatal, c"r.builder().ReadMemory(&memory[2]) == fp16_ieee_from_fp32_value(2.75)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Splat(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2d1f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                42,
            ),
            unique_ptr_2d1f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test>::internal_new_74bb0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Splat_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Splat(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_37d2_637d2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                42,
            ),
            __Cr_unique_ptr_37d2_637d2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test>::internal_new_e358d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Splat_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8Splat(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f32>);
    wasm_WasmRunner_97b6d::<i32, f32>::wasm_ctor_TestExecutionTier_91_e7d5e(r, execution_tier);
    let _r = rt::guard(r);
    // Set up a global to hold output vector.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    let param1: u8 = 0;
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                param1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 9] as *const u8,
            __size_: 9,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        wasm_CommonWasmRunner_ed68f::<i32, f32>::wasm_Call_f32_e05ee(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, f32>,
            x,
        );
        let expected = fp16_ieee_from_fp32_value(x);
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..8i32 {
            let actual_lane =
                *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            if isnan(x) {
                rt::check!(
                    crate::test_::unittests::wasm::wasm_simd_utils::isnan(actual_lane),
                    V8_Fatal,
                    c"isnan(actual_lane)"
                );
            } else {
                let _cmp = base_CmpEQImpl_T_T_424_eb435(actual_lane, expected);
                rt::check!(_cmp, V8_Fatal, c"actual_lane == expected");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8ReplaceLane(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1523);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8ReplaceLane".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                66,
            ),
            unique_ptr_1523::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test>::internal_new_1900b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8ReplaceLane_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8ReplaceLane(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4663);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8ReplaceLane".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                66,
            ),
            unique_ptr_4663::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test>::internal_new_d6b3c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8ReplaceLane_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8ReplaceLane(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    // Set up a global to hold output vector.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build function to replace each lane with its (FP) index.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&3.14159) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&3.14159) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&3.14159) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&3.14159) >> 24) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&0.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&0.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&0.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&0.0) >> 24) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&1.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&1.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&1.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&1.0) >> 24) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                1u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&2.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&2.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&2.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&2.0) >> 24) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                2u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&3.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&3.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&3.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&3.0) >> 24) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                3u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&4.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&4.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&4.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&4.0) >> 24) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                4u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&5.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&5.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&5.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&5.0) >> 24) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                5u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&6.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&6.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&6.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&6.0) >> 24) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                6u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&7.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&7.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&7.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&7.0) >> 24) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ReplaceLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                7u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 84] as *const u8,
            __size_: 84,
        },
    );
    wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>);
    let actual =
        WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
    for i in 0..8i32 {
        let _cmp = CmpEQImpl_u16_i16(
            fp16_ieee_from_fp32_value(i as f32),
            *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize),
        );
        rt::check!(_cmp, V8_Fatal, c"fp16_ieee_from_fp32_value(static_cast<float>(i)) == actual.to_i16x8()[i]");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8ExtractLane(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f1b5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8ExtractLane".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_f1b5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test>::internal_new_19288(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8ExtractLane_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8ExtractLane(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9806);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8ExtractLane".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_9806::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test>::internal_new_bb0f6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8ExtractLane_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8ExtractLane(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    rt::local!(globals, [*const WasmGlobal; 8]);
    rt::local!(g_val, __Cr_array_b7f31<i16, 8>);
    for i in 0..8i32 {
        *__Cr_array_b7f31::<i16, 8>::op_index(g_val, i as usize) = fp16_ieee_from_fp32_value(i as f32) as i16;
        *(globals as *mut *const WasmGlobal).offset(i as isize) =
            TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmF32.to_ValueType());
    }
    TestingModuleBuilder::WriteGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g, {
        rt::local!(v_1, WasmValue);
        WasmValue::ctor_Simd128(v_1, Simd128::new_array_i16_8(*g_val));
        *v_1
    });
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprGlobalGet as u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                kExprGlobalSet as u8,
                1u8,
                kExprGlobalGet as u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                1u8,
                kExprGlobalSet as u8,
                2u8,
                kExprGlobalGet as u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                2u8,
                kExprGlobalSet as u8,
                3u8,
                kExprGlobalGet as u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                3u8,
                kExprGlobalSet as u8,
                4u8,
                kExprGlobalGet as u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                4u8,
                kExprGlobalSet as u8,
                5u8,
                kExprGlobalGet as u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                5u8,
                kExprGlobalSet as u8,
                6u8,
                kExprGlobalGet as u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                6u8,
                kExprGlobalSet as u8,
                7u8,
                kExprGlobalGet as u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                7u8,
                kExprGlobalSet as u8,
                8u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 66] as *const u8,
            __size_: 66,
        },
    );
    wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(r as *mut wasm_CommonWasmRunner_43501<i32>);
    for i in 0..8i32 {
        let _cmp = CmpEQImpl_f32_i32(
            WasmValue::to_f32(&TestingModuleBuilder::ReadGlobal(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                *(globals as *mut *const WasmGlobal).offset(i as isize),
            )),
            i,
        );
        rt::check!(_cmp, V8_Fatal, c"r.builder().ReadGlobal(*globals[i]).to_f32() == i");
    }
}

pub unsafe fn AbsF16(a: u16) -> u16 { fp16_ieee_from_fp32_value(abs(fp16_ieee_to_fp32_value(a))) }

pub unsafe fn CeilF16(a: u16) -> u16 { fp16_ieee_from_fp32_value(rt::math::ceilf(fp16_ieee_to_fp32_value(a))) }

pub unsafe fn FloorF16(a: u16) -> u16 { fp16_ieee_from_fp32_value(rt::math::floorf(fp16_ieee_to_fp32_value(a))) }

pub unsafe fn NearestIntF16(a: u16) -> u16 {
    fp16_ieee_from_fp32_value(rt::math::nearbyintf(fp16_ieee_to_fp32_value(a)))
}

pub unsafe fn NegF16(a: u16) -> u16 { fp16_ieee_from_fp32_value(-fp16_ieee_to_fp32_value(a)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Abs(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c316);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_c316::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test>::internal_new_d4f72(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Abs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Ceil(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d1e1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Ceil".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_d1e1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test>::internal_new_0f4c4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Ceil_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Floor(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8dbc_e8dbc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Floor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            __Cr_unique_ptr_8dbc_e8dbc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test>::internal_new_7bf28(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Floor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8NearestInt(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3cab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8NearestInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_3cab::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test>::internal_new_37b23(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8NearestInt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Neg(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_157e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Neg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_157e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test>::internal_new_93247(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Neg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Sqrt(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ada);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Sqrt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_0ada::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test>::internal_new_a96e1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Sqrt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Trunc(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fabb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Trunc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_fabb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test>::internal_new_2b25a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Trunc_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Abs(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_999b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_999b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test>::internal_new_47f0e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Abs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Ceil(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_75cc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Ceil".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_75cc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test>::internal_new_59794(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Ceil_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Floor(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e664);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Floor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_e664::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test>::internal_new_9be076b8ef5e19f9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Floor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8NearestInt(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d828);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8NearestInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_d828::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test>::internal_new_30e76(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8NearestInt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Neg(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_22e4_c22e4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Neg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            __Cr_unique_ptr_22e4_c22e4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test>::internal_new_16ff7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Neg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Sqrt(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6d0b_e6d0b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Sqrt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            __Cr_unique_ptr_6d0b_e6d0b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test>::internal_new_72617(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Sqrt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Trunc(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_13c7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Trunc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_13c7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test>::internal_new_de0be(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Trunc_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8Abs(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8UnOpTest(execution_tier, kExprF16x8Abs, Some(AbsF16), true);
}

pub unsafe fn RunWasm_F16x8Ceil(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8UnOpTest(execution_tier, kExprF16x8Ceil, Some(CeilF16), true);
}

pub unsafe fn RunWasm_F16x8Floor(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8UnOpTest(execution_tier, kExprF16x8Floor, Some(FloorF16), true);
}

pub unsafe fn RunWasm_F16x8NearestInt(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8UnOpTest(execution_tier, kExprF16x8NearestInt, Some(NearestIntF16), true);
}

pub unsafe fn RunWasm_F16x8Neg(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8UnOpTest(execution_tier, kExprF16x8Neg, Some(NegF16), true);
}

pub unsafe fn RunWasm_F16x8Sqrt(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8UnOpTest(execution_tier, kExprF16x8Sqrt, Some(SqrtF16), true);
}

pub unsafe fn RunWasm_F16x8Trunc(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8UnOpTest(execution_tier, kExprF16x8Trunc, Some(TruncF16), true);
}

pub unsafe fn SqrtF16(a: u16) -> u16 { fp16_ieee_from_fp32_value(sqrt(fp16_ieee_to_fp32_value(a))) }

pub unsafe fn TruncF16(a: u16) -> u16 { fp16_ieee_from_fp32_value(rt::math::truncf(fp16_ieee_to_fp32_value(a))) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8SqrtRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_49dd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8SqrtRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                162,
            ),
            unique_ptr_49dd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test>::internal_new_c204e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8SqrtRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8SqrtRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_90c4_190c4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8SqrtRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                162,
            ),
            __Cr_unique_ptr_90c4_190c4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test>::internal_new_26f53(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8SqrtRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8SqrtRaw(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let kLanes: i32 = 8;
    let mut memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (5i32 * 8) as u32,
        address_type::kI32,
    );
    let input = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let root = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                input,
                kExprLocalGet as u8,
                input,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sqrt) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sqrt) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                root,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                root,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((32i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                root,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sqrt) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sqrt) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((48i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sqrt) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sqrt) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((64i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                input,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 81] as *const u8,
            __size_: 81,
        },
    );
    let mut square_root = RunWasm_F16x8SqrtRaw_Lambda_181 { _empty: 0 };
    let mut check_lane = RunWasm_F16x8SqrtRaw_Lambda_185 { _empty: 0 };
    let check = RunWasm_F16x8SqrtRaw_Lambda_196 {
        runner,
        memory: &raw mut memory,
        square_root: &raw mut square_root,
        check_lane: &raw mut check_lane,
    };
    for lane in 0..kLanes {
        let test =
            (RunWasm_F16x8SqrtRaw_rounding_cases.p() as *const RunWasm_F16x8SqrtRaw_Struct).offset(lane as isize);
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            (*test).expected,
            RunWasm_F16x8SqrtRaw_Lambda_181::call(&raw const square_root, (*test).input),
        );
        rt::check!(_cmp, V8_Fatal, c"test.expected == square_root(test.input)");
        TestingModuleBuilder::WriteMemory::<u16>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            memory.offset(lane as isize),
            (*test).input,
        );
    }
    RunWasm_F16x8SqrtRaw_Lambda_196::call(&raw const check);
    for lane in 0..kLanes {
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            (*(RunWasm_F16x8SqrtRaw_rounding_cases.p() as *const RunWasm_F16x8SqrtRaw_Struct).offset(lane as isize))
                .expected,
            TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(kLanes.wrapping_add(lane) as isize),
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"rounding_cases[lane].expected == runner.builder().ReadMemory(&memory[kLanes + lane])"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8SqrtRaw_Lambda_181 {
    pub _empty: u8,
}

impl RunWasm_F16x8SqrtRaw_Lambda_181 {
    #[inline]
    pub unsafe fn call(this: *const Self, bits: u16) -> u16 {
        let value = fp16_ieee_to_fp32_value(bits) as f64;
        DoubleToFloat16(rt::math::sqrt(value))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8SqrtRaw_Lambda_185 {
    pub _empty: u8,
}

impl RunWasm_F16x8SqrtRaw_Lambda_185 {
    #[inline]
    pub unsafe fn call(this: *const Self, input_bits: u16, expected: u16, actual: u16) {
        if !crate::test_::unittests::wasm::wasm_simd_utils::isnan(expected) {
            let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, actual);
            rt::check!(_cmp, V8_Fatal, c"expected == actual");
            return;
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0x7e00, (actual & 0x7e00) as i32);
        rt::check!(_cmp, V8_Fatal, c"0x7e00 == actual & 0x7e00");
        if !crate::test_::unittests::wasm::wasm_simd_utils::isnan(input_bits) || IsCanonical_u16(input_bits) {
            rt::check!(IsCanonical_u16(actual), V8_Fatal, c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8SqrtRaw_Lambda_196 {
    pub runner: *mut wasm_WasmRunner_2f23b<i32>,
    pub memory: *mut *mut u16,
    pub square_root: *mut RunWasm_F16x8SqrtRaw_Lambda_181,
    pub check_lane: *mut RunWasm_F16x8SqrtRaw_Lambda_185,
}

impl RunWasm_F16x8SqrtRaw_Lambda_196 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(
                (*this).runner as *mut wasm_CommonWasmRunner_43501<i32>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == runner.Call()");
        for lane in 0..8i32 {
            let input_bits = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset(lane as isize),
            );
            let expected_root = RunWasm_F16x8SqrtRaw_Lambda_181::call((*this).square_root, input_bits);
            let actual_root = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset(8i32.wrapping_add(lane) as isize),
            );
            RunWasm_F16x8SqrtRaw_Lambda_185::call((*this).check_lane, input_bits, expected_root, actual_root);
            RunWasm_F16x8SqrtRaw_Lambda_185::call(
                (*this).check_lane,
                actual_root,
                RunWasm_F16x8SqrtRaw_Lambda_181::call((*this).square_root, expected_root),
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((2i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            RunWasm_F16x8SqrtRaw_Lambda_185::call(
                (*this).check_lane,
                input_bits,
                expected_root,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((3i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                input_bits,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((4i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"input_bits == runner.builder().ReadMemory(&memory[4 * kLanes + lane])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8SqrtRaw_Struct {
    pub input: u16,
    pub expected: u16,
}

pub static RunWasm_F16x8SqrtRaw_rounding_cases: rt::Const<[RunWasm_F16x8SqrtRaw_Struct; 8]> = rt::Const::new([
    RunWasm_F16x8SqrtRaw_Struct { input: 0, expected: 0 },
    RunWasm_F16x8SqrtRaw_Struct { input: 0x8000, expected: 0x8000 },
    RunWasm_F16x8SqrtRaw_Struct { input: 1, expected: 0x0c00 },
    RunWasm_F16x8SqrtRaw_Struct { input: 0x03ff, expected: 0x1fff },
    RunWasm_F16x8SqrtRaw_Struct { input: 0x0401, expected: 0x2000 },
    RunWasm_F16x8SqrtRaw_Struct { input: 0x4000, expected: 0x3da8 },
    RunWasm_F16x8SqrtRaw_Struct { input: 0x7bff, expected: 0x5bff },
    RunWasm_F16x8SqrtRaw_Struct { input: 0x7c00, expected: 0x7c00 },
]);

pub unsafe fn RunF16x8RoundRaw(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    round: Option<unsafe fn(u16) -> u16>,
) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let kLanes: i32 = 8;
    let memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (5i32 * 8) as u32,
        address_type::kI32,
    );
    let input = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let rounded = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                input,
                kExprLocalGet as u8,
                input,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                rounded,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rounded,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((32i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rounded,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((48i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((64i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                input,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 81] as *const u8,
            __size_: 81,
        },
    );
    let check_lane = RunF16x8RoundRaw_Lambda { _empty: 0 };
    let mut offset: usize = 0;
    while offset < rt::len(RunF16x8RoundRaw_kInputs.p()) {
        for lane in 0..kLanes {
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                *(RunF16x8RoundRaw_kInputs.p() as *const u16).add(offset.wrapping_add(lane as usize)),
            );
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(runner as *mut wasm_CommonWasmRunner_43501<i32>),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == runner.Call()");
        for lane in 0..kLanes {
            let input_bits = *(RunF16x8RoundRaw_kInputs.p() as *const u16).add(offset.wrapping_add(lane as usize));
            let expected: u16 = rt::known(round)(input_bits);
            let actual = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(kLanes.wrapping_add(lane) as isize),
            );
            RunF16x8RoundRaw_Lambda::call(&raw const check_lane, input_bits, expected, actual);
            RunF16x8RoundRaw_Lambda::call(
                &raw const check_lane,
                actual,
                rt::known(round)(expected),
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset((2i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            RunF16x8RoundRaw_Lambda::call(
                &raw const check_lane,
                input_bits,
                expected,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset((3i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                input_bits,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset((4i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"input_bits == runner.builder().ReadMemory(&memory[4 * kLanes + lane])");
        }
        offset = offset.wrapping_add(kLanes as usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8RoundRaw_Lambda {
    pub _empty: u8,
}

impl RunF16x8RoundRaw_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, input_bits: u16, expected: u16, actual: u16) {
        if !crate::test_::unittests::wasm::wasm_simd_utils::isnan(expected) {
            let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, actual);
            rt::check!(_cmp, V8_Fatal, c"expected == actual");
            return;
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0x7e00, (actual & 0x7e00) as i32);
        rt::check!(_cmp, V8_Fatal, c"0x7e00 == actual & 0x7e00");
        if !crate::test_::unittests::wasm::wasm_simd_utils::isnan(input_bits) || IsCanonical_u16(input_bits) {
            rt::check!(IsCanonical_u16(actual), V8_Fatal, c"IsCanonical(actual)");
        }
    }
}

pub static RunF16x8RoundRaw_kInputs: rt::Const<[u16; 24]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 0x37ff, 0xb7ff, 0x3800, 0xb800, 0x3801, 0xb801, 0x3e00, 0xbe00, 0x4100, 0xc100, 0x3c00,
    0xbc00, 0x7c00, 0xfc00, 0x7e00, 0xfe00, 0x7c01, 0xfc01, 0x7fff, 0xffff,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8CeilRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_60f9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8CeilRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                286,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                286,
            ),
            unique_ptr_60f9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test>::internal_new_a4f90(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8CeilRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8CeilRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8649);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8CeilRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                286,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                286,
            ),
            unique_ptr_8649::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test>::internal_new_aae08(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8CeilRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8CeilRaw(execution_tier: TestExecutionTier) {
    RunF16x8RoundRaw(execution_tier, kExprF16x8Ceil, Some(CeilF16));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8FloorRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_049d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8FloorRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                290,
            ),
            unique_ptr_049d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test>::internal_new_75a5e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8FloorRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8FloorRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d62);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8FloorRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                290,
            ),
            unique_ptr_1d62::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test>::internal_new_95859(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8FloorRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8FloorRaw(execution_tier: TestExecutionTier) {
    RunF16x8RoundRaw(execution_tier, kExprF16x8Floor, Some(FloorF16));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8TruncRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1400);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8TruncRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                294,
            ),
            unique_ptr_1400::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test>::internal_new_621bc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8TruncRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8TruncRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6255);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8TruncRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                294,
            ),
            unique_ptr_6255::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test>::internal_new_958d7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8TruncRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8TruncRaw(execution_tier: TestExecutionTier) {
    RunF16x8RoundRaw(execution_tier, kExprF16x8Trunc, Some(TruncF16));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test),
    pub Setup: unsafe fn(
        *mut RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8NearestIntRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_903c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8NearestIntRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                298,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                298,
            ),
            unique_ptr_903c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test>::internal_new_06e8a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8NearestIntRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test),
    pub Setup: unsafe fn(
        *mut RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8NearestIntRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e7ae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8NearestIntRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                298,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                298,
            ),
            unique_ptr_e7ae::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test>::internal_new_1aa9b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8NearestIntRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8NearestIntRaw(execution_tier: TestExecutionTier) {
    RunF16x8RoundRaw(execution_tier, kExprF16x8NearestInt, Some(NearestIntF16));
}

pub unsafe fn Eq(a: u16, b: u16) -> i16 {
    (if fp16_ieee_to_fp32_value(a) == fp16_ieee_to_fp32_value(b) { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn Ge(a: u16, b: u16) -> i16 {
    (if fp16_ieee_to_fp32_value(a) >= fp16_ieee_to_fp32_value(b) { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn Gt(a: u16, b: u16) -> i16 {
    (if fp16_ieee_to_fp32_value(a) > fp16_ieee_to_fp32_value(b) { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn Le(a: u16, b: u16) -> i16 {
    (if fp16_ieee_to_fp32_value(a) <= fp16_ieee_to_fp32_value(b) { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn Lt(a: u16, b: u16) -> i16 {
    (if fp16_ieee_to_fp32_value(a) < fp16_ieee_to_fp32_value(b) { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn Ne(a: u16, b: u16) -> i16 {
    (if fp16_ieee_to_fp32_value(a) != fp16_ieee_to_fp32_value(b) { -1i32 } else { 0i32 }) as i16
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Eq(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_613c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Eq".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_613c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test>::internal_new_25423(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Eq_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Ge(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a2d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Ge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_3a2d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test>::internal_new_bdcef(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Ge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Gt(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_90eb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Gt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_90eb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test>::internal_new_3b3b3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Gt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Le(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f6d7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Le".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_f6d7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test>::internal_new_b020e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Le_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Lt(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9de1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Lt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_9de1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test>::internal_new_469f2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Lt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Ne(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_11ed);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Ne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_11ed::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test>::internal_new_fd57a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Ne_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Eq(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ec4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Eq".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_1ec4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test>::internal_new_e767a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Eq_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Ge(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_372e_7372e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Ge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            __Cr_unique_ptr_372e_7372e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test>::internal_new_47bbe(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Ge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Gt(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9293_39293);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Gt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            __Cr_unique_ptr_9293_39293::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test>::internal_new_b91b1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Gt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Le(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f799);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Le".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_f799::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test>::internal_new_fbdf0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Le_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Lt(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e972);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Lt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_e972::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test>::internal_new_ce83a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Lt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Ne(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ec5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Ne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_7ec5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test>::internal_new_29ecc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Ne_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8Eq(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8CompareOpTest(execution_tier, kExprF16x8Eq, Some(Eq));
}

pub unsafe fn RunWasm_F16x8Ge(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8CompareOpTest(execution_tier, kExprF16x8Ge, Some(Ge));
}

pub unsafe fn RunWasm_F16x8Gt(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8CompareOpTest(execution_tier, kExprF16x8Gt, Some(Gt));
}

pub unsafe fn RunWasm_F16x8Le(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8CompareOpTest(execution_tier, kExprF16x8Le, Some(Le));
}

pub unsafe fn RunWasm_F16x8Lt(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8CompareOpTest(execution_tier, kExprF16x8Lt, Some(Lt));
}

pub unsafe fn RunWasm_F16x8Ne(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8CompareOpTest(execution_tier, kExprF16x8Ne, Some(Ne));
}

pub unsafe fn Add(a: f32, b: f32) -> f32 { a + b }

pub unsafe fn Sub(a: f32, b: f32) -> f32 { a - b }

pub unsafe fn Mul(a: f32, b: f32) -> f32 { a * b }

pub unsafe fn AddF16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(Add(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

pub unsafe fn DivF16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(Divide_f32(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

pub unsafe fn MaxF16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(JSMax_f32(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

pub unsafe fn MinF16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(JSMin_f32(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

pub unsafe fn MulF16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(Mul(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

pub unsafe fn PmaxF16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(Maximum_f32(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

pub unsafe fn PminF16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(Minimum_f32(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Add(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8046);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_8046::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test>::internal_new_56a6a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Add_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Div(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_281b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Div".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_281b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test>::internal_new_685a5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Div_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Max(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c87);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Max".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_1c87::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test>::internal_new_d25aa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Max_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Min(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9667);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Min".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_9667::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test>::internal_new_1d589(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Min_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Mul(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_64be);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Mul".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_64be::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test>::internal_new_d89c8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Mul_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Pmax(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_89fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Pmax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_89fa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test>::internal_new_18f24(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Pmax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Pmin(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_416d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Pmin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_416d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test>::internal_new_de702(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Pmin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Sub(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_025a_7025a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            __Cr_unique_ptr_025a_7025a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test>::internal_new_03052(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Sub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Add(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7bf0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_7bf0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test>::internal_new_6a8c3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Add_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Div(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4357_d4357);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Div".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            __Cr_unique_ptr_4357_d4357::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test>::internal_new_b2a08(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Div_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Max(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7eb6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Max".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_7eb6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test>::internal_new_2cb7e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Max_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Min(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5da8_35da8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Min".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            __Cr_unique_ptr_5da8_35da8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test>::internal_new_caa3c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Min_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Mul(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d291);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Mul".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_d291::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test>::internal_new_5e9973ae963e9d19(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Mul_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Pmax(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fc1a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Pmax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_fc1a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test>::internal_new_97c3e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Pmax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Pmin(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d9e1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Pmin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_d9e1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test>::internal_new_106b5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Pmin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Sub(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2dfb_e2dfb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                348,
            ),
            __Cr_unique_ptr_2dfb_e2dfb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test>::internal_new_a22b2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Sub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8Add(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8BinOpTest(execution_tier, kExprF16x8Add, Some(AddF16));
}

pub unsafe fn RunWasm_F16x8Div(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8BinOpTest(execution_tier, kExprF16x8Div, Some(DivF16));
}

pub unsafe fn RunWasm_F16x8Max(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8BinOpTest(execution_tier, kExprF16x8Max, Some(MaxF16));
}

pub unsafe fn RunWasm_F16x8Min(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8BinOpTest(execution_tier, kExprF16x8Min, Some(MinF16));
}

pub unsafe fn RunWasm_F16x8Mul(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8BinOpTest(execution_tier, kExprF16x8Mul, Some(MulF16));
}

pub unsafe fn RunWasm_F16x8Pmax(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8BinOpTest(execution_tier, kExprF16x8Pmax, Some(PmaxF16));
}

pub unsafe fn RunWasm_F16x8Pmin(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8BinOpTest(execution_tier, kExprF16x8Pmin, Some(PminF16));
}

pub unsafe fn RunWasm_F16x8Sub(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    RunF16x8BinOpTest(execution_tier, kExprF16x8Sub, Some(SubF16));
}

pub unsafe fn SubF16(a: u16, b: u16) -> u16 {
    fp16_ieee_from_fp32_value(Sub(fp16_ieee_to_fp32_value(a), fp16_ieee_to_fp32_value(b)))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8AddRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5060);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8AddRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                353,
            ),
            unique_ptr_5060::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test>::internal_new_a3c27(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8AddRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8AddRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9574);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8AddRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                353,
            ),
            unique_ptr_9574::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test>::internal_new_a259d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8AddRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8AddRaw(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    let kLanes: i32 = 8;
    // Two inputs and three outputs: a+b, a+a, and (a+b)+a.
    let mut memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (5i32 * 8) as u32,
        address_type::kI32,
    );
    let lhs = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let rhs = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let sum = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                lhs,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                rhs,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                sum,
                kExprI32Const as u8,
                ((32i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                sum,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((48i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((64i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                sum,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 82] as *const u8,
            __size_: 82,
        },
    );
    let mut check_lane = RunWasm_F16x8AddRaw_Lambda_376 { _empty: 0 };
    let check = RunWasm_F16x8AddRaw_Lambda_390 { r, memory: &raw mut memory, check_lane: &raw mut check_lane };
    // Raw bits avoid splat conversions quieting NaNs or hiding subnormals.
    let mut i: usize = 0;
    while i < rt::len(RunWasm_F16x8AddRaw_inputs.p()) {
        let mut j: usize = 0;
        while j < rt::len(RunWasm_F16x8AddRaw_inputs.p()) {
            for lane in 0..kLanes {
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(lane as isize),
                    *(RunWasm_F16x8AddRaw_inputs.p() as *const u16)
                        .add(i.wrapping_add(lane as usize) % rt::len(RunWasm_F16x8AddRaw_inputs.p())),
                );
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(kLanes.wrapping_add(lane) as isize),
                    *(RunWasm_F16x8AddRaw_inputs.p() as *const u16).add(
                        j.wrapping_add(3i32.wrapping_mul(lane) as usize) % rt::len(RunWasm_F16x8AddRaw_inputs.p()),
                    ),
                );
            }
            RunWasm_F16x8AddRaw_Lambda_390::call(&raw const check);
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(kLanes as usize);
    }
    rt::local!(rng, RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(rng, (*v8_flags.p()).random_seed.to_i32() as isize);
    for _ in 0..512i32 {
        for lane in 0..2i32 * 8 {
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::NextInt_i32(rng, 65536) as u16,
            );
        }
        RunWasm_F16x8AddRaw_Lambda_390::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8AddRaw_Lambda_376 {
    pub _empty: u8,
}

impl RunWasm_F16x8AddRaw_Lambda_376 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: u16, b: u16, expected: u16, actual: u16) {
        if !crate::test_::unittests::wasm::wasm_simd_utils::isnan(expected) {
            // Includes the sign of zero.
            let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, actual);
            rt::check!(_cmp, V8_Fatal, c"expected == actual");
            return;
        }
        // The reference FP32-to-FP16 conversion canonicalizes NaNs. Check raw
        // operands instead: Wasm requires a canonical NaN if all NaN inputs are
        // canonical, and otherwise permits any arithmetic (quiet) NaN.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0x7e00, (actual & 0x7e00) as i32);
        rt::check!(_cmp, V8_Fatal, c"0x7e00 == actual & 0x7e00");
        if (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(a) || IsCanonical_u16(a))
            && (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(b) || IsCanonical_u16(b))
        {
            rt::check!(IsCanonical_u16(actual), V8_Fatal, c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8AddRaw_Lambda_390 {
    pub r: *mut wasm_WasmRunner_2f23b<i32>,
    pub memory: *mut *mut u16,
    pub check_lane: *mut RunWasm_F16x8AddRaw_Lambda_376,
}

impl RunWasm_F16x8AddRaw_Lambda_390 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11((*this).r as *mut wasm_CommonWasmRunner_43501<i32>),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
        for lane in 0..8i32 {
            let a = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).r as *mut WasmRunnerBase),
                (*(*this).memory).offset(lane as isize),
            );
            let b = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).r as *mut WasmRunnerBase),
                (*(*this).memory).offset(8i32.wrapping_add(lane) as isize),
            );
            let expected_sum = AddF16(a, b);
            let actual_sum = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).r as *mut WasmRunnerBase),
                (*(*this).memory).offset((2i32 * 8).wrapping_add(lane) as isize),
            );
            RunWasm_F16x8AddRaw_Lambda_376::call((*this).check_lane, a, b, expected_sum, actual_sum);
            RunWasm_F16x8AddRaw_Lambda_376::call(
                (*this).check_lane,
                a,
                a,
                AddF16(a, a),
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).r as *mut WasmRunnerBase),
                    (*(*this).memory).offset((3i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            // Use the already-checked intermediate's actual NaN class.
            RunWasm_F16x8AddRaw_Lambda_376::call(
                (*this).check_lane,
                actual_sum,
                a,
                AddF16(expected_sum, a),
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).r as *mut WasmRunnerBase),
                    (*(*this).memory).offset((4i32 * 8).wrapping_add(lane) as isize),
                ),
            );
        }
    }
}

/// Raw bits avoid splat conversions quieting NaNs or hiding subnormals.
/// Quiet NaNs
pub static RunWasm_F16x8AddRaw_inputs: rt::Const<[u16; 33]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x0401, 0x8401, 0x1000, 0x9000, 0x3bff, 0x3c00, 0xbc00,
    0x3c01, 0xbc01, 0x4000, 0xc000, 0x7bff, 0xfbff, 0x7c00, 0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00, 0xfe00,
    0x7e55, 0xfe55, 0x7fff, 0xffff,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8SubRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2818);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8SubRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                439,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                439,
            ),
            unique_ptr_2818::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test>::internal_new_00ff4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8SubRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8SubRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_60fb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8SubRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                439,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                439,
            ),
            unique_ptr_60fb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test>::internal_new_1f579(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8SubRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8SubRaw(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let kLanes: i32 = 8;
    let mut memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (10i32 * 8) as u32,
        address_type::kI32,
    );
    let lhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let rhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let difference = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                lhs,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                rhs,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sub) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sub) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                difference,
                kExprI32Const as u8,
                ((32i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                difference,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((48i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sub) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sub) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((64i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rhs,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sub) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sub) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((80i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((80i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                difference,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sub) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sub) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((96i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((96i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sub) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sub) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((112i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((112i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sub) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Sub) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((128i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((144i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((144i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 176] as *const u8,
            __size_: 176,
        },
    );
    let mut check_lane = RunWasm_F16x8SubRaw_Lambda_473 { _empty: 0 };
    let check = RunWasm_F16x8SubRaw_Lambda_485 { runner, memory: &raw mut memory, check_lane: &raw mut check_lane };
    let mut left: usize = 0;
    while left < rt::len(RunWasm_F16x8SubRaw_inputs.p()) {
        let mut right: usize = 0;
        while right < rt::len(RunWasm_F16x8SubRaw_inputs.p()) {
            for lane in 0..kLanes {
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(lane as isize),
                    *(RunWasm_F16x8SubRaw_inputs.p() as *const u16)
                        .add(left.wrapping_add(lane as usize) % rt::len(RunWasm_F16x8SubRaw_inputs.p())),
                );
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(kLanes.wrapping_add(lane) as isize),
                    *(RunWasm_F16x8SubRaw_inputs.p() as *const u16).add(
                        right.wrapping_add(3i32.wrapping_mul(lane) as usize) % rt::len(RunWasm_F16x8SubRaw_inputs.p()),
                    ),
                );
            }
            RunWasm_F16x8SubRaw_Lambda_485::call(&raw const check);
            right = right.wrapping_add(1);
        }
        left = left.wrapping_add(kLanes as usize);
    }
    rt::local!(rng, RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(rng, (*v8_flags.p()).random_seed.to_i32() as isize);
    for _ in 0..512i32 {
        for lane in 0..2i32 * 8 {
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::NextInt_i32(rng, 65536) as u16,
            );
        }
        RunWasm_F16x8SubRaw_Lambda_485::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8SubRaw_Lambda_473 {
    pub _empty: u8,
}

impl RunWasm_F16x8SubRaw_Lambda_473 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_bits: u16, rhs_bits: u16, expected: u16, actual: u16) {
        if !crate::test_::unittests::wasm::wasm_simd_utils::isnan(expected) {
            let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, actual);
            rt::check!(_cmp, V8_Fatal, c"expected == actual");
            return;
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0x7e00, (actual & 0x7e00) as i32);
        rt::check!(_cmp, V8_Fatal, c"0x7e00 == actual & 0x7e00");
        if (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(lhs_bits) || IsCanonical_u16(lhs_bits))
            && (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(rhs_bits) || IsCanonical_u16(rhs_bits))
        {
            rt::check!(IsCanonical_u16(actual), V8_Fatal, c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8SubRaw_Lambda_485 {
    pub runner: *mut wasm_WasmRunner_2f23b<i32>,
    pub memory: *mut *mut u16,
    pub check_lane: *mut RunWasm_F16x8SubRaw_Lambda_473,
}

impl RunWasm_F16x8SubRaw_Lambda_485 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(
                (*this).runner as *mut wasm_CommonWasmRunner_43501<i32>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == runner.Call()");
        for lane in 0..8i32 {
            let lhs_bits = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset(lane as isize),
            );
            let rhs_bits = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset(8i32.wrapping_add(lane) as isize),
            );
            let expected_difference = SubF16(lhs_bits, rhs_bits);
            let actual_difference = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset((2i32 * 8).wrapping_add(lane) as isize),
            );
            RunWasm_F16x8SubRaw_Lambda_473::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                expected_difference,
                actual_difference,
            );
            RunWasm_F16x8SubRaw_Lambda_473::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                SubF16(lhs_bits, lhs_bits),
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((3i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            RunWasm_F16x8SubRaw_Lambda_473::call(
                (*this).check_lane,
                rhs_bits,
                lhs_bits,
                SubF16(rhs_bits, lhs_bits),
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((4i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            RunWasm_F16x8SubRaw_Lambda_473::call(
                (*this).check_lane,
                lhs_bits,
                actual_difference,
                SubF16(lhs_bits, expected_difference),
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((5i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            {
                let mut t_1 = rt::room!([i32; 2]);
                *(&raw mut t_1 as *mut i32) = 6;
                *(&raw mut t_1 as *mut i32).add(1) = 7;
                let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
                for slot in rt::values(range_1.begin(), range_1.end()) {
                    RunWasm_F16x8SubRaw_Lambda_473::call(
                        (*this).check_lane,
                        lhs_bits,
                        rhs_bits,
                        expected_difference,
                        TestingModuleBuilder::ReadMemory::<u16>(
                            WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                            (*(*this).memory).offset(slot.wrapping_mul(8).wrapping_add(lane) as isize),
                        ),
                    );
                }
            }
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                lhs_bits,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((8i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"lhs_bits == runner.builder().ReadMemory(&memory[8 * kLanes + lane])");
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                rhs_bits,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((9i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"rhs_bits == runner.builder().ReadMemory(&memory[9 * kLanes + lane])");
        }
    }
}

pub static RunWasm_F16x8SubRaw_inputs: rt::Const<[u16; 33]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x0401, 0x8401, 0x1000, 0x9000, 0x3bff, 0x3c00, 0xbc00,
    0x3c01, 0xbc01, 0x4000, 0xc000, 0x7bff, 0xfbff, 0x7c00, 0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00, 0xfe00,
    0x7e55, 0xfe55, 0x7fff, 0xffff,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8MulRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd08);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8MulRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                540,
            ),
            unique_ptr_fd08::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test>::internal_new_5f729(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8MulRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8MulRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9d42);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8MulRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                540,
            ),
            unique_ptr_9d42::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test>::internal_new_b2308(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8MulRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8MulRaw(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let kLanes: i32 = 8;
    let mut memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (9i32 * 8) as u32,
        address_type::kI32,
    );
    let lhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let rhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let product = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                lhs,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                rhs,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Mul) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Mul) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                product,
                kExprI32Const as u8,
                ((32i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                product,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((48i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Mul) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Mul) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((64i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                product,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Mul) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Mul) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((80i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((80i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Mul) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Mul) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((96i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((96i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Mul) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Mul) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((112i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((112i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((128i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 158] as *const u8,
            __size_: 158,
        },
    );
    let mut check_lane = RunWasm_F16x8MulRaw_Lambda_571 { _empty: 0 };
    let check = RunWasm_F16x8MulRaw_Lambda_583 { runner, memory: &raw mut memory, check_lane: &raw mut check_lane };
    for lane in 0..kLanes {
        let test = (RunWasm_F16x8MulRaw_rounding_cases.p() as *const RunWasm_F16x8MulRaw_Struct).offset(lane as isize);
        let _cmp = base_CmpEQImpl_T_T_424_eb435((*test).expected, MulF16((*test).lhs, (*test).rhs));
        rt::check!(_cmp, V8_Fatal, c"test.expected == MulF16(test.lhs, test.rhs)");
        TestingModuleBuilder::WriteMemory::<u16>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            memory.offset(lane as isize),
            (*test).lhs,
        );
        TestingModuleBuilder::WriteMemory::<u16>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            memory.offset(kLanes.wrapping_add(lane) as isize),
            (*test).rhs,
        );
    }
    RunWasm_F16x8MulRaw_Lambda_583::call(&raw const check);
    for lane in 0..kLanes {
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            (*(RunWasm_F16x8MulRaw_rounding_cases.p() as *const RunWasm_F16x8MulRaw_Struct).offset(lane as isize))
                .expected,
            TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset((2i32 * 8).wrapping_add(lane) as isize),
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"rounding_cases[lane].expected == runner.builder().ReadMemory(&memory[2 * kLanes + lane])"
        );
    }
    let mut left: usize = 0;
    while left < rt::len(RunWasm_F16x8MulRaw_inputs.p()) {
        let mut right: usize = 0;
        while right < rt::len(RunWasm_F16x8MulRaw_inputs.p()) {
            for lane in 0..kLanes {
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(lane as isize),
                    *(RunWasm_F16x8MulRaw_inputs.p() as *const u16)
                        .add(left.wrapping_add(lane as usize) % rt::len(RunWasm_F16x8MulRaw_inputs.p())),
                );
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(kLanes.wrapping_add(lane) as isize),
                    *(RunWasm_F16x8MulRaw_inputs.p() as *const u16).add(
                        right.wrapping_add(3i32.wrapping_mul(lane) as usize) % rt::len(RunWasm_F16x8MulRaw_inputs.p()),
                    ),
                );
            }
            RunWasm_F16x8MulRaw_Lambda_583::call(&raw const check);
            right = right.wrapping_add(1);
        }
        left = left.wrapping_add(kLanes as usize);
    }
    rt::local!(rng, RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(rng, (*v8_flags.p()).random_seed.to_i32() as isize);
    for _ in 0..512i32 {
        for lane in 0..2i32 * 8 {
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::NextInt_i32(rng, 65536) as u16,
            );
        }
        RunWasm_F16x8MulRaw_Lambda_583::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8MulRaw_Lambda_571 {
    pub _empty: u8,
}

impl RunWasm_F16x8MulRaw_Lambda_571 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_bits: u16, rhs_bits: u16, expected: u16, actual: u16) {
        if !crate::test_::unittests::wasm::wasm_simd_utils::isnan(expected) {
            let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, actual);
            rt::check!(_cmp, V8_Fatal, c"expected == actual");
            return;
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0x7e00, (actual & 0x7e00) as i32);
        rt::check!(_cmp, V8_Fatal, c"0x7e00 == actual & 0x7e00");
        if (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(lhs_bits) || IsCanonical_u16(lhs_bits))
            && (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(rhs_bits) || IsCanonical_u16(rhs_bits))
        {
            rt::check!(IsCanonical_u16(actual), V8_Fatal, c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8MulRaw_Lambda_583 {
    pub runner: *mut wasm_WasmRunner_2f23b<i32>,
    pub memory: *mut *mut u16,
    pub check_lane: *mut RunWasm_F16x8MulRaw_Lambda_571,
}

impl RunWasm_F16x8MulRaw_Lambda_583 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(
                (*this).runner as *mut wasm_CommonWasmRunner_43501<i32>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == runner.Call()");
        for lane in 0..8i32 {
            let lhs_bits = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset(lane as isize),
            );
            let rhs_bits = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset(8i32.wrapping_add(lane) as isize),
            );
            let expected_product = MulF16(lhs_bits, rhs_bits);
            let actual_product = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset((2i32 * 8).wrapping_add(lane) as isize),
            );
            RunWasm_F16x8MulRaw_Lambda_571::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                expected_product,
                actual_product,
            );
            RunWasm_F16x8MulRaw_Lambda_571::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                MulF16(lhs_bits, lhs_bits),
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((3i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            RunWasm_F16x8MulRaw_Lambda_571::call(
                (*this).check_lane,
                lhs_bits,
                actual_product,
                MulF16(lhs_bits, expected_product),
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((4i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            {
                let mut t_1 = rt::room!([i32; 2]);
                *(&raw mut t_1 as *mut i32) = 5;
                *(&raw mut t_1 as *mut i32).add(1) = 6;
                let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
                for slot in rt::values(range_1.begin(), range_1.end()) {
                    RunWasm_F16x8MulRaw_Lambda_571::call(
                        (*this).check_lane,
                        lhs_bits,
                        rhs_bits,
                        expected_product,
                        TestingModuleBuilder::ReadMemory::<u16>(
                            WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                            (*(*this).memory).offset(slot.wrapping_mul(8).wrapping_add(lane) as isize),
                        ),
                    );
                }
            }
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                lhs_bits,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((7i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"lhs_bits == runner.builder().ReadMemory(&memory[7 * kLanes + lane])");
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                rhs_bits,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((8i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"rhs_bits == runner.builder().ReadMemory(&memory[8 * kLanes + lane])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8MulRaw_Struct {
    pub lhs: u16,
    pub rhs: u16,
    pub expected: u16,
}

pub static RunWasm_F16x8MulRaw_rounding_cases: rt::Const<[RunWasm_F16x8MulRaw_Struct; 8]> = rt::Const::new([
    RunWasm_F16x8MulRaw_Struct { lhs: 1, rhs: 0x3800, expected: 0 },
    RunWasm_F16x8MulRaw_Struct { lhs: 3, rhs: 0x3800, expected: 2 },
    RunWasm_F16x8MulRaw_Struct { lhs: 0x8001, rhs: 0x3800, expected: 0x8000 },
    RunWasm_F16x8MulRaw_Struct { lhs: 0x03ff, rhs: 0x3c01, expected: 0x0400 },
    RunWasm_F16x8MulRaw_Struct { lhs: 0x0400, rhs: 0x3bff, expected: 0x0400 },
    RunWasm_F16x8MulRaw_Struct { lhs: 0x3e00, rhs: 0x3c01, expected: 0x3e02 },
    RunWasm_F16x8MulRaw_Struct { lhs: 0x3e00, rhs: 0x3c03, expected: 0x3e04 },
    RunWasm_F16x8MulRaw_Struct { lhs: 0x7bff, rhs: 0x3c01, expected: 0x7c00 },
]);

pub static RunWasm_F16x8MulRaw_inputs: rt::Const<[u16; 40]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 2, 0x8002, 3, 0x8003, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x0401, 0x8401, 0x3800, 0xb800, 0x3bff,
    0xbbff, 0x3c00, 0xbc00, 0x3c01, 0xbc01, 0x3c03, 0xbc03, 0x3e00, 0xbe00, 0x4000, 0xc000, 0x7bff, 0xfbff, 0x7c00,
    0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00, 0xfe00, 0x7e55, 0xfe55,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8DivRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e62);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8DivRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                657,
            ),
            unique_ptr_1e62::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test>::internal_new_2e4bd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8DivRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8DivRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b3b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8DivRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                657,
            ),
            unique_ptr_1b3b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test>::internal_new_61f2c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8DivRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8DivRaw(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let kLanes: i32 = 8;
    let mut memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (10i32 * 8) as u32,
        address_type::kI32,
    );
    let lhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let rhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let quotient = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                lhs,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                rhs,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Div) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Div) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                quotient,
                kExprI32Const as u8,
                ((32i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                quotient,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((48i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Div) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Div) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((64i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                quotient,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Div) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Div) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((80i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((80i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Div) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Div) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((96i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((96i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Div) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Div) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((112i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((112i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rhs,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Div) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Div) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((128i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((144i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((144i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 176] as *const u8,
            __size_: 176,
        },
    );
    let mut divide = RunWasm_F16x8DivRaw_Lambda_691 { _empty: 0 };
    let mut check_lane = RunWasm_F16x8DivRaw_Lambda_696 { _empty: 0 };
    let check = RunWasm_F16x8DivRaw_Lambda_708 {
        runner,
        memory: &raw mut memory,
        divide: &raw mut divide,
        check_lane: &raw mut check_lane,
    };
    for lane in 0..kLanes {
        let test = (RunWasm_F16x8DivRaw_rounding_cases.p() as *const RunWasm_F16x8DivRaw_Struct).offset(lane as isize);
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            (*test).expected,
            RunWasm_F16x8DivRaw_Lambda_691::call(&raw const divide, (*test).lhs, (*test).rhs),
        );
        rt::check!(_cmp, V8_Fatal, c"test.expected == divide(test.lhs, test.rhs)");
        TestingModuleBuilder::WriteMemory::<u16>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            memory.offset(lane as isize),
            (*test).lhs,
        );
        TestingModuleBuilder::WriteMemory::<u16>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            memory.offset(kLanes.wrapping_add(lane) as isize),
            (*test).rhs,
        );
    }
    RunWasm_F16x8DivRaw_Lambda_708::call(&raw const check);
    for lane in 0..kLanes {
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            (*(RunWasm_F16x8DivRaw_rounding_cases.p() as *const RunWasm_F16x8DivRaw_Struct).offset(lane as isize))
                .expected,
            TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset((2i32 * 8).wrapping_add(lane) as isize),
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"rounding_cases[lane].expected == runner.builder().ReadMemory(&memory[2 * kLanes + lane])"
        );
    }
    let mut left: usize = 0;
    while left < rt::len(RunWasm_F16x8DivRaw_inputs.p()) {
        let mut right: usize = 0;
        while right < rt::len(RunWasm_F16x8DivRaw_inputs.p()) {
            for lane in 0..kLanes {
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(lane as isize),
                    *(RunWasm_F16x8DivRaw_inputs.p() as *const u16)
                        .add(left.wrapping_add(lane as usize) % rt::len(RunWasm_F16x8DivRaw_inputs.p())),
                );
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(kLanes.wrapping_add(lane) as isize),
                    *(RunWasm_F16x8DivRaw_inputs.p() as *const u16).add(
                        right.wrapping_add(3i32.wrapping_mul(lane) as usize) % rt::len(RunWasm_F16x8DivRaw_inputs.p()),
                    ),
                );
            }
            RunWasm_F16x8DivRaw_Lambda_708::call(&raw const check);
            right = right.wrapping_add(1);
        }
        left = left.wrapping_add(kLanes as usize);
    }
    rt::local!(rng, RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(rng, (*v8_flags.p()).random_seed.to_i32() as isize);
    for _ in 0..512i32 {
        for lane in 0..2i32 * 8 {
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::NextInt_i32(rng, 65536) as u16,
            );
        }
        RunWasm_F16x8DivRaw_Lambda_708::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8DivRaw_Lambda_691 {
    pub _empty: u8,
}

impl RunWasm_F16x8DivRaw_Lambda_691 {
    #[inline]
    pub unsafe fn call(this: *const Self, numerator: u16, denominator: u16) -> u16 {
        let lhs_value = fp16_ieee_to_fp32_value(numerator) as f64;
        let rhs_value = fp16_ieee_to_fp32_value(denominator) as f64;
        DoubleToFloat16(lhs_value / rhs_value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8DivRaw_Lambda_696 {
    pub _empty: u8,
}

impl RunWasm_F16x8DivRaw_Lambda_696 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_bits: u16, rhs_bits: u16, expected: u16, actual: u16) {
        if !crate::test_::unittests::wasm::wasm_simd_utils::isnan(expected) {
            let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, actual);
            rt::check!(_cmp, V8_Fatal, c"expected == actual");
            return;
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0x7e00, (actual & 0x7e00) as i32);
        rt::check!(_cmp, V8_Fatal, c"0x7e00 == actual & 0x7e00");
        if (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(lhs_bits) || IsCanonical_u16(lhs_bits))
            && (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(rhs_bits) || IsCanonical_u16(rhs_bits))
        {
            rt::check!(IsCanonical_u16(actual), V8_Fatal, c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8DivRaw_Lambda_708 {
    pub runner: *mut wasm_WasmRunner_2f23b<i32>,
    pub memory: *mut *mut u16,
    pub divide: *mut RunWasm_F16x8DivRaw_Lambda_691,
    pub check_lane: *mut RunWasm_F16x8DivRaw_Lambda_696,
}

impl RunWasm_F16x8DivRaw_Lambda_708 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(
                (*this).runner as *mut wasm_CommonWasmRunner_43501<i32>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == runner.Call()");
        for lane in 0..8i32 {
            let lhs_bits = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset(lane as isize),
            );
            let rhs_bits = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset(8i32.wrapping_add(lane) as isize),
            );
            let expected_quotient = RunWasm_F16x8DivRaw_Lambda_691::call((*this).divide, lhs_bits, rhs_bits);
            let actual_quotient = TestingModuleBuilder::ReadMemory::<u16>(
                WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                (*(*this).memory).offset((2i32 * 8).wrapping_add(lane) as isize),
            );
            RunWasm_F16x8DivRaw_Lambda_696::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                expected_quotient,
                actual_quotient,
            );
            RunWasm_F16x8DivRaw_Lambda_696::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                RunWasm_F16x8DivRaw_Lambda_691::call((*this).divide, lhs_bits, lhs_bits),
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((3i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            RunWasm_F16x8DivRaw_Lambda_696::call(
                (*this).check_lane,
                lhs_bits,
                actual_quotient,
                RunWasm_F16x8DivRaw_Lambda_691::call((*this).divide, lhs_bits, expected_quotient),
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((4i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            {
                let mut t_1 = rt::room!([i32; 2]);
                *(&raw mut t_1 as *mut i32) = 5;
                *(&raw mut t_1 as *mut i32).add(1) = 6;
                let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
                for slot in rt::values(range_1.begin(), range_1.end()) {
                    RunWasm_F16x8DivRaw_Lambda_696::call(
                        (*this).check_lane,
                        lhs_bits,
                        rhs_bits,
                        expected_quotient,
                        TestingModuleBuilder::ReadMemory::<u16>(
                            WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                            (*(*this).memory).offset(slot.wrapping_mul(8).wrapping_add(lane) as isize),
                        ),
                    );
                }
            }
            RunWasm_F16x8DivRaw_Lambda_696::call(
                (*this).check_lane,
                rhs_bits,
                lhs_bits,
                RunWasm_F16x8DivRaw_Lambda_691::call((*this).divide, rhs_bits, lhs_bits),
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((7i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                lhs_bits,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((8i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"lhs_bits == runner.builder().ReadMemory(&memory[8 * kLanes + lane])");
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                rhs_bits,
                TestingModuleBuilder::ReadMemory::<u16>(
                    WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
                    (*(*this).memory).offset((9i32 * 8).wrapping_add(lane) as isize),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"rhs_bits == runner.builder().ReadMemory(&memory[9 * kLanes + lane])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_F16x8DivRaw_Struct {
    pub lhs: u16,
    pub rhs: u16,
    pub expected: u16,
}

pub static RunWasm_F16x8DivRaw_rounding_cases: rt::Const<[RunWasm_F16x8DivRaw_Struct; 8]> = rt::Const::new([
    RunWasm_F16x8DivRaw_Struct { lhs: 1, rhs: 0x4000, expected: 0 },
    RunWasm_F16x8DivRaw_Struct { lhs: 3, rhs: 0x4000, expected: 2 },
    RunWasm_F16x8DivRaw_Struct { lhs: 0x8001, rhs: 0x4000, expected: 0x8000 },
    RunWasm_F16x8DivRaw_Struct { lhs: 0x0400, rhs: 0x3c01, expected: 0x03ff },
    RunWasm_F16x8DivRaw_Struct { lhs: 0x0400, rhs: 0x3bff, expected: 0x0401 },
    RunWasm_F16x8DivRaw_Struct { lhs: 0x3c00, rhs: 0x4200, expected: 0x3555 },
    RunWasm_F16x8DivRaw_Struct { lhs: 0x3c00, rhs: 0x3c01, expected: 0x3bfe },
    RunWasm_F16x8DivRaw_Struct { lhs: 0x7bff, rhs: 0x3800, expected: 0x7c00 },
]);

pub static RunWasm_F16x8DivRaw_inputs: rt::Const<[u16; 48]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 2, 0x8002, 3, 0x8003, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x0401, 0x8401, 0x3800, 0xb800, 0x3bff,
    0xbbff, 0x3c00, 0xbc00, 0x3c01, 0xbc01, 0x3c03, 0xbc03, 0x3e00, 0xbe00, 0x4000, 0xc000, 0x7bff, 0xfbff, 0x7c00,
    0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00, 0xfe00, 0x7e55, 0xfe55, 0x3555, 0xb555, 0x4200, 0xc200, 0x6800,
    0xe800, 0x7800, 0xf800,
]);

pub unsafe fn RunF16x8PminPmaxRaw(execution_tier: TestExecutionTier, is_min: bool) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let kLanes: i32 = 8;
    let mut memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (11i32 * 8) as u32,
        address_type::kI32,
    );
    let lhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let rhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let result = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let opcode: WasmOpcode = if is_min { kExprF16x8Pmin } else { kExprF16x8Pmax };
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                lhs,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                rhs,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                result,
                kExprI32Const as u8,
                ((32i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                result,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((48i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rhs,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((64i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((80i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((80i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rhs,
                kExprLocalGet as u8,
                result,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((96i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((96i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((112i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((112i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((128i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((144i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((144i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                lhs,
                kExprI32Const as u8,
                ((160i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((160i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                lhs,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 210] as *const u8,
            __size_: 210,
        },
    );
    let native = UseAvx10_1() && (execution_tier == test_execution_tier::kLiftoff || CpuFeatures::IsSupported(F16C));
    let mut check_lane = RunF16x8PminPmaxRaw_Lambda_830 { is_min, native };
    let check = RunF16x8PminPmaxRaw_Lambda_842 { runner, memory: &raw mut memory, check_lane: &raw mut check_lane };
    let mut left: usize = 0;
    while left < rt::len(RunF16x8PminPmaxRaw_inputs.p()) {
        let mut right: usize = 0;
        while right < rt::len(RunF16x8PminPmaxRaw_inputs.p()) {
            for lane in 0..kLanes {
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(lane as isize),
                    *(RunF16x8PminPmaxRaw_inputs.p() as *const u16).add(left.wrapping_add(lane as usize)),
                );
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(kLanes.wrapping_add(lane) as isize),
                    *(RunF16x8PminPmaxRaw_inputs.p() as *const u16).add(
                        right.wrapping_add(3i32.wrapping_mul(lane) as usize) % rt::len(RunF16x8PminPmaxRaw_inputs.p()),
                    ),
                );
            }
            RunF16x8PminPmaxRaw_Lambda_842::call(&raw const check);
            right = right.wrapping_add(1);
        }
        left = left.wrapping_add(kLanes as usize);
    }
    rt::local!(rng, RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(rng, (*v8_flags.p()).random_seed.to_i32() as isize);
    for _ in 0..512i32 {
        for lane in 0..2i32 * 8 {
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::NextInt_i32(rng, 65536) as u16,
            );
        }
        RunF16x8PminPmaxRaw_Lambda_842::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8PminPmaxRaw_Lambda_830 {
    pub is_min: bool,
    pub native: bool,
}

impl RunF16x8PminPmaxRaw_Lambda_830 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_bits: u16, rhs_bits: u16, actual: u16) {
        let lhs_value = fp16_ieee_to_fp32_value(lhs_bits);
        let rhs_value = fp16_ieee_to_fp32_value(rhs_bits);
        let select_rhs: bool = if (*this).is_min { rhs_value < lhs_value } else { lhs_value < rhs_value };
        let expected: u16 = if select_rhs { rhs_bits } else { lhs_bits };
        if (*this).native || !crate::test_::unittests::wasm::wasm_simd_utils::isnan(expected) {
            let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, actual);
            rt::check!(_cmp, V8_Fatal, c"expected == actual");
            return;
        }
        rt::check!(
            actual == expected || (actual & 0x7e00) == 0x7e00,
            V8_Fatal,
            c"actual == expected || (actual & 0x7e00) == 0x7e00"
        );
        if IsCanonical_u16(expected) {
            rt::check!(IsCanonical_u16(actual), V8_Fatal, c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8PminPmaxRaw_Lambda_842 {
    pub runner: *mut wasm_WasmRunner_2f23b<i32>,
    pub memory: *mut *mut u16,
    pub check_lane: *mut RunF16x8PminPmaxRaw_Lambda_830,
}

impl RunF16x8PminPmaxRaw_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(
                (*this).runner as *mut wasm_CommonWasmRunner_43501<i32>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == runner.Call()");
        let mut lane: i32 = 0;
        while lane < 8 {
            let read = RunF16x8PminPmaxRaw_Lambda_call_Lambda {
                runner: (*this).runner,
                memory: (*this).memory,
                lane: &raw mut lane,
            };
            let lhs_bits = RunF16x8PminPmaxRaw_Lambda_call_Lambda::call(&raw const read, 0);
            let rhs_bits = RunF16x8PminPmaxRaw_Lambda_call_Lambda::call(&raw const read, 1);
            RunF16x8PminPmaxRaw_Lambda_830::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                RunF16x8PminPmaxRaw_Lambda_call_Lambda::call(&raw const read, 2),
            );
            RunF16x8PminPmaxRaw_Lambda_830::call(
                (*this).check_lane,
                rhs_bits,
                lhs_bits,
                RunF16x8PminPmaxRaw_Lambda_call_Lambda::call(&raw const read, 3),
            );
            RunF16x8PminPmaxRaw_Lambda_830::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                RunF16x8PminPmaxRaw_Lambda_call_Lambda::call(&raw const read, 4),
            );
            RunF16x8PminPmaxRaw_Lambda_830::call(
                (*this).check_lane,
                rhs_bits,
                RunF16x8PminPmaxRaw_Lambda_call_Lambda::call(&raw const read, 2),
                RunF16x8PminPmaxRaw_Lambda_call_Lambda::call(&raw const read, 5),
            );
            RunF16x8PminPmaxRaw_Lambda_830::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                RunF16x8PminPmaxRaw_Lambda_call_Lambda::call(&raw const read, 6),
            );
            RunF16x8PminPmaxRaw_Lambda_830::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                RunF16x8PminPmaxRaw_Lambda_call_Lambda::call(&raw const read, 7),
            );
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                lhs_bits,
                RunF16x8PminPmaxRaw_Lambda_call_Lambda::call(&raw const read, 8),
            );
            rt::check!(_cmp, V8_Fatal, c"lhs_bits == read(8)");
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                rhs_bits,
                RunF16x8PminPmaxRaw_Lambda_call_Lambda::call(&raw const read, 9),
            );
            rt::check!(_cmp, V8_Fatal, c"rhs_bits == read(9)");
            RunF16x8PminPmaxRaw_Lambda_830::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                RunF16x8PminPmaxRaw_Lambda_call_Lambda::call(&raw const read, 10),
            );
            lane = lane.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8PminPmaxRaw_Lambda_call_Lambda {
    pub runner: *mut wasm_WasmRunner_2f23b<i32>,
    pub memory: *mut *mut u16,
    pub lane: *mut i32,
}

impl RunF16x8PminPmaxRaw_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: i32) -> u16 {
        TestingModuleBuilder::ReadMemory::<u16>(
            WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
            (*(*this).memory).offset(slot.wrapping_mul(8).wrapping_add(*(*this).lane) as isize),
        )
    }
}

pub static RunF16x8PminPmaxRaw_inputs: rt::Const<[u16; 32]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x0401, 0x8401, 0x3800, 0xb800, 0x3bff, 0xbbff, 0x3c00,
    0xbc00, 0x3c01, 0xbc01, 0x4000, 0xc000, 0x7bff, 0xfbff, 0x7c00, 0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00,
    0xfe00, 0x7e55, 0xfe55,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8PminRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b957);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8PminRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                888,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                888,
            ),
            unique_ptr_b957::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test>::internal_new_9aef5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8PminRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8PminRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a69a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8PminRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                888,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                888,
            ),
            unique_ptr_a69a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test>::internal_new_a0829(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8PminRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8PminRaw(execution_tier: TestExecutionTier) { RunF16x8PminPmaxRaw(execution_tier, true); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8PmaxRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f889);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8PmaxRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                892,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                892,
            ),
            unique_ptr_f889::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test>::internal_new_51604(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8PmaxRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8PmaxRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8740);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8PmaxRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                892,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                892,
            ),
            unique_ptr_8740::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test>::internal_new_f88e6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8PmaxRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8PmaxRaw(execution_tier: TestExecutionTier) { RunF16x8PminPmaxRaw(execution_tier, false); }

pub unsafe fn RunF16x8MinMaxRaw(execution_tier: TestExecutionTier, is_min: bool) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(runner, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(runner, execution_tier);
    let _runner = rt::guard(runner);
    let kLanes: i32 = 8;
    let mut memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        (11i32 * 8) as u32,
        address_type::kI32,
    );
    let lhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let rhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let result = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let opcode: WasmOpcode = if is_min { kExprF16x8Min } else { kExprF16x8Max };
    WasmRunnerBase::Build_initializer_list_const_u8(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                lhs,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                rhs,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                result,
                kExprI32Const as u8,
                ((32i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                result,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((48i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rhs,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((64i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((80i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((80i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rhs,
                kExprLocalGet as u8,
                result,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((96i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((96i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((112i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((112i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((128i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((144i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((144i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                rhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                lhs,
                kExprI32Const as u8,
                ((160i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((160i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                lhs,
                kExprLocalGet as u8,
                lhs,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                lhs,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 210] as *const u8,
            __size_: 210,
        },
    );
    let mut check_lane = RunF16x8MinMaxRaw_Lambda_936 { is_min };
    let check = RunF16x8MinMaxRaw_Lambda_949 { runner, memory: &raw mut memory, check_lane: &raw mut check_lane };
    let mut left: usize = 0;
    while left < rt::len(RunF16x8MinMaxRaw_inputs.p()) {
        let mut right: usize = 0;
        while right < rt::len(RunF16x8MinMaxRaw_inputs.p()) {
            for lane in 0..kLanes {
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(lane as isize),
                    *(RunF16x8MinMaxRaw_inputs.p() as *const u16).add(left.wrapping_add(lane as usize)),
                );
                TestingModuleBuilder::WriteMemory::<u16>(
                    WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                    memory.offset(kLanes.wrapping_add(lane) as isize),
                    *(RunF16x8MinMaxRaw_inputs.p() as *const u16).add(
                        right.wrapping_add(3i32.wrapping_mul(lane) as usize) % rt::len(RunF16x8MinMaxRaw_inputs.p()),
                    ),
                );
            }
            RunF16x8MinMaxRaw_Lambda_949::call(&raw const check);
            right = right.wrapping_add(1);
        }
        left = left.wrapping_add(kLanes as usize);
    }
    rt::local!(rng, RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(rng, (*v8_flags.p()).random_seed.to_i32() as isize);
    for _ in 0..512i32 {
        for lane in 0..2i32 * 8 {
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::NextInt_i32(rng, 65536) as u16,
            );
        }
        RunF16x8MinMaxRaw_Lambda_949::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8MinMaxRaw_Lambda_936 {
    pub is_min: bool,
}

impl RunF16x8MinMaxRaw_Lambda_936 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_bits: u16, rhs_bits: u16, actual: u16) {
        let expected: u16 = if (*this).is_min { MinF16(lhs_bits, rhs_bits) } else { MaxF16(lhs_bits, rhs_bits) };
        if !crate::test_::unittests::wasm::wasm_simd_utils::isnan(expected) {
            let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, actual);
            rt::check!(_cmp, V8_Fatal, c"expected == actual");
            return;
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0x7e00, (actual & 0x7e00) as i32);
        rt::check!(_cmp, V8_Fatal, c"0x7e00 == actual & 0x7e00");
        if (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(lhs_bits) || IsCanonical_u16(lhs_bits))
            && (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(rhs_bits) || IsCanonical_u16(rhs_bits))
        {
            rt::check!(IsCanonical_u16(actual), V8_Fatal, c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8MinMaxRaw_Lambda_949 {
    pub runner: *mut wasm_WasmRunner_2f23b<i32>,
    pub memory: *mut *mut u16,
    pub check_lane: *mut RunF16x8MinMaxRaw_Lambda_936,
}

impl RunF16x8MinMaxRaw_Lambda_949 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11(
                (*this).runner as *mut wasm_CommonWasmRunner_43501<i32>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == runner.Call()");
        let mut lane: i32 = 0;
        while lane < 8 {
            let read = RunF16x8MinMaxRaw_Lambda_call_Lambda {
                runner: (*this).runner,
                memory: (*this).memory,
                lane: &raw mut lane,
            };
            let lhs_bits = RunF16x8MinMaxRaw_Lambda_call_Lambda::call(&raw const read, 0);
            let rhs_bits = RunF16x8MinMaxRaw_Lambda_call_Lambda::call(&raw const read, 1);
            RunF16x8MinMaxRaw_Lambda_936::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                RunF16x8MinMaxRaw_Lambda_call_Lambda::call(&raw const read, 2),
            );
            RunF16x8MinMaxRaw_Lambda_936::call(
                (*this).check_lane,
                rhs_bits,
                lhs_bits,
                RunF16x8MinMaxRaw_Lambda_call_Lambda::call(&raw const read, 3),
            );
            RunF16x8MinMaxRaw_Lambda_936::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                RunF16x8MinMaxRaw_Lambda_call_Lambda::call(&raw const read, 4),
            );
            RunF16x8MinMaxRaw_Lambda_936::call(
                (*this).check_lane,
                rhs_bits,
                RunF16x8MinMaxRaw_Lambda_call_Lambda::call(&raw const read, 2),
                RunF16x8MinMaxRaw_Lambda_call_Lambda::call(&raw const read, 5),
            );
            RunF16x8MinMaxRaw_Lambda_936::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                RunF16x8MinMaxRaw_Lambda_call_Lambda::call(&raw const read, 6),
            );
            RunF16x8MinMaxRaw_Lambda_936::call(
                (*this).check_lane,
                lhs_bits,
                rhs_bits,
                RunF16x8MinMaxRaw_Lambda_call_Lambda::call(&raw const read, 7),
            );
            let _cmp =
                base_CmpEQImpl_T_T_424_eb435(lhs_bits, RunF16x8MinMaxRaw_Lambda_call_Lambda::call(&raw const read, 8));
            rt::check!(_cmp, V8_Fatal, c"lhs_bits == read(8)");
            let _cmp =
                base_CmpEQImpl_T_T_424_eb435(rhs_bits, RunF16x8MinMaxRaw_Lambda_call_Lambda::call(&raw const read, 9));
            rt::check!(_cmp, V8_Fatal, c"rhs_bits == read(9)");
            RunF16x8MinMaxRaw_Lambda_936::call(
                (*this).check_lane,
                lhs_bits,
                lhs_bits,
                RunF16x8MinMaxRaw_Lambda_call_Lambda::call(&raw const read, 10),
            );
            lane = lane.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8MinMaxRaw_Lambda_call_Lambda {
    pub runner: *mut wasm_WasmRunner_2f23b<i32>,
    pub memory: *mut *mut u16,
    pub lane: *mut i32,
}

impl RunF16x8MinMaxRaw_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: i32) -> u16 {
        TestingModuleBuilder::ReadMemory::<u16>(
            WasmRunnerBase::builder((*this).runner as *mut WasmRunnerBase),
            (*(*this).memory).offset(slot.wrapping_mul(8).wrapping_add(*(*this).lane) as isize),
        )
    }
}

pub static RunF16x8MinMaxRaw_inputs: rt::Const<[u16; 32]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x0401, 0x8401, 0x3800, 0xb800, 0x3bff, 0xbbff, 0x3c00,
    0xbc00, 0x3c01, 0xbc01, 0x4000, 0xc000, 0x7bff, 0xfbff, 0x7c00, 0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00,
    0xfe00, 0x7fff, 0xffff,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8MinRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5786);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8MinRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                995,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                995,
            ),
            unique_ptr_5786::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test>::internal_new_3a6e9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8MinRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8MinRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd1e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8MinRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                995,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                995,
            ),
            unique_ptr_fd1e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test>::internal_new_9027b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8MinRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8MinRaw(execution_tier: TestExecutionTier) { RunF16x8MinMaxRaw(execution_tier, true); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8MaxRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8a5a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8MaxRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                999,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                999,
            ),
            unique_ptr_8a5a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test>::internal_new_6e70f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8MaxRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8MaxRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c557);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8MaxRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                999,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                999,
            ),
            unique_ptr_c557::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test>::internal_new_00a05(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8MaxRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8MaxRaw(execution_tier: TestExecutionTier) { RunF16x8MinMaxRaw(execution_tier, false); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8ConvertI16x8(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_445f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8ConvertI16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1003,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1003,
            ),
            unique_ptr_445f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test>::internal_new_705fd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8ConvertI16x8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test),
    pub Setup: unsafe fn(
        *mut RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8ConvertI16x8(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4591);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8ConvertI16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1003,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1003,
            ),
            unique_ptr_4591::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test>::internal_new_7369b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8ConvertI16x8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8ConvertI16x8(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, execution_tier);
    let _r = rt::guard(r);
    // Create two output vectors to hold signed and unsigned results.
    let g0 =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    let g1 =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test value, perform conversions, and write the results.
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
                ((ExtractPrefixedOpcodeBytes(kExprF16x8SConvertI16x8) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8SConvertI16x8) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8UConvertI16x8) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8UConvertI16x8) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                1u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 23] as *const u8,
            __size_: 23,
        },
    );
    let range_1 = ValueHelper::int16_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            x as i32,
        );
        let expected_signed = fp16_ieee_from_fp32_value(x as f32);
        let expected_unsigned = fp16_ieee_from_fp32_value(x as u16 as f32);
        let actual0 = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g0,
        ));
        let actual1 = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g1,
        ));
        for i in 0..8i32 {
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                expected_signed,
                Unsigned_i16(*__Cr_array_b7f31::<i16, 8>::op_index(
                    &mut Simd128::to_i16x8(&raw const actual0),
                    i as usize,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"expected_signed == base::bits::Unsigned(actual0.to_i16x8()[i])");
            let _cmp = CmpEQImpl_u16_i16(
                expected_unsigned,
                *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual1), i as usize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected_unsigned == actual1.to_i16x8()[i]");
        }
    }
}

pub unsafe fn ConvertToInt(f16: u16, unsigned_result: bool) -> i16 {
    let f32_ = fp16_ieee_to_fp32_value(f16);
    if isnan(f32_) {
        return 0;
    }
    if unsigned_result {
        if f32_ > kMaxUInt16 as f32 {
            return kMaxUInt16 as i16;
        }
        if f32_ < 0.0 {
            return 0;
        }
        rt::f32_to_u16(f32_) as i16
    } else {
        if f32_ > kMaxInt16 as f32 {
            return kMaxInt16 as i16;
        }
        if f32_ < kMinInt16 as f32 {
            return kMinInt16 as i16;
        }
        rt::f32_to_i16(f32_)
    }
}

/// Tests both signed and unsigned conversion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test_VTABLE.0.0.slots as *const rt::Table;
        // Tests both signed and unsigned conversion.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Tests both signed and unsigned conversion.
        RunWasm_I16x8ConvertF16x8(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3c15);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I16x8ConvertF16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1048,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1048,
            ),
            unique_ptr_3c15::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test>::internal_new_4eb24(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_I16x8ConvertF16x8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test),
    pub Setup: unsafe fn(
        *mut RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test_VTABLE.0.0.slots as *const rt::Table;
        // Tests both signed and unsigned conversion.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Tests both signed and unsigned conversion.
        RunWasm_I16x8ConvertF16x8(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d21b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I16x8ConvertF16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1048,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1048,
            ),
            unique_ptr_d21b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test>::internal_new_06bdf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_I16x8ConvertF16x8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I16x8ConvertF16x8(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f32>);
    wasm_WasmRunner_97b6d::<i32, f32>::wasm_ctor_TestExecutionTier_91_e7d5e(r, execution_tier);
    let _r = rt::guard(r);
    // Create two output vectors to hold signed and unsigned results.
    let g0 =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    let g1 =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    // Build fn to splat test value, perform conversions, and write the results.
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
                ((ExtractPrefixedOpcodeBytes(kExprI16x8SConvertF16x8) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8SConvertF16x8) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprLocalGet as u8,
                temp1,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8UConvertF16x8) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI16x8UConvertF16x8) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                1u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 23] as *const u8,
            __size_: 23,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        if !PlatformCanRepresent::<f32>(x) {
            continue;
        }
        wasm_CommonWasmRunner_ed68f::<i32, f32>::wasm_Call_f32_e05ee(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, f32>,
            x,
        );
        let expected_signed = ConvertToInt(fp16_ieee_from_fp32_value(x), false);
        let expected_unsigned = ConvertToInt(fp16_ieee_from_fp32_value(x), true) as u16;
        let actual0 = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g0,
        ));
        let actual1 = WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g1,
        ));
        for i in 0..8i32 {
            let _cmp = CmpEQImpl_i16_i16(
                expected_signed,
                *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual0), i as usize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected_signed == actual0.to_i16x8()[i]");
            let _cmp = base_CmpEQImpl_T_T_424_eb435(
                expected_unsigned,
                Unsigned_i16(*__Cr_array_b7f31::<i16, 8>::op_index(
                    &mut Simd128::to_i16x8(&raw const actual1),
                    i as usize,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"expected_unsigned == base::bits::Unsigned(actual1.to_i16x8()[i])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8DemoteF32x4Zero(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5592);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8DemoteF32x4Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1079,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1079,
            ),
            unique_ptr_5592::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test>::internal_new_31d13(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF32x4Zero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8DemoteF32x4Zero(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2c3e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8DemoteF32x4Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1079,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1079,
            ),
            unique_ptr_2c3e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test>::internal_new_d7c5e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF32x4Zero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8DemoteF32x4Zero(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f32>);
    wasm_WasmRunner_97b6d::<i32, f32>::wasm_ctor_TestExecutionTier_91_e7d5e(r, execution_tier);
    let _r = rt::guard(r);
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8DemoteF32x4Zero) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8DemoteF32x4Zero) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        wasm_CommonWasmRunner_ed68f::<i32, f32>::wasm_Call_f32_e05ee(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, f32>,
            x,
        );
        let expected = fp16_ieee_from_fp32_value(x);
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..4i32 {
            let actual_lane =
                *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            CheckFloat16LaneResult(x, x, expected, actual_lane, true);
        }
        for i in 4..8i32 {
            let actual_lane =
                *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            CheckFloat16LaneResult(x, x, 0, actual_lane, true);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8DemoteF64x2Zero(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3d1f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8DemoteF64x2Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1103,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1103,
            ),
            unique_ptr_3d1f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test>::internal_new_e47ba(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8DemoteF64x2Zero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8DemoteF64x2Zero(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b0a0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8DemoteF64x2Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1103,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1103,
            ),
            unique_ptr_b0a0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test>::internal_new_3d47f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8DemoteF64x2Zero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8DemoteF64x2Zero(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f64>);
    wasm_WasmRunner_97b6d::<i32, f64>::wasm_ctor_TestExecutionTier_91_e8812(r, execution_tier);
    let _r = rt::guard(r);
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF64x2Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8DemoteF64x2Zero) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8DemoteF64x2Zero) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let range_1 = ValueHelper::float64_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        wasm_CommonWasmRunner_ed68f::<i32, f64>::wasm_Call_f64_a7b7b(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, f64>,
            x,
        );
        let expected = DoubleToFloat16(x);
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..2i32 {
            let actual_lane =
                *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            CheckFloat16LaneResult(x as f32, x as f32, expected, actual_lane, true);
        }
        for i in 2..8i32 {
            let actual_lane =
                *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            CheckFloat16LaneResult(x as f32, x as f32, 0, actual_lane, true);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test),
    pub Setup: unsafe fn(
        *mut RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32x4PromoteLowF16x8(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_89f1_e89f1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F32x4PromoteLowF16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1127,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1127,
            ),
            __Cr_unique_ptr_89f1_e89f1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test>::internal_new_ae5c8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F32x4PromoteLowF16x8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test),
    pub Setup: unsafe fn(
        *mut RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F32x4PromoteLowF16x8(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a96e_6a96e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F32x4PromoteLowF16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1127,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1127,
            ),
            __Cr_unique_ptr_a96e_6a96e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test>::internal_new_137a6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F32x4PromoteLowF16x8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F32x4PromoteLowF16x8(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, wasm_WasmRunner_97b6d<i32, f32>);
    wasm_WasmRunner_97b6d::<i32, f32>::wasm_ctor_TestExecutionTier_91_e7d5e(r, execution_tier);
    let _r = rt::guard(r);
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4PromoteLowF16x8) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF32x4PromoteLowF16x8) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let range_1 = ValueHelper::float32_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        wasm_CommonWasmRunner_ed68f::<i32, f32>::wasm_Call_f32_e05ee(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, f32>,
            x,
        );
        let expected = fp16_ieee_to_fp32_value(fp16_ieee_from_fp32_value(x));
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..4i32 {
            let actual_lane =
                *__Cr_array_b7f31::<f32, 4>::op_index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
            CheckFloatResult(x, x, expected, actual_lane, true);
        }
    }
}

/// A binary16 product has at most 22 significant bits. Binary64 retains the
/// product and any addend capable of affecting binary16 rounding, including
/// perturbations of a halfway product. Convert directly to half: going through
/// float can erase those perturbations and introduce double rounding.
pub unsafe fn FmaF16(a: u16, b: u16, c: u16, negate: bool, through_float: bool) -> u16 {
    let mut lhs = fp16_ieee_to_fp32_value(a) as f64;
    let rhs = fp16_ieee_to_fp32_value(b) as f64;
    let acc = fp16_ieee_to_fp32_value(c) as f64;
    if negate {
        lhs = -lhs;
    }
    if through_float {
        return fp16_ieee_from_fp32_value(fma(lhs as f32, rhs as f32, acc as f32));
    }
    DoubleToFloat16(rt::math::fma(lhs, rhs, acc))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_F16x8FmaReference_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_F16x8FmaReference_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_F16x8FmaReference_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_F16x8FmaReference_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_F16x8FmaReference_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_F16x8FmaReference_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_F16x8FmaReference_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_F16x8FmaReference_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_F16x8FmaReference_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_F16x8FmaReference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_F16x8FmaReference_Test_vtable {
        destroy: RunWasmF16Test_F16x8FmaReference_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_F16x8FmaReference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_F16x8FmaReference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_F16x8FmaReference_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_F16x8FmaReference_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list::<bool> { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for negate in rt::values(range_1.begin(), range_1.end()) {
                let sign = if negate { 0x8000i32 } else { 0i32 } as u16;
                // A tiny addend changes which side of a half-way product is rounded.
                let _cmp = base_CmpEQImpl_i32_T_443_fb101(0x3e01, FmaF16(0x3e00 ^ sign, 0x3c01, 0x8001, negate, false));
                rt::check!(_cmp, V8_Fatal, c"0x3e01 == FmaF16(0x3e00 ^ sign, 0x3c01, 0x8001, negate)");
                let _cmp = base_CmpEQImpl_i32_T_443_fb101(0x3e02, FmaF16(0x3e00 ^ sign, 0x3c01, 0x8001, negate, true));
                rt::check!(_cmp, V8_Fatal, c"0x3e02 == FmaF16(0x3e00 ^ sign, 0x3c01, 0x8001, negate, true)");
                let _cmp = base_CmpEQImpl_i32_T_443_fb101(0x3e05, FmaF16(0x3e00 ^ sign, 0x3c03, 1, negate, false));
                rt::check!(_cmp, V8_Fatal, c"0x3e05 == FmaF16(0x3e00 ^ sign, 0x3c03, 0x0001, negate)");
                let _cmp = base_CmpEQImpl_i32_T_443_fb101(0x3e04, FmaF16(0x3e00 ^ sign, 0x3c03, 1, negate, true));
                rt::check!(_cmp, V8_Fatal, c"0x3e04 == FmaF16(0x3e00 ^ sign, 0x3c03, 0x0001, negate, true)");
                // (1 + 2^-10) * (1 - 2^-10) - 1 = -2^-20, not zero.
                let _cmp = base_CmpEQImpl_i32_T_443_fb101(0x8010, FmaF16(0x3c01 ^ sign, 0x3bfe, 0xbc00, negate, false));
                rt::check!(_cmp, V8_Fatal, c"0x8010 == FmaF16(0x3c01 ^ sign, 0x3bfe, 0xbc00, negate)");
                let _cmp = base_CmpEQImpl_i32_T_443_fb101(0, FmaF16(0x3c00 ^ sign, 0x3c00, 0xbc00, negate, false));
                rt::check!(_cmp, V8_Fatal, c"0x0000 == FmaF16(0x3c00 ^ sign, 0x3c00, 0xbc00, negate)");
                let _cmp = base_CmpEQImpl_i32_T_443_fb101(0x8000, FmaF16(0x8000 ^ sign, 0x3c00, 0x8000, negate, false));
                rt::check!(_cmp, V8_Fatal, c"0x8000 == FmaF16(0x8000 ^ sign, 0x3c00, 0x8000, negate)");
                let _cmp = base_CmpEQImpl_i32_T_443_fb101(0, FmaF16(1 ^ sign, 0x3800, 0, negate, false));
                rt::check!(_cmp, V8_Fatal, c"0x0000 == FmaF16(0x0001 ^ sign, 0x3800, 0x0000, negate)");
                let _cmp = base_CmpEQImpl_i32_T_443_fb101(2, FmaF16(3 ^ sign, 0x3800, 0, negate, false));
                rt::check!(_cmp, V8_Fatal, c"0x0002 == FmaF16(0x0003 ^ sign, 0x3800, 0x0000, negate)");
            }
        }
    }
}

pub static RunWasmF16Test_F16x8FmaReference_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_F16x8FmaReference_Test_test_info_() {
    *RunWasmF16Test_F16x8FmaReference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_be03);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"F16x8FmaReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1165,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1165,
            ),
            unique_ptr_be03::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_F16x8FmaReference_Test>>(TestFactoryImpl::<
                        RunWasmF16Test_F16x8FmaReference_Test,
                    >::internal_new_dd3ec(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_F16x8FmaReference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunF16x8FmaRaw(execution_tier: TestExecutionTier, negate: bool) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_TestExecutionTier_91_7c12c(r, execution_tier);
    let _r = rt::guard(r);
    let kLanes: i32 = 8;
    // Three inputs, thirteen FMA results, and three copies of the live inputs.
    let mut memory = TestingModuleBuilder::AddMemoryElems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (19i32 * 8) as u32,
        address_type::kI32,
    );
    let a = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let b = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let c = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let result = WasmRunnerBase::AllocateLocal(r as *mut WasmRunnerBase, kWasmS128.to_ValueType());
    let opcode: WasmOpcode = if negate { kExprF16x8Qfms } else { kExprF16x8Qfma };
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                a,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                b,
                kExprI32Const as u8,
                ((32i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                c,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                b,
                kExprLocalGet as u8,
                c,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                result,
                kExprI32Const as u8,
                ((48i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((48i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((48i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                result,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((64i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                c,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((80i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((80i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                b,
                kExprLocalGet as u8,
                a,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((96i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((96i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((96i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                b,
                kExprLocalGet as u8,
                b,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((112i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((112i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((112i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                a,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((128i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                b,
                kExprLocalGet as u8,
                result,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((192i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((192i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((192i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((192i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((192i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalGet as u8,
                b,
                kExprLocalGet as u8,
                c,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((208i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((208i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((208i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((208i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((208i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                a,
                kExprI32Const as u8,
                ((16i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalGet as u8,
                c,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((224i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((224i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((224i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((224i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((224i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                b,
                kExprI32Const as u8,
                ((32i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((144i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((144i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((144i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                a,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((160i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((160i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((160i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                b,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((176i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((176i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((176i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((176i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((176i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                c,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                ((240i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((240i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((240i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((240i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((240i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                a,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                a,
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
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                a,
                kExprI32Const as u8,
                ((256i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((256i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((256i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((256i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((256i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                b,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                a,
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
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                a,
                kExprI32Const as u8,
                ((272i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((272i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((272i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((272i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((272i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                b,
                kExprLocalGet as u8,
                a,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                a,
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
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprLocalSet as u8,
                a,
                kExprI32Const as u8,
                ((288i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((288i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((288i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((288i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((288i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                a,
                kExprLocalGet as u8,
                b,
                kExprLocalGet as u8,
                b,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                b,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 418] as *const u8,
            __size_: 418,
        },
    );
    let mut check_lane = RunF16x8FmaRaw_Lambda_1261 { negate, execution_tier };
    let check = RunF16x8FmaRaw_Lambda_1285 { r, memory: &raw mut memory, check_lane: &raw mut check_lane };
    for lane in 0..kLanes {
        for input in 0..3i32 {
            let mut bits = *((RunF16x8FmaRaw_rounding.p() as *const [u16; 3]).offset(lane as isize) as *const u16)
                .offset(input as isize);
            if negate && input == 0 {
                bits ^= 0x8000;
            }
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.offset(input.wrapping_mul(kLanes).wrapping_add(lane) as isize),
                bits,
            );
        }
    }
    RunF16x8FmaRaw_Lambda_1285::call(&raw const check);
    for lhs in rt::values_in(RunF16x8FmaRaw_edges.p()) {
        for rhs in rt::values_in(RunF16x8FmaRaw_edges.p()) {
            let mut acc: usize = 0;
            while acc < rt::len(RunF16x8FmaRaw_edges.p()) {
                for lane in 0..kLanes {
                    TestingModuleBuilder::WriteMemory::<u16>(
                        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                        memory.offset(lane as isize),
                        lhs,
                    );
                    TestingModuleBuilder::WriteMemory::<u16>(
                        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                        memory.offset(kLanes.wrapping_add(lane) as isize),
                        rhs,
                    );
                    TestingModuleBuilder::WriteMemory::<u16>(
                        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                        memory.offset((2i32 * 8).wrapping_add(lane) as isize),
                        *(RunF16x8FmaRaw_edges.p() as *const u16)
                            .add(acc.wrapping_add(lane as usize) % rt::len(RunF16x8FmaRaw_edges.p())),
                    );
                }
                RunF16x8FmaRaw_Lambda_1285::call(&raw const check);
                acc = acc.wrapping_add(kLanes as usize);
            }
        }
    }
    rt::local!(rng, RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(rng, 0xf16f00);
    for _ in 0..1024i32 {
        for lane in 0..3i32 * 8 {
            TestingModuleBuilder::WriteMemory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.offset(lane as isize),
                RandomNumberGenerator::NextInt_i32(rng, 65536) as u16,
            );
        }
        RunF16x8FmaRaw_Lambda_1285::call(&raw const check);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8FmaRaw_Lambda_1261 {
    pub negate: bool,
    pub execution_tier: TestExecutionTier,
}

impl RunF16x8FmaRaw_Lambda_1261 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: u16, rhs: u16, acc: u16, actual: u16) {
        let fused = FmaF16(lhs, rhs, acc, (*this).negate, false);
        let widened = FmaF16(lhs, rhs, acc, (*this).negate, true);
        if !crate::test_::unittests::wasm::wasm_simd_utils::isnan(fused) {
            // The proposal's native-half and FP32-widened lowerings can differ.
            // Keep both references separate; neither is an oracle for the other.

            let native = UseAvx10_1()
                && ((*this).execution_tier == test_execution_tier::kLiftoff || CpuFeatures::IsSupported(F16C));
            let _cmp = base_CmpEQImpl_T_T_424_eb435(if native { fused } else { widened }, actual);
            rt::check!(_cmp, V8_Fatal, c"native ? fused : widened == actual");
            return;
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0x7e00, (actual & 0x7e00) as i32);
        rt::check!(_cmp, V8_Fatal, c"0x7e00 == actual & 0x7e00");
        if (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(lhs) || IsCanonical_u16(lhs))
            && (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(rhs) || IsCanonical_u16(rhs))
            && (!crate::test_::unittests::wasm::wasm_simd_utils::isnan(acc) || IsCanonical_u16(acc))
        {
            rt::check!(IsCanonical_u16(actual), V8_Fatal, c"IsCanonical(actual)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8FmaRaw_Lambda_1285 {
    pub r: *mut wasm_WasmRunner_2f23b<i32>,
    pub memory: *mut *mut u16,
    pub check_lane: *mut RunF16x8FmaRaw_Lambda_1261,
}

impl RunF16x8FmaRaw_Lambda_1285 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            wasm_CommonWasmRunner_43501::<i32>::wasm_Call_a3a11((*this).r as *mut wasm_CommonWasmRunner_43501<i32>),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == r.Call()");
        let mut lane: i32 = 0;
        while lane < 8 {
            let read = RunF16x8FmaRaw_Lambda_call_Lambda { r: (*this).r, memory: (*this).memory, lane: &raw mut lane };
            let lhs = RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 0);
            let rhs = RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 1);
            let acc = RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 2);
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                rhs,
                acc,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 3),
            );
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                lhs,
                acc,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 4),
            );
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                rhs,
                lhs,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 5),
            );
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                rhs,
                rhs,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 6),
            );
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                lhs,
                lhs,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 7),
            );
            // Use the checked intermediate, including its actual NaN class.
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                rhs,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 3),
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 8),
            );
            let _cmp = base_CmpEQImpl_T_T_424_eb435(lhs, RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 9));
            rt::check!(_cmp, V8_Fatal, c"lhs == read(9)");
            let _cmp = base_CmpEQImpl_T_T_424_eb435(rhs, RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 10));
            rt::check!(_cmp, V8_Fatal, c"rhs == read(10)");
            let _cmp = base_CmpEQImpl_T_T_424_eb435(acc, RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 11));
            rt::check!(_cmp, V8_Fatal, c"acc == read(11)");
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                rhs,
                acc,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 12),
            );
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                rhs,
                acc,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 13),
            );
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                rhs,
                acc,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 14),
            );
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                lhs,
                lhs,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 15),
            );
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                lhs,
                rhs,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 16),
            );
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                rhs,
                lhs,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 17),
            );
            RunF16x8FmaRaw_Lambda_1261::call(
                (*this).check_lane,
                lhs,
                rhs,
                rhs,
                RunF16x8FmaRaw_Lambda_call_Lambda::call(&raw const read, 18),
            );
            lane = lane.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunF16x8FmaRaw_Lambda_call_Lambda {
    pub r: *mut wasm_WasmRunner_2f23b<i32>,
    pub memory: *mut *mut u16,
    pub lane: *mut i32,
}

impl RunF16x8FmaRaw_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: i32) -> u16 {
        TestingModuleBuilder::ReadMemory::<u16>(
            WasmRunnerBase::builder((*this).r as *mut WasmRunnerBase),
            (*(*this).memory).offset(slot.wrapping_mul(8).wrapping_add(*(*this).lane) as isize),
        )
    }
}

pub static RunF16x8FmaRaw_rounding: rt::Const<[[u16; 3]; 8]> = rt::Const::new([
    [0x3e00, 0x3c01, 0x8001],
    [0x3e00, 0x3c03, 1],
    [0x3c01, 0x3bfe, 0xbc00],
    [0x7bff, 0x4000, 0xfbff],
    [1, 0x3800, 0],
    [3, 0x3800, 0],
    [0x8000, 0x3c00, 0x8000],
    [0x3c00, 0x3c00, 0xbc00],
]);

pub static RunF16x8FmaRaw_edges: rt::Const<[u16; 30]> = rt::Const::new([
    0, 0x8000, 1, 0x8001, 0x03ff, 0x83ff, 0x0400, 0x8400, 0x3800, 0xb800, 0x3bff, 0x3c00, 0xbc00, 0x3c01, 0x4000,
    0xc000, 0x7bff, 0xfbff, 0x7c00, 0xfc00, 0x7c01, 0xfc01, 0x7dff, 0xfdff, 0x7e00, 0xfe00, 0x7e55, 0xfe55, 0x7fff,
    0xffff,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8QfmaRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8500);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8QfmaRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1354,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1354,
            ),
            unique_ptr_8500::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test>::internal_new_23eb3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8QfmaRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8QfmaRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c15e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8QfmaRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1354,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1354,
            ),
            unique_ptr_c15e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test>::internal_new_63a42(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8QfmaRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8QfmaRaw(execution_tier: TestExecutionTier) { RunF16x8FmaRaw(execution_tier, false); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8QfmsRaw(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f90);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8QfmsRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1355,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1355,
            ),
            unique_ptr_8f90::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test>::internal_new_29971(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8QfmsRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test),
    pub Setup:
        unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8QfmsRaw(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ad0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8QfmsRaw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1355,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1355,
            ),
            unique_ptr_8ad0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test>::internal_new_e2604(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8QfmsRaw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8QfmsRaw(execution_tier: TestExecutionTier) { RunF16x8FmaRaw(execution_tier, true); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FMOperation {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub fused_result: f32,
}

pub const large_n: f32 = 1e04;

pub const finf: f32 = f32::INFINITY;

pub const qNan: f32 = f32::NAN;

/// Fused Multiply-Add performs a * b + c.
pub static qfma_array: rt::Global<[FMOperation; 5]> = rt::Global::new([
    FMOperation { a: 2.0, b: 3.0, c: 1.0, fused_result: 7.0 },
    FMOperation { a: large_n, b: large_n, c: f32::NEG_INFINITY, fused_result: f32::NEG_INFINITY },
    FMOperation { a: -1e04, b: large_n, c: finf, fused_result: finf },
    FMOperation { a: 2.0, b: 3.0, c: qNan, fused_result: qNan },
    FMOperation { a: 2.0, b: 3.0, c: f32::from_bits(0xFFC00000), fused_result: qNan },
]);

pub unsafe fn qfma_vector() -> base_Vector_d161b<FMOperation> {
    base_ArrayVector_T_243_ac2ff::<FMOperation, 5>(qfma_array.p()).to_Vector_const_FMOperation_FMOperation()
}

/// Fused Multiply-Subtract performs -(a * b) + c.
pub static qfms_array: rt::Global<[FMOperation; 5]> = rt::Global::new([
    FMOperation { a: 2.0, b: 3.0, c: 1.0, fused_result: -5.0 },
    FMOperation { a: large_n, b: large_n, c: finf, fused_result: finf },
    FMOperation { a: -1e04, b: large_n, c: f32::NEG_INFINITY, fused_result: f32::NEG_INFINITY },
    FMOperation { a: 2.0, b: 3.0, c: qNan, fused_result: qNan },
    FMOperation { a: 2.0, b: 3.0, c: f32::from_bits(0xFFC00000), fused_result: qNan },
]);

pub unsafe fn qfms_vector() -> base_Vector_d161b<FMOperation> {
    base_ArrayVector_T_243_ac2ff::<FMOperation, 5>(qfms_array.p()).to_Vector_const_FMOperation_FMOperation()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Qfma(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6484);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Qfma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1404,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1404,
            ),
            unique_ptr_6484::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test>::internal_new_f45fb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Qfma_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Qfma(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_77af);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Qfma".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1404,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1404,
            ),
            unique_ptr_77af::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test>::internal_new_4d913(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Qfma_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8Qfma(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, WasmRunner_i32_f32_f32_f32);
    WasmRunner_i32_f32_f32_f32::wasm_ctor_TestExecutionTier_91_da8d6(r, execution_tier);
    let _r = rt::guard(r);
    // Set up global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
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
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                value3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Qfma) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Qfma) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 22] as *const u8,
            __size_: 22,
        },
    );
    let range_1 = qfma_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        CommonWasmRunner_i32_f32_f32_f32::Call_f32_f32_f32(r as *mut CommonWasmRunner_i32_f32_f32_f32, x.a, x.b, x.c);
        let expected = fp16_ieee_from_fp32_value(x.fused_result);
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..8i32 {
            let actual_lane =
                *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            // exact
            CheckFloat16LaneResult_f32(x.a, x.b, x.c, expected, actual_lane, true);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test_vtable {
        destroy: RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Qfms(test_execution_tier::kLiftoff); }
}

pub static RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test_test_info_() {
    *RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a480);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_F16x8Qfms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1428,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1428,
            ),
            unique_ptr_a480::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test>::internal_new_fa4c1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmLiftoff_F16x8Qfms_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test),
    pub delete: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test),
    pub SetUp: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test),
    pub TearDown: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test),
    pub TestBody: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test),
    pub Setup: unsafe fn(*mut RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test_vtable {
        destroy: RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test::dtor,
        delete: |p0| unsafe {
            RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_F16x8Qfms(test_execution_tier::kTurbofan); }
}

pub static RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test_test_info_() {
    *RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_154f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_F16x8Qfms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1428,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-f16-unittest.cc".as_ptr(),
                1428,
            ),
            unique_ptr_154f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test>>(
                    TestFactoryImpl::<RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test>::internal_new_27646(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmF16Test_RunWasmTurbofan_F16x8Qfms_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_F16x8Qfms(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_fp16, true);
    rt::local!(r, WasmRunner_i32_f32_f32_f32);
    WasmRunner_i32_f32_f32_f32::wasm_ctor_TestExecutionTier_91_da8d6(r, execution_tier);
    let _r = rt::guard(r);
    // Set up global to hold output.
    let g =
        TestingModuleBuilder::AddGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmS128.to_ValueType());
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
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                value2,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                value3,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kSimdPrefix as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Qfms) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((ExtractPrefixedOpcodeBytes(kExprF16x8Qfms) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 22] as *const u8,
            __size_: 22,
        },
    );
    let range_1 = qfms_vector();
    for x in rt::values(range_1.begin(), range_1.end()) {
        CommonWasmRunner_i32_f32_f32_f32::Call_f32_f32_f32(r as *mut CommonWasmRunner_i32_f32_f32_f32, x.a, x.b, x.c);
        let expected = fp16_ieee_from_fp32_value(x.fused_result);
        let actual =
            WasmValue::to_s128(&TestingModuleBuilder::ReadGlobal(WasmRunnerBase::builder(r as *mut WasmRunnerBase), g));
        for i in 0..8i32 {
            let actual_lane =
                *__Cr_array_b7f31::<i16, 8>::op_index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            // exact
            CheckFloat16LaneResult_f32(x.a, x.b, x.c, expected, actual_lane, true);
        }
    }
}
